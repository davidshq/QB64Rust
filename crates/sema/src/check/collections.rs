//! The operations of a list and a map (spec `language/collections`; OpenSpec change `lists-and-maps`, design D6):
//! a dotted name whose part before the dot is a visible list or map variable is that variable's operation, looked
//! up in [`COLLECTION_OPS`], before a SUB or FUNCTION of the dotted name is looked up. Three forms reach it: a
//! statement (`names.Add "Ann"`), a name in an expression (`names.Count`) and a call in one (`names.Find("a")`).

use super::places::FieldUse;
use super::{Checker, R};
use crate::{Arg, Expr, ExprKind, FieldId, MemberId, Place, StmtKind, SymbolKind, Ty};
use qb64rust_base::{Span, show_bytes, to_u32};
use qb64rust_builtins::collections::{CollOp, CollRow, Owner, Param, find_op, ops_of};
use qb64rust_syntax::ast;
use qb64rust_syntax::tree::Tok;

/// An operation a dotted name names: the list or map, the table's row, where the variable's name stands, and where
/// the operation's name stands.
pub(super) struct Named {
    place: Place,
    row: &'static CollRow,
    head: Span,
    at: Span,
}

impl Checker<'_> {
    /// The operation the dotted name `t` names (`name` and `suffix` as split from it), when the part before its
    /// first dot is a visible list or map variable, or a record variable whose members lead to a list or map
    /// (`team.members.Add`, design D4), through references too (`c.owner.cities.Count`, OpenSpec change
    /// `ref-type`); `None` for any other name. A name after that dot that is no operation of
    /// the list's or map's type is the error that lists its operations.
    pub(super) fn coll_op_named(&mut self, t: Tok, name: &str, suffix: Option<Ty>) -> R<Option<Named>> {
        // A variable an imported module exports is named with the module's name: `Words.seen.Add`.
        let skip = self.module_prefix_len(self.text(t.span));
        let Some(dot) = name[skip..].find('.').map(|d| d + skip) else {
            return Ok(None);
        };
        let Some(v) = self.lookup_var(name[..dot].to_string(), None) else {
            return Ok(None);
        };
        // The written name has its dots at the same bytes as the upper-case one.
        let file = t.span.file;
        let byte = |k: usize| t.span.start + u32::try_from(k).expect("a name is short");
        let mut names = vec![(SymbolKind::Var(v), Span::new(file, t.span.start, byte(dot)))];
        let mut place = Place::Var(v);
        let mut dot = dot;
        loop {
            match self.prog.place_ty(&place) {
                crate::collection_types!() => break,
                Ty::User(tid) => {
                    let rest = &name[dot + 1..];
                    let Some(next) = rest.find('.') else {
                        return Ok(None);
                    };
                    let ut = self.prog.user_type(tid);
                    let Some(i) = ut.members.iter().position(|m| m.name == rest[..next] && !m.is_array()) else {
                        return Ok(None);
                    };
                    let member = MemberId(to_u32(i));
                    names.push((
                        SymbolKind::Member(tid, member),
                        Span::new(file, byte(dot + 1), byte(dot + 1 + next)),
                    ));
                    place = Place::Member {
                        base: Box::new(place),
                        member,
                    };
                    dot += 1 + next;
                }
                ty @ Ty::Ref { id, .. } => {
                    let rest = &name[dot + 1..];
                    let Some(next) = rest.find('.') else {
                        return Ok(None);
                    };
                    let Some(i) = self.prog.ref_type(id).field(&rest[..next]) else {
                        return Ok(None);
                    };
                    let field = FieldId(to_u32(i));
                    names.push((
                        SymbolKind::Field(id, field),
                        Span::new(file, byte(dot + 1), byte(dot + 1 + next)),
                    ));
                    let record = Expr {
                        span: Span::new(file, t.span.start, byte(dot)),
                        ty,
                        qb: ty,
                        kind: ExprKind::Load(place),
                    };
                    place = Place::Field {
                        record: Box::new(record),
                        field,
                    };
                    dot += 1 + next;
                }
                crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::Nothing => {
                    return Ok(None);
                }
            }
        }
        let head = Span::new(file, t.span.start, byte(dot));
        self.stmt.names.extend(names);
        let at = Span::new(file, byte(dot) + 1, t.span.end);
        self.named_op(place, head, at, &name[dot + 1..], suffix).map(Some)
    }

    /// The operation the member token `t` of a `FieldExpr` names, after the list or map place `place` written at
    /// `head` (`grid[0].Add`, `rows(1).Count`).
    pub(super) fn coll_op_of(&mut self, place: Place, head: Span, t: Tok) -> R<Named> {
        let (name, suffix) = self.split_name(t)?;
        self.named_op(place, head, t.span, &name, suffix)
    }

    /// The operation `name` (upper case, written at `at` with `suffix`) of the list or map place `place`; a name
    /// that is no operation of the place's type is the error that lists its operations.
    fn named_op(&mut self, place: Place, head: Span, at: Span, name: &str, suffix: Option<Ty>) -> R<Named> {
        let owner = match self.prog.place_ty(&place) {
            Ty::List(_) => Owner::List,
            Ty::Map(_) => Owner::Map,
            crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) | crate::ref_types!() => {
                unreachable!("an operation of a list or a map")
            }
        };
        let shown = show_bytes(self.text(at));
        if suffix.is_some() {
            return Err(self.error(at, format!("`{shown}`: an operation takes no type suffix")));
        }
        let Some(row) = find_op(owner, name) else {
            let (what, list) = owner_words(owner);
            return Err(self.error(at, format!("`{shown}` is no operation of {what}; {what} has {list}")));
        };
        // The formatter writes the name as the row spells it (design D13).
        let ty = self.prog.place_ty(&place);
        self.stmt.names.push((SymbolKind::CollOp(row.op, ty), at));
        Ok(Named { place, row, head, at })
    }

    /// An operation written as a statement (`names.Add "Ann"`, `CALL` not allowed).
    pub(super) fn coll_op_stmt(&mut self, stmt: ast::CallStmt, named: Named) -> R<()> {
        let name = named.row.name;
        if stmt.call_keyword().is_some() {
            return Err(self.error(
                named.at,
                format!("`{name}` is an operation: it is written without `CALL`"),
            ));
        }
        if !named.row.value {
            let shown = format!("{}.{name}", show_bytes(self.text(named.head)));
            self.call_needs_parens(stmt, &shown)?;
        }
        if let Some(bad) = stmt.unparsed_args() {
            self.coll_op_not_value(&named)?;
            let msg = format!(
                "cannot read the arguments of `{name}`; it is written `{}`",
                named.row.form
            );
            return Err(self.error(bad.span(), msg));
        }
        self.coll_op_run(stmt.node(), named, stmt.arg_list())
    }

    /// A statement that starts with an item or an element and ends in an operation (`grid[0].Add 5`, `rows(1).Add
    /// 5`; design D6 of `lists-and-maps`).
    pub(super) fn op_stmt(&mut self, stmt: ast::OpStmt) -> R<()> {
        let node = stmt.node();
        let target = self.need(stmt.target(), node.span())?;
        match self.field_or_op(target)? {
            FieldUse::Op(named) => {
                // Spec `language/collections`, "An operation statement takes parentheses where CALLPARENS is on".
                let on = self
                    .file_extensions(node.span().file)
                    .is_on(qb64rust_base::extensions::Feature::CallParens);
                if let Some(list) = stmt.arg_list().filter(|l| on && !named.row.value && !l.has_parens()) {
                    let shown = show_bytes(self.text(target.node().span()));
                    let args = show_bytes(self.text(list.node().span()));
                    let msg = format!(
                        "a call takes its arguments in parentheses: `{}({})`",
                        shown.trim(),
                        args.trim()
                    );
                    return Err(self.error(node.span(), msg));
                }
                self.coll_op_run(node, named, stmt.arg_list())
            }
            FieldUse::Place(_) => {
                let at = target.member().map_or(node.span(), |t| t.span);
                let shown = show_bytes(self.text(at));
                Err(self.error(
                    at,
                    format!("`{shown}` is a member, not an operation: expected `=` after it"),
                ))
            }
        }
    }

    /// The error of an operation that gives a value written as a statement.
    fn coll_op_not_value(&mut self, named: &Named) -> R<()> {
        if named.row.value {
            let name = named.row.name;
            let head = show_bytes(self.text(named.head));
            return Err(self.error(
                named.at,
                format!("`{name}` gives a value: use it in an expression, as in `PRINT {head}.{name}`"),
            ));
        }
        Ok(())
    }

    /// The operation `named` as the statement `node`, with the arguments `list`.
    fn coll_op_run(&mut self, node: qb64rust_syntax::tree::Node, named: Named, list: Option<ast::ArgList>) -> R<()> {
        self.coll_op_not_value(&named)?;
        let nodes = self.present_args(list)?;
        if let CollOp::ToArray | CollOp::FromArray = named.row.op {
            return self.list_array(node, named, &nodes);
        }
        let args = self.coll_args(&named, &nodes, node.span())?;
        self.push(
            node,
            StmtKind::CollOp {
                place: named.place,
                op: named.row.op,
                args,
            },
        );
        Ok(())
    }

    /// The error of an operation as the target of an assignment (`names.Count = 3`).
    pub(super) fn coll_op_assigned(&mut self, named: Named) -> super::Failed {
        let name = named.row.name;
        self.error(named.at, format!("`{name}` is an operation: it cannot be assigned to"))
    }

    /// An operation that gives a value (`names.Count`, `names.Find("a")`): `list` is its argument list, `None`
    /// for a name without parentheses.
    /// `Keys` and `Values`, which give a whole list, stand only where [`Self::coll_value`] takes one.
    pub(super) fn coll_op_value(&mut self, named: Named, list: Option<ast::ArgList>, span: Span) -> R<Expr> {
        let e = self.coll_op_expr(named, list, span)?;
        if let Ty::List(_) = e.ty {
            let shown = show_bytes(self.text(span));
            let ty = self.prog.type_name(e.ty);
            let msg = format!("`{shown}` gives a new `{ty}`: store it in a list variable first (`k = {shown}`)");
            return Err(self.error(span, msg));
        }
        Ok(e)
    }

    /// [`Self::coll_op_value`] without the refusal of a whole list.
    fn coll_op_expr(&mut self, named: Named, list: Option<ast::ArgList>, span: Span) -> R<Expr> {
        let name = named.row.name;
        if !named.row.value {
            return Err(self.error(named.at, format!("`{name}` gives no value: it is a statement")));
        }
        let nodes = self.present_args(list)?;
        let args = self.coll_args(&named, &nodes, span)?;
        let ty = match named.row.op {
            CollOp::Count | CollOp::Find | CollOp::Has => Ty::I32,
            // A new list of the keys or the values (spec `language/collections`, "A map's operations").
            CollOp::Keys | CollOp::Values => {
                let Ty::Map(id) = self.prog.place_ty(&named.place) else {
                    unreachable!("`Keys` and `Values` are a map's")
                };
                let (key, value) = self.prog.maps[id.0 as usize];
                let item = if named.row.op == CollOp::Keys { key } else { value };
                Ty::List(self.intern_list(item))
            }
            CollOp::Add
            | CollOp::Insert
            | CollOp::Remove
            | CollOp::Clear
            | CollOp::Sort
            | CollOp::Reverse
            | CollOp::ToArray
            | CollOp::FromArray => unreachable!("a statement operation"),
        };
        Ok(Expr {
            span,
            ty,
            qb: ty,
            kind: ExprKind::CollOp {
                place: Box::new(named.place),
                op: named.row.op,
                args,
            },
        })
    }

    /// The arguments of an operation, each converted to its parameter's type: an index to `_INTEGER64`, a value as
    /// an assignment to a variable of the item's type converts it. `span` is the whole statement or call.
    fn coll_args(&mut self, named: &Named, nodes: &[ast::Expr], span: Span) -> R<Vec<Expr>> {
        let row = named.row;
        if nodes.len() != row.params.len() {
            let msg = match row.params.len() {
                0 => format!("`{}` takes no argument", row.name),
                _ => format!("`{}` is written `{}`", row.name, row.form),
            };
            return Err(self.error(span, msg));
        }
        let ty = self.prog.place_ty(&named.place);
        let item = match ty {
            Ty::List(id) => self.prog.lists[id.0 as usize],
            Ty::Map(id) => self.prog.maps[id.0 as usize].1,
            crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) | crate::ref_types!() => {
                unreachable!("an operation of a list or a map")
            }
        };
        // Spec `language/collections`, "Asking a list" and "Sorting a list". A map's `Has` compares keys, which
        // always have an order.
        if row.owner == Owner::List && row.op == CollOp::Sort && matches!(item, Ty::Ref { .. }) {
            let msg = "`Sort` puts items in order, and shared records have none";
            return Err(self.error(named.at, msg));
        }
        if row.owner == Owner::List && matches!(row.op, CollOp::Find | CollOp::Has | CollOp::Sort) && !comparable(item)
        {
            let what = if let Ty::User(_) = item {
                "records"
            } else if let Ty::List(_) = item {
                "lists"
            } else {
                "maps"
            };
            return Err(self.error(
                named.at,
                format!("`{}` compares items, and {what} cannot be compared", row.name),
            ));
        }
        let mut out = Vec::new();
        for (&node, &param) in nodes.iter().zip(row.params) {
            let arg = match param {
                Param::Index => {
                    let e = self.expr(node)?;
                    if e.ty == Ty::Str {
                        return Err(self.error(e.span, "a list's index must be a number"));
                    }
                    self.store(e, Ty::I64)?
                }
                Param::Item => self.item_value(node, item, named.at)?,
                Param::Key => {
                    let Ty::Map(id) = ty else {
                        unreachable!("a key of a list's operation")
                    };
                    let key_ty = self.prog.maps[id.0 as usize].0;
                    let key = self.expr_or_enum(node)?;
                    let span = key.span;
                    self.assigned(key, key_ty, span)?
                }
                Param::Array => unreachable!("`list_array` takes `ToArray` and `FromArray`"),
            };
            out.push(arg);
        }
        Ok(out)
    }

    /// A value stored as an item of type `item` (the value of `Add` and `Insert`, an item of a literal, a field of a
    /// `NEW`): a list or a map of exactly that type, a record place of that `TYPE`, or any other value converted as
    /// an assignment to a
    /// variable of the item's type converts it. `target` is where the item's place is written, for an enum's error.
    pub(super) fn item_value(&mut self, node: ast::Expr, item: Ty, target: Span) -> R<Expr> {
        let span = node.node().span();
        match item {
            crate::collection_types!() => self.coll_value(node, item),
            Ty::User(_) => {
                let wanted = self.prog.type_name(item);
                match self.whole_place(super::whole::without_parens(node))? {
                    Some(place) if self.prog.place_ty(&place) == item => Ok(Expr {
                        span,
                        ty: item,
                        qb: item,
                        kind: ExprKind::Load(place),
                    }),
                    Some(_) => Err(self.error(span, format!("a value of `TYPE {wanted}` is required here"))),
                    None => {
                        self.expr(node)?;
                        let msg = format!("an item of `TYPE {wanted}` takes only a value of its `TYPE`");
                        Err(self.error(span, msg))
                    }
                }
            }
            crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | crate::ref_types!() => {
                let value = self.expr_or_ref(node)?;
                self.assigned(value, item, target)
            }
        }
    }

    /// `map.Keys` or `map.Values`, also after an item or an element (`index["a"].Keys`): the new list it gives, as a
    /// value; a member of that name, the place's value. `None` for any other expression, which is left unchecked:
    /// only a name whose last part is `KEYS` or `VALUES` is looked at.
    pub(super) fn keys_or_values(&mut self, node: ast::Expr) -> R<Option<Expr>> {
        let span = node.node().span();
        let named_so = |c: &Self, t: Tok| {
            let w = c.word(t);
            matches!(w.rsplit('.').next(), Some("KEYS" | "VALUES"))
        };
        match node {
            ast::Expr::NameRef(n) => {
                let t = self.need(n.name(), span)?;
                if !named_so(self, t) {
                    return Ok(None);
                }
                let (name, suffix) = self.split_var_name(t)?;
                match self.coll_op_named(t, &name, suffix)? {
                    Some(named) => self.coll_op_expr(named, None, span).map(Some),
                    None => Ok(None),
                }
            }
            ast::Expr::Field(f) if f.member().is_some_and(|t| named_so(self, t)) => match self.field_or_op(f)? {
                FieldUse::Op(named) => self.coll_op_expr(named, f.arg_list(), span).map(Some),
                FieldUse::Place(place) => {
                    let ty = self.prog.place_ty(&place);
                    Ok(Some(Expr {
                        span,
                        ty,
                        qb: ty,
                        kind: ExprKind::Load(place),
                    }))
                }
            },
            ast::Expr::Literal(_)
            | ast::Expr::Call(_)
            | ast::Expr::Field(_)
            | ast::Expr::Item(_)
            | ast::Expr::List(_)
            | ast::Expr::Interp(_)
            | ast::Expr::New(_)
            | ast::Expr::Nothing(_)
            | ast::Expr::Paren(_)
            | ast::Expr::Prefix(_)
            | ast::Expr::Bin(_) => Ok(None),
        }
    }

    /// The argument for a parameter of the list or map type `pty` (spec `language/collections`, "A collection as an
    /// argument"; design D8 of `lists-and-maps`): a variable, element or member of the type is passed itself, so the
    /// procedure changes it; in parentheses, or any other value of the type, a copy made for the call.
    pub(super) fn coll_arg(&mut self, node: ast::Expr, pty: Ty) -> R<Arg> {
        let made = to_u32(self.prog.vars.len());
        let value = self.coll_value(node, pty)?;
        if !matches!(node, ast::Expr::Paren(_))
            && let ExprKind::Load(place) = &value.kind
        {
            // An item is copied in and back (design D8): the procedure may move the list's items under it.
            if place.has_item() {
                return Ok(Arg::Item(place.clone()));
            }
            return Ok(Arg::Ref(place.clone()));
        }
        Ok(Arg::Temp(value, made))
    }

    /// A whole list or map of exactly type `ty`, where a value of it is taken: the right side of an assignment, an
    /// argument for a parameter of the type (spec `language/collections`, "A list and a map are values"; design D3
    /// and D8 of `lists-and-maps`). A place of the type in parentheses is the same value; the use makes it a copy.
    /// Anything else is the error that names the type wanted, and a list or map of another type names both.
    pub(super) fn coll_value(&mut self, node: ast::Expr, ty: Ty) -> R<Expr> {
        let span = node.node().span();
        let inner = super::whole::without_parens(node);
        if let ast::Expr::List(l) = inner {
            return self.list_literal(l, ty);
        }
        let wanted = self.prog.type_name(ty);
        if let Some(e) = self.keys_or_values(inner)? {
            if e.ty == ty {
                return Ok(Expr { span, ..e });
            }
            let msg = match e.ty {
                crate::collection_types!() => format!(
                    "a `{wanted}` cannot take a `{}`: the two types must be the same",
                    self.prog.type_name(e.ty)
                ),
                crate::numeric_types!()
                | Ty::Str
                | Ty::FixedStr(_)
                | Ty::Enum(_)
                | Ty::User(_)
                | crate::ref_types!() => {
                    format!("only a `{wanted}` can be stored or passed here")
                }
            };
            return Err(self.error(span, msg));
        }
        match self.whole_place(inner)? {
            Some(place) if self.prog.place_ty(&place) == ty => Ok(Expr {
                span,
                ty,
                qb: ty,
                kind: ExprKind::Load(place),
            }),
            Some(place) => {
                let other = self.prog.place_ty(&place);
                let msg = match other {
                    crate::collection_types!() => format!(
                        "a `{wanted}` cannot take a `{}`: the two types must be the same",
                        self.prog.type_name(other)
                    ),
                    crate::numeric_types!()
                    | Ty::Str
                    | Ty::FixedStr(_)
                    | Ty::Enum(_)
                    | Ty::User(_)
                    | crate::ref_types!() => {
                        format!("only a `{wanted}` can be stored or passed here")
                    }
                };
                Err(self.error(span, msg))
            }
            None => {
                let e = self.value_or_result(inner)?;
                if e.ty == ty {
                    // A FUNCTION's result (design D10 of `lists-and-maps`): a new list or map the caller holds.
                    return Ok(Expr { span, ..e });
                }
                let msg = match e.ty {
                    crate::collection_types!() => format!(
                        "a `{wanted}` cannot take a `{}`: the two types must be the same",
                        self.prog.type_name(e.ty)
                    ),
                    crate::numeric_types!()
                    | Ty::Str
                    | Ty::FixedStr(_)
                    | Ty::Enum(_)
                    | Ty::User(_)
                    | crate::ref_types!() => {
                        format!("only a `{wanted}` can be stored or passed here")
                    }
                };
                Err(self.error(span, msg))
            }
        }
    }

    /// `node` checked as a value where a FUNCTION's record, list or map result may stand whole (design D10 of
    /// `lists-and-maps`): the value of an assignment, an argument, the list after `IN`.
    pub(super) fn value_or_result(&mut self, node: ast::Expr) -> R<Expr> {
        let outer = self.whole_result.replace(node.node().span());
        let e = self.expr(node);
        self.whole_result = outer;
        e
    }
}

