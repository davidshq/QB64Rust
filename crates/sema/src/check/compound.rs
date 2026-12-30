//! Compound assignment: `target += value`, `-=` and `*=` where the extension `OPASSIGN` is on (spec
//! `language/compound-assignment`; OpenSpec change `compound-assign`). The statement stores what `target = target
//! op (value)` stores (design 2): the operation is checked by the code of a written operator, the store by that of
//! a written `=`. The target is found once, its indexes and keys before the value (design 4).

use super::whole::without_parens;
use super::{Checker, Placing, R, Use};
use crate::{ArrayRef, BinOp, Expr, ExprKind, Place, StmtKind, Storage, Ty, VarId};
use qb64rust_base::{Span, show_bytes};
use qb64rust_syntax::SyntaxKind::{Minus, Plus};
use qb64rust_syntax::ast;
use qb64rust_syntax::tree::{Node, Tok};

impl Checker<'_> {
    /// `target op= value` as the statement `node`; `op_tok` is the operator's first character.
    pub(super) fn compound_assign(
        &mut self,
        node: Node,
        op_tok: Tok,
        target_node: ast::Expr,
        value_node: ast::Expr,
    ) -> R<()> {
        // The parser takes only `+`, `-` and `*` as the operator (`AssignStmt::op`).
        let op = if op_tok.kind == Plus {
            BinOp::Add
        } else if op_tok.kind == Minus {
            BinOp::Sub
        } else {
            BinOp::Mul
        };
        let target = target_node.node().span();
        // A whole array is refused as in `a() = a() + 1` (design D2 of `m3-whole-array-assign`).
        if let Some((_, t)) = self.whole_array(target_node) {
            return Err(self.half_whole(node, (target_node, t), without_parens(value_node), false));
        }
        let place = match target_node {
            ast::Expr::NameRef(n) => {
                let t = self.need(n.name(), node.span())?;
                self.compound_name(t)?
            }
            ast::Expr::Call(c)
                if c.name()
                    .is_some_and(|t| matches!(self.word(t).as_str(), "MID$" | "ASC")) =>
            {
                let word = c.name().map(|t| self.word(t)).unwrap_or_default();
                let msg = format!("`{word}` stores into part of a string: write `{word}(…) = …` in full");
                return Err(self.error(target, msg));
            }
            ast::Expr::Call(c) => self.call_place(c, Placing::Store)?,
            ast::Expr::Field(f) => self.field_place(f)?,
            ast::Expr::Item(i) => self.item_place(i)?,
            e @ (ast::Expr::Literal(_)
            | ast::Expr::List(_)
            | ast::Expr::Interp(_)
            | ast::Expr::New(_)
            | ast::Expr::Nothing(_)
            | ast::Expr::Paren(_)
            | ast::Expr::Prefix(_)
            | ast::Expr::Bin(_)) => {
                return Err(self.error(e.node().span(), "cannot assign to this expression"));
            }
        };
        self.read_only_member(&place, target)?;
        if let crate::ref_types!() = self.prog.place_ty(&place) {
            let read = self.load(place, target, Use::Any)?;
            return Err(self.ref_refused(&read));
        }
        if place.in_record() {
            return self.compound_in_record(node, (op, op_tok), (place, target), value_node);
        }
        let (place, pins) = self.pinned_place(place);
        let read = self.load(place.clone(), target, Use::Value)?;
        if matches!(read.qb, Ty::Enum(_)) {
            // An enum's value is no number, as in `c = c + 1` ([`Self::expr_as`]).
            return Err(self.enum_refused(&read));
        }
        let rhs = self.expr(value_node)?;
        let whole = Span::new(target.file, target.start, value_node.node().span().end);
        let value = self.binary_of(op, (whole, op_tok.span), read, rhs)?;
        let value = self.assigned(value, self.prog.place_ty(&place), target)?;
        let kind = if pins.is_empty() {
            StmtKind::Assign { place, value }
        } else {
            StmtKind::AssignPinned { pins, place, value }
        };
        self.push(node, kind);
        Ok(())
    }

    /// [`Self::compound_assign`] of a place in a shared record (`c.cash += 5`; OpenSpec change `ref-type`): the
    /// record is found twice, for the read and for the store. Where nothing on the way to it and nothing in the
    /// value can change it, the place is used twice as it is. Else its reference is held in a hidden variable, so
    /// that both reach one record, and let go after the statement.
    fn compound_in_record(
        &mut self,
        node: Node,
        (op, op_tok): (BinOp, Tok),
        (place, target): (Place, Span),
        value_node: ast::Expr,
    ) -> R<()> {
        let rhs = self.expr(value_node)?;
        let (place, pins) = if !rhs.calls_procedure() && is_steady_place(&place) {
            (place, Vec::new())
        } else {
            self.pinned_place(place)
        };
        let held: Vec<VarId> = pins.iter().map(|&(v, _)| v).collect();
        let read = self.load(place.clone(), target, Use::Value)?;
        if matches!(read.qb, Ty::Enum(_)) {
            return Err(self.enum_refused(&read));
        }
        let whole = Span::new(target.file, target.start, value_node.node().span().end);
        let value = self.binary_of(op, (whole, op_tok.span), read, rhs)?;
        let value = self.assigned(value, self.prog.place_ty(&place), target)?;
        let kind = if pins.is_empty() {
            StmtKind::Assign { place, value }
        } else {
            StmtKind::AssignPinned { pins, place, value }
        };
        self.push(node, kind);
        for h in held {
            self.let_go(node, h)?;
        }
        Ok(())
    }

    /// The place a plain name names as the target of a compound assignment, as [`Self::assign`] finds it: a
    /// variable, a member written with dots (`r.count`), or the error of a list's or map's operation. Inside a
    /// FUNCTION its own name is refused (design 6): the long form would call the FUNCTION on the right.
    fn compound_name(&mut self, t: Tok) -> R<Place> {
        if let Some(var) = self.fixed_param_ref(t) {
            return Ok(Place::Var(var));
        }
        let (name, suffix) = self.split_var_name(t)?;
        if let Some(named) = self.coll_op_named(t, &name, suffix)? {
            return Err(self.coll_op_assigned(named));
        }
        if let Some(place) = self.dotted(t, &name, suffix)? {
            return Ok(place);
        }
        let var = self.target(t)?;
        // A named first result (`RETURNS (first AS LONG, …)`) shares the result variable, but its name reads the
        // variable on the right of `=`: only the FUNCTION's own name is refused. The name is looked up in the
        // namespace's table, since a module's FUNCTION is stored as `Module.NAME`; a result never has a
        // procedure's name.
        let own_name =
            |c: &Self, cur| c.procs_by_name.get(&name) == Some(&cur) || c.proc_twins.get(&name) == Some(&cur);
        if let (Storage::Result(p), Some(cur)) = (self.prog.var(var).storage, self.cur)
            && p == cur
            && own_name(self, cur)
        {
            let shown = show_bytes(self.text(t.span));
            let msg = format!(
                "`{shown}` is this FUNCTION's result, and on the right of `=` it calls the FUNCTION: add to a \
                 variable, then assign it to `{shown}`"
            );
            return Err(self.error(t.span, msg));
        }
        Ok(Place::Var(var))
    }

    /// The place with every index and key that is not a constant replaced by a read of a hidden variable, and the
    /// values to store in those variables first, in the order the place evaluates them (design 4). The place is
    /// then found again without evaluating anything twice: once for the read, once for the store.
    fn pinned_place(&mut self, place: Place) -> (Place, Vec<(VarId, Expr)>) {
        let mut pins = Vec::new();
        let place = self.pin(place, &mut pins);
        (place, pins)
    }

    /// [`Self::pinned_place`] of one place, adding to `pins`: the base of a member, an item or a member array
    /// first, then the place's own indexes.
    pub(super) fn pin(&mut self, place: Place, pins: &mut Vec<(VarId, Expr)>) -> Place {
        match place {
            Place::Var(v) => Place::Var(v),
            Place::Element { array, index } => {
                let array = match array {
                    ArrayRef::Var(v) => ArrayRef::Var(v),
                    ArrayRef::Member { base, member } => ArrayRef::Member {
                        base: Box::new(self.pin(*base, pins)),
                        member,
                    },
                };
                let index = index.into_iter().map(|e| self.pin_value(e, pins)).collect();
                Place::Element { array, index }
            }
            Place::Member { base, member } => Place::Member {
                base: Box::new(self.pin(*base, pins)),
                member,
            },
            Place::Item { base, key } => {
                let base = Box::new(self.pin(*base, pins));
                let key = Box::new(self.pin_value(*key, pins));
                Place::Item { base, key }
            }
            Place::Field { record, field } => Place::Field {
                record: Box::new(self.pin_value(*record, pins)),
                field,
            },
        }
    }

    /// An index or key: a constant as it is, anything else stored in a new hidden variable of its type, a plain
    /// variable too, since the value may change it (`a(i%) += Bump%(i%)`). The variable is the procedure's, new
    /// on each call, so a recursive call in the value does not overwrite it; its name starts with a digit, so no
    /// BASIC name meets it.
    fn pin_value(&mut self, e: Expr, pins: &mut Vec<(VarId, Expr)>) -> Expr {
        if is_constant(&e) {
            return e;
        }
        let storage = match self.cur {
            Some(p) => Storage::Local(p),
            None => Storage::Main,
        };
        let name = format!("{}OPASSIGN", self.prog.vars.len());
        let var = self.new_var(name, e.ty, storage);
        let read = Expr {
            span: e.span,
            ty: e.ty,
            qb: e.qb,
            kind: ExprKind::Load(Place::Var(var)),
        };
        pins.push((var, e));
        read
    }
}

