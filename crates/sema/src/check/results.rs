//! `RETURN` in a SUB or FUNCTION, and a statement that takes a FUNCTION's several results, where the extension
//! `RETURNVALUE` is on (spec `language/procedures`; OpenSpec change `return-value`, design 7).
//!
//! A FUNCTION with several results keeps its first result as its own result variable. Each further result is a
//! hidden parameter after those written, which the caller passes by reference: a hidden variable of the
//! statement `a, b = call`, set to zero or empty before the call. After the call each target is stored from its
//! hidden variable, left to right, as an assignment stores. No new statement of the IR is needed.

use super::{Checker, Placing, R};
use crate::{Arg, Expr, ExprKind, Place, ProcKind, StmtKind, Storage, SymbolKind, Ty, VarId};
use qb64rust_base::{Span, show_bytes};
use qb64rust_syntax::ast;
use qb64rust_syntax::tree::Node;

impl Checker<'_> {
    /// `RETURN [value, ...]` in a SUB or FUNCTION (spec `language/procedures`, "RETURN with a value in a
    /// FUNCTION", "RETURN with several values", "RETURN leaves a SUB"). Each value is stored into its result as an
    /// assignment stores; with several, all are evaluated before any result is set. Then the procedure is left.
    pub(super) fn proc_return(&mut self, s: ast::ProcReturnStmt) -> R<()> {
        let node = s.node();
        let at = s.keyword().map_or(node.span(), |t| t.span);
        let Some(p) = self.cur else {
            // The parser reads a `ProcReturnStmt` only in a procedure's body.
            return Err(self.error(at, "internal error: `RETURN` with values outside a procedure"));
        };
        let values: Vec<ast::Expr> = s.values().collect();
        self.leaves_finally(at, "RETURN", |_| false)?;
        let proc = self.prog.proc(p);
        let ProcKind::Function(_) = proc.kind else {
            if let Some(v) = values.first() {
                let msg = "a SUB returns no value: write `RETURN` alone, or make it a FUNCTION";
                return Err(self.error(v.node().span(), msg));
            }
            self.push(node, StmtKind::Exit);
            return Ok(());
        };
        let result = proc.result.expect("a FUNCTION has a result variable");
        let name = self
            .function_names
            .get(&p)
            .cloned()
            .unwrap_or_else(|| proc.name.clone());
        let results: Vec<VarId> = match self.multi_results.get(&p) {
            None => vec![result],
            Some(_) => {
                // The result variable, then the hidden parameters, which end the list.
                let params = &self.prog.proc(p).params;
                let hidden = &params[params.len() - self.hidden_params(p)..];
                std::iter::once(result).chain(hidden.iter().copied()).collect()
            }
        };
        if values.is_empty() {
            let form = if results.len() == 1 {
                "RETURN value"
            } else {
                "RETURN a, b"
            };
            let msg = format!("`RETURN` in a FUNCTION gives its result: `{form}`; `EXIT FUNCTION` leaves without one");
            return Err(self.error(at, msg));
        }
        if values.len() != results.len() {
            let msg = format!(
                "`{name}` returns {} value{}, not {}",
                results.len(),
                if results.len() == 1 { "" } else { "s" },
                values.len()
            );
            return Err(self.error(node.span(), msg));
        }
        let plain = results.iter().all(|&r| !self.is_whole_type(r));
        if let ([value], [result]) = (&values[..], &results[..]) {
            self.assign_place(node, Place::Var(*result), *value, value.node().span())?;
        } else if plain {
            // Numbers and strings: every value into a hidden variable of its result's type in one statement, so
            // that an error in two values is serviced once and `RESUME NEXT` goes on after all of them; then the
            // results from those variables.
            let mut stores = Vec::with_capacity(values.len());
            for (&value, &r) in values.iter().zip(&results) {
                let ty = self.prog.var(r).ty;
                let e = self.expr_or_ref(value)?;
                let e = self.assigned(e, ty, value.node().span())?;
                stores.push((self.hidden_var("RETURN", ty), e));
            }
            let (last, value) = stores.pop().expect("several values");
            let temps: Vec<VarId> = stores.iter().map(|&(t, _)| t).chain([last]).collect();
            let kind = StmtKind::AssignPinned {
                pins: stores,
                place: Place::Var(last),
                value,
            };
            self.push(node, kind);
            let failing = self.sink().len();
            for (temp, r) in temps.into_iter().zip(results) {
                self.store_from(node, Place::Var(r), temp, node.span())?;
            }
            self.skip_from(failing);
        } else {
            // Each value into a hidden variable of its result's type, then the results from those, so that a
            // value that reads a result (`RETURN remainder, quotient`) reads it before any is set.
            let mut temps = Vec::with_capacity(values.len());
            for (&value, &r) in values.iter().zip(&results) {
                let temp = self.hidden_var("RETURN", self.prog.var(r).ty);
                self.assign_place(node, Place::Var(temp), value, value.node().span())?;
                temps.push(temp);
            }
            for (temp, r) in temps.into_iter().zip(results) {
                self.store_from(node, Place::Var(r), temp, node.span())?;
            }
        }
        self.push(node, StmtKind::Exit);
        Ok(())
    }

    /// `target, target, ... = call` (spec `language/procedures`, "Taking several results"): the call of a
    /// FUNCTION with several results, then each target stored from its result, left to right.
    pub(super) fn multi_assign(&mut self, s: ast::MultiAssignStmt) -> R<()> {
        let node = s.node();
        let targets: Vec<ast::Expr> = s.targets().collect();
        let value = self.need(s.value(), node.span())?;
        let value_span = value.node().span();
        let (t, args) = match value {
            ast::Expr::NameRef(n) => (self.need(n.name(), value_span)?, None),
            ast::Expr::Call(c) => (self.need(c.name(), value_span)?, c.arg_list()),
            ast::Expr::Literal(_)
            | ast::Expr::Field(_)
            | ast::Expr::Item(_)
            | ast::Expr::List(_)
            | ast::Expr::Interp(_)
            | ast::Expr::New(_)
            | ast::Expr::Nothing(_)
            | ast::Expr::Paren(_)
            | ast::Expr::Prefix(_)
            | ast::Expr::Bin(_) => {
                let msg = "the right side of `a, b = …` is a call of a FUNCTION with several results";
                return Err(self.error(value_span, msg));
            }
        };
        let (name, suffix) = self.split_name(t)?;
        let p = self.procs_by_name.get(&name).copied();
        let Some((p, tys)) = p.and_then(|p| Some((p, self.multi_results.get(&p)?.clone()))) else {
            let shown = show_bytes(self.text(t.span));
            let msg = format!("`{shown}` is no FUNCTION with several results, so it cannot give values to `a, b = …`");
            return Err(self.error(value_span, msg));
        };
        if targets.len() != tys.len() {
            let shown = show_bytes(self.text(t.span));
            let msg = format!("`{shown}` returns {} values, not {}", tys.len(), targets.len());
            return Err(self.error(node.span(), msg));
        }
        // The targets' places, each checked where it stands; evaluated after the call, as the statements below run. In the
        // edition `next` their indexes and keys are evaluated before it, into hidden variables (OpenSpec change
        // `next-evaluation-order`, design D5).
        let mut places = Vec::with_capacity(targets.len());
        let mut pins = Vec::new();
        for &target in &targets {
            let place = self.multi_target(target)?;
            places.push(if self.settings.next_forms {
                self.pin(place, &mut pins)
            } else {
                place
            });
        }
        let held: Vec<VarId> = tys.iter().map(|&ty| self.hidden_var("RESULT", ty)).collect();
        // The further results start at zero or empty on each call: each is set from a hidden variable that
        // nothing writes.
        for &h in &held[1..] {
            let zero = self.hidden_var("ZERO", self.prog.var(h).ty);
            self.store_from(node, Place::Var(h), zero, value_span)?;
        }
        let outer = self.multi_call.replace(value_span);
        let call = self.call_function(p, t, suffix, args, value_span);
        self.multi_call = outer;
        let mut call = call?;
        let ExprKind::CallProc { args, .. } = &mut call.kind else {
            // Without its hidden arguments the call would not match the FUNCTION's C++ signature.
            return Err(self.error(
                value_span,
                "internal error: the call of a FUNCTION with several results",
            ));
        };
        args.extend(held[1..].iter().map(|&h| Arg::Ref(Place::Var(h))));
        let pinned: Vec<VarId> = pins.iter().map(|&(v, _)| v).collect();
        let (place, value) = (Place::Var(held[0]), call);
        let kind = if pins.is_empty() {
            StmtKind::Assign { place, value }
        } else {
            StmtKind::AssignPinned { pins, place, value }
        };
        self.push(node, kind);
        let failing = self.sink().len();
        for ((place, &h), target) in places.into_iter().zip(&held).zip(&targets) {
            self.store_from(node, place, h, target.node().span())?;
        }
        self.skip_from(failing);
        for h in held.into_iter().chain(pinned) {
            self.let_go(node, h)?;
        }
        Ok(())
    }

    /// Lets an error in the last of the first `failing` statements of the list leave out those after it, where
    /// `TRYCATCH` is on: the stores of its results.
    fn skip_from(&mut self, failing: usize) {
        let list = self.sink();
        let skip = list.len() - failing;
        if let Some(s) = list[..failing].last_mut().filter(|s| s.keeps) {
            s.skip = skip;
        }
    }

    /// The statement that ends what the hidden variable `h` holds, once it is used, when it holds a reference to a
    /// shared record at any depth: a hidden variable is none the program can reach, so it must not keep a record
    /// (spec `language/shared-records`, "The life of a record"). Any other value it holds stays until it is next
    /// set.
    pub(super) fn let_go(&mut self, node: Node, h: VarId) -> R<()> {
        let ty = self.prog.var(h).ty;
        if !self.prog.holds_ref(ty) {
            return Ok(());
        }
        let zero = self.hidden_var("ZERO", ty);
        self.store_from(node, Place::Var(h), zero, node.span())
    }

    /// The place of one target of `a, b = call`: a variable, an element, a member or an item, as an assignment's.
    fn multi_target(&mut self, target: ast::Expr) -> R<Place> {
        let span = target.node().span();
        match target {
            ast::Expr::NameRef(n) => {
                let t = self.need(n.name(), span)?;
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
                if let Some(v) = self.lookup_var(name, suffix).filter(|&v| self.is_whole_type(v)) {
                    self.stmt.names.push((SymbolKind::Var(v), t.span));
                    return Ok(Place::Var(v));
                }
                Ok(Place::Var(self.target(t)?))
            }
            ast::Expr::Call(c) => self.call_place(c, Placing::Store),
            ast::Expr::Field(f) => self.field_place(f),
            ast::Expr::Item(i) => self.item_place(i),
            ast::Expr::Literal(_)
            | ast::Expr::List(_)
            | ast::Expr::Interp(_)
            | ast::Expr::New(_)
            | ast::Expr::Nothing(_)
            | ast::Expr::Paren(_)
            | ast::Expr::Prefix(_)
            | ast::Expr::Bin(_) => Err(self.error(span, "cannot assign to this expression")),
        }
    }

    /// A new hidden variable of the current procedure, or of the main module, of type `ty`. Its name starts with
    /// a digit, so no BASIC name meets it; in a procedure it is new on each call.
    pub(super) fn hidden_var(&mut self, what: &str, ty: Ty) -> VarId {
        let storage = match self.cur {
            Some(p) => Storage::Local(p),
            None => Storage::Main,
        };
        let name = format!("{}{what}", self.prog.vars.len());
        self.new_var(name, ty, storage)
    }

    /// The statement that stores the value of the variable `from` into `place`, as an assignment of it would,
    /// as part of the statement `node`; `target` is where the place is written, for errors.
    fn store_from(&mut self, node: Node, place: Place, from: VarId, target: Span) -> R<()> {
        let ty = self.prog.place_ty(&place);
        let from_ty = self.prog.var(from).ty;
        self.read_only_member(&place, target)?;
        match ty {
            Ty::User(_) | crate::collection_types!() | crate::ref_types!() if !from_ty.fits(ty) => {
                let msg = format!(
                    "a value of `{}` is required here, not `{}`",
                    self.prog.type_name(ty),
                    self.prog.type_name(from_ty)
                );
                Err(self.error(target, msg))
            }
            Ty::User(_) => {
                self.push(
                    node,
                    StmtKind::CopyWhole {
                        from: Place::Var(from),
                        to: place,
                    },
                );
                Ok(())
            }
            crate::numeric_types!()
            | Ty::Str
            | crate::place_only_types!()
            | Ty::Enum(_)
            | crate::collection_types!()
            | crate::ref_types!() => {
                let value = Expr {
                    span: target,
                    ty: from_ty.held_value(),
                    qb: from_ty.believed_value(),
                    kind: ExprKind::Load(Place::Var(from)),
                };
                let value = match ty {
                    // A copy of every item, as `coll_value` loads a whole list or map; or the reference.
                    crate::collection_types!() | crate::ref_types!() => Expr {
                        ty: from_ty,
                        qb: from_ty,
                        ..value
                    },
                    crate::numeric_types!() | Ty::Str | crate::place_only_types!() | Ty::User(_) | Ty::Enum(_) => {
                        self.assigned(value, ty, target)?
                    }
                };
                self.push(node, StmtKind::Assign { place, value });
                Ok(())
            }
        }
    }
}