impl Checker<'_> {
    /// `list.ToArray a()` or `list.FromArray a()` (spec `language/collections`, "A list and an array"): the
    /// argument is a whole array of one dimension whose element type is the list's item type, and for `ToArray`
    /// a dynamic one.
    fn list_array(&mut self, node: qb64rust_syntax::tree::Node, named: Named, nodes: &[ast::Expr]) -> R<()> {
        let row = named.row;
        let to_array = row.op == CollOp::ToArray;
        let [arg] = nodes[..] else {
            return Err(self.error(node.span(), format!("`{}` is written `{}`", row.name, row.form)));
        };
        let span = arg.node().span();
        let shown = show_bytes(self.text(span));
        let Some((array, t)) = self.whole_array(arg) else {
            self.expr(arg).ok();
            let msg = format!(
                "`{}` takes a whole array, written with empty parentheses: `{}`",
                row.name, row.form
            );
            return Err(self.error(span, msg));
        };
        self.stmt.names.push((SymbolKind::Var(array), t.span));
        let item = match self.prog.place_ty(&named.place) {
            Ty::List(id) => self.prog.lists[id.0 as usize],
            Ty::Map(id) => self.prog.maps[id.0 as usize].1,
            crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) | crate::ref_types!() => {
                unreachable!("an operation of a list or a map")
            }
        };
        let elements = self.prog.var(array).ty;
        if elements != item {
            let msg = format!(
                "`{shown}` is an array of {}, and the list's items are {}",
                self.prog.a_type_name(elements),
                self.prog.a_type_name(item)
            );
            return Err(self.error(span, msg));
        }
        // An array parameter's count is found after the bodies: this use is one fact about it.
        let dims = self.settle_dims_for(array, 1, t, span, Some(row.name));
        if dims != 1 {
            let msg = format!("`{}` takes an array of one dimension; `{shown}` has {dims}", row.name);
            return Err(self.error(span, msg));
        }
        if to_array && let Some(msg) = self.fixed_array(array, &show_bytes(self.text(t.span))) {
            return Err(self.error(span, msg));
        }
        if to_array && let crate::Shape::Static { .. } = self.prog.var(array).shape {
            let msg =
                format!("`ToArray` gives the array new bounds, so `{shown}` must be dynamic: declare it with `REDIM`");
            return Err(self.error(span, msg));
        }
        self.push(
            node,
            StmtKind::ListArray {
                place: named.place,
                to_array,
                array,
            },
        );
        Ok(())
    }

    /// A list literal where a value of type `ty` is taken (spec `language/collections`, "A list literal"; design
    /// D16 of `lists-and-maps`): each value converted as an assignment to a variable of the item's type converts
    /// it, and refused where that assignment is. A map has no literal yet.
    fn list_literal(&mut self, lit: ast::ListLit, ty: Ty) -> R<Expr> {
        let span = lit.node().span();
        let at = lit.open().map_or(span, |t| t.span);
        let id = match ty {
            Ty::List(id) => id,
            Ty::Map(_) => {
                let msg = "a map has no literal yet: store each key with `m[key] = value`";
                return Err(self.error(at, msg));
            }
            crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) | crate::ref_types!() => {
                unreachable!("a literal where a list or map is taken")
            }
        };
        let item = self.prog.lists[id.0 as usize];
        let mut items = Vec::new();
        for node in lit.items() {
            let span = node.node().span();
            items.push(self.item_value(node, item, span)?);
        }
        Ok(Expr {
            span,
            ty,
            qb: ty,
            kind: ExprKind::ListLit { list: id, items },
        })
    }
}