/// Whether finding the place twice, with nothing between that calls a procedure, finds one place and does nothing
/// else: only variables, constants and arithmetic stand on the way to it.
fn is_steady_place(place: &Place) -> bool {
    match place {
        Place::Var(_) => true,
        Place::Element { array, index } => {
            let base = match array {
                ArrayRef::Var(_) => true,
                ArrayRef::Member { base, .. } => is_steady_place(base),
            };
            base && index.iter().all(is_steady)
        }
        Place::Member { base, .. } => is_steady_place(base),
        Place::Item { base, key } => is_steady_place(base) && is_steady(key),
        Place::Field { record, .. } => is_steady(record),
    }
}

/// [`is_steady_place`] of a value.
fn is_steady(e: &Expr) -> bool {
    if let ExprKind::Load(place) = &e.kind {
        is_steady_place(place)
    } else if let ExprKind::Convert { from, .. } | ExprKind::Unary { operand: from, .. } = &e.kind {
        is_steady(from)
    } else if let ExprKind::Binary { lhs, rhs, .. } = &e.kind {
        is_steady(lhs) && is_steady(rhs)
    } else {
        is_constant(e)
    }
}

/// A value that is the same each time it is evaluated and raises nothing: a literal, or a conversion of one.
fn is_constant(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Int(_) | ExprKind::Float(_) | ExprKind::Str(_) => true,
        ExprKind::Convert { from, .. } => is_constant(from),
        ExprKind::Load(_)
        | ExprKind::Bound { .. }
        | ExprKind::Address { .. }
        | ExprKind::Block { .. }
        | ExprKind::Binary { .. }
        | ExprKind::Unary { .. }
        | ExprKind::Concat(..)
        | ExprKind::EnumLookup { .. }
        | ExprKind::Text { .. }
        | ExprKind::StrCompare { .. }
        | ExprKind::Choice { .. }
        | ExprKind::Call { .. }
        | ExprKind::CallProc { .. }
        | ExprKind::MemOf { .. }
        | ExprKind::MemAt { .. }
        | ExprKind::AddressOf(_)
        | ExprKind::MemRead { .. }
        | ExprKind::ArrayBytes(_)
        | ExprKind::Allocated(_)
        | ExprKind::CollOp { .. }
        | ExprKind::ListLit { .. }
        | ExprKind::Nothing
        | ExprKind::New { .. }
        | ExprKind::RefCompare { .. }
        | ExprKind::Record(_) => false,
    }
}