/// Where a whole list or map stands that gets an error of its own (spec `language/collections`, "What a list or a
/// map is refused for"; [`Checker::coll_hint`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum CollHint {
    /// An item of `PRINT` or `WRITE`.
    Print,
    /// A side of a comparison.
    Compare,
    /// The argument of `LEN`.
    Len,
}

impl Checker<'_> {
    /// Checks `f` with the whole list or map written at `span` getting the error of `hint`.
    pub(super) fn with_coll_hint<T>(&mut self, span: Span, hint: CollHint, f: impl FnOnce(&mut Self) -> T) -> T {
        let outer = self.coll_hint.replace((span, hint));
        let out = f(self);
        self.coll_hint = outer;
        out
    }

    /// The error of a whole list or map (`ty`, written `shown` at `span`) where no value of its type is taken
    /// (design D3 and D11 of `lists-and-maps`): it names the type, and where [`Self::coll_hint`] marks the operand,
    /// says what to write instead.
    pub(super) fn whole_coll_error(&mut self, span: Span, ty: Ty, shown: &str) -> super::Failed {
        let ty_name = self.prog.type_name(ty);
        let what = if matches!(ty, Ty::List(_)) { "list" } else { "map" };
        let hint = self.coll_hint.filter(|&(at, _)| at == span).map(|(_, h)| h);
        let msg = match hint {
            Some(CollHint::Print) if what == "list" => format!(
                "`{shown}` is a `{ty_name}`, which is not printed whole: print its items with `FOR EACH`, as in \
                 `FOR EACH x IN {shown}: PRINT x: NEXT`"
            ),
            Some(CollHint::Print) => format!(
                "`{shown}` is a `{ty_name}`, which is not printed whole: print its keys and values with `FOR EACH`, \
                 as in `FOR EACH k IN {shown}: PRINT k; {shown}[k]: NEXT`"
            ),
            Some(CollHint::Compare) => {
                format!("`{shown}` is a `{ty_name}`: a {what} cannot be compared, only its items can")
            }
            Some(CollHint::Len) => {
                format!("`{shown}` is a `{ty_name}`, which has no length: its number of items is `.Count`")
            }
            None => format!("`{shown}` is a `{ty_name}`, which cannot be used here as a whole"),
        };
        self.error(span, msg)
    }
}

impl Checker<'_> {
    /// Why a value of type `ty`, for which [`crate::owns_heap`] holds, is refused where its bytes are taken (spec
    /// `language/collections`, "A collection in a TYPE"), with the predicate `has` ("has no fixed size"): "a list or
    /// a map has …" for a list or map, and for a record the member that holds one, "its member `MEMBERS` is a `LIST
    /// OF STRING`, which has …".
    pub(super) fn heap_why(&self, ty: Ty, has: &str) -> String {
        match crate::heap_member(&self.prog.types, ty) {
            Some((path, held)) => {
                let why = format!("its member `{path}` is {}, which {has}", self.prog.a_type_name(held));
                if matches!(held, Ty::Ref { .. }) {
                    format!("{why}: a reference has no meaning outside the running program")
                } else {
                    why
                }
            }
            None if matches!(ty, Ty::Ref { .. }) => {
                format!("a reference {has}, and no meaning outside the running program")
            }
            None => format!("a list or a map {has}"),
        }
    }

    /// The error of `_MEM`, `VARPTR`, `COMMON` and the like (`word`) given a value of type `ty` that holds a list
    /// or a map, which `has` no fixed address or no bytes to pass.
    pub(super) fn heap_error(&self, word: &str, ty: Ty, has: &str) -> String {
        let why = self.heap_why(ty, has);
        format!("`{word}` cannot take {} value: {why}", self.prog.a_type_name(ty))
    }
}

/// Whether items of type `t` have `=`: a record of a `TYPE`, a list and a map do not. All that do but shared records
/// have `<` too.
fn comparable(t: Ty) -> bool {
    !matches!(t, Ty::User(_) | Ty::List(_) | Ty::Map(_))
}

/// "a list" or "a map", and its operations' names as a list in words.
fn owner_words(owner: Owner) -> (&'static str, String) {
    let names: Vec<&str> = ops_of(owner).map(|r| r.name).collect();
    let list = match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => names.join(""),
    };
    let what = match owner {
        Owner::List => "a list",
        Owner::Map => "a map",
    };
    (what, list)
}
