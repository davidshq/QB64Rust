//! The operations of a list and a map (spec `language/collections`; OpenSpec change `lists-and-maps`, design D6):
//! a dotted name whose part before the dot is a visible list or map variable is that variable's operation, looked
//! up in [`COLLECTION_OPS`], before a SUB or FUNCTION of the dotted name is looked up. Three forms reach it: a
//! statement (`names.Add "Ann"`), a name in an expression (`names.Count`) and a call in one (`names.Find("a")`).

use super::{Checker, R};
use crate::{Arg, Expr, ExprKind, Place, StmtKind, SymbolKind, Ty};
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
    /// first dot is a visible list or map variable; `None` for any other name. A name after the dot that is no
    /// operation of the variable's type is the error that lists its operations.
    pub(super) fn coll_op_named(&mut self, t: Tok, name: &str, suffix: Option<Ty>) -> R<Option<Named>> {
        let Some(dot) = name.find('.') else {
            return Ok(None);
        };
        let Some(v) = self.lookup_var(name[..dot].to_string(), None) else {
            return Ok(None);
        };
        let owner = match self.prog.var(v).ty {
            Ty::List(_) => Owner::List,
            Ty::Map(_) => Owner::Map,
            crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) => return Ok(None),
        };
        // The written name has the dot at the same byte as the upper-case one.
        let file = t.span.file;
        let dot_at = t.span.start + u32::try_from(dot).expect("a name is short");
        let head = Span::new(file, t.span.start, dot_at);
        self.stmt.names.push((SymbolKind::Var(v), head));
        let at = Span::new(file, dot_at + 1, t.span.end);
        let shown = show_bytes(self.text(at));
        if suffix.is_some() {
            return Err(self.error(at, format!("`{shown}`: an operation takes no type suffix")));
        }
        let Some(row) = find_op(owner, &name[dot + 1..]) else {
            let (what, list) = owner_words(owner);
            return Err(self.error(at, format!("`{shown}` is no operation of {what}; {what} has {list}")));
        };
        Ok(Some(Named {
            place: Place::Var(v),
            row,
            head,
            at,
        }))
    }

    /// An operation written as a statement (`names.Add "Ann"`, `CALL` not allowed).
    pub(super) fn coll_op_stmt(&mut self, stmt: ast::CallStmt, named: Named) -> R<()> {
        let node = stmt.node();
        let name = named.row.name;
        if stmt.call_keyword().is_some() {
            return Err(self.error(
                named.at,
                format!("`{name}` is an operation: it is written without `CALL`"),
            ));
        }
        if named.row.value {
            let head = show_bytes(self.text(named.head));
            return Err(self.error(
                named.at,
                format!("`{name}` gives a value: use it in an expression, as in `PRINT {head}.{name}`"),
            ));
        }
        if let Some(bad) = stmt.unparsed_args() {
            let msg = format!(
                "cannot read the arguments of `{name}`; it is written `{}`",
                named.row.form
            );
            return Err(self.error(bad.span(), msg));
        }
        let nodes = self.present_args(stmt.arg_list())?;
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
    pub(super) fn coll_op_value(&mut self, named: Named, list: Option<ast::ArgList>, span: Span) -> R<Expr> {
        let name = named.row.name;
        if !named.row.value {
            return Err(self.error(named.at, format!("`{name}` gives no value: it is a statement")));
        }
        let nodes = self.present_args(list)?;
        let args = self.coll_args(&named, &nodes, span)?;
        let ty = match named.row.op {
            CollOp::Count | CollOp::Find | CollOp::Has => Ty::I32,
            CollOp::Keys | CollOp::Values => unreachable!("refused by `coll_args` until task 4.2"),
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
            crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) => {
                unreachable!("an operation of a list or a map")
            }
        };
        // Spec `language/collections`, "Asking a list" and "Sorting a list". A map's `Has` compares keys, which
        // always have an order.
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
        if let Ty::Map(_) = ty {
            return Err(self.unsupported(named.at, "an operation of a map"));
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
                Param::Item => {
                    if !comparable(item) {
                        let span = node.node().span();
                        return Err(self.unsupported(span, "a record, a list or a map as an operation's value"));
                    }
                    let value = self.expr_or_enum(node)?;
                    self.assigned(value, item, named.at)?
                }
                Param::Key | Param::Array => unreachable!("refused above"),
            };
            out.push(arg);
        }
        Ok(out)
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
            // Task 4.3 copies an item in and back: the procedure may move the list's items under it.
            if place.has_item() {
                return Err(self.unsupported(value.span, "a list's item as an argument by reference"));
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
                    crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) => {
                        format!("only a `{wanted}` can be stored or passed here")
                    }
                };
                Err(self.error(span, msg))
            }
            None => {
                self.expr(inner)?;
                Err(self.error(span, format!("only a `{wanted}` can be stored or passed here")))
            }
        }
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
            crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) => {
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
        // An item kind that copies records, lists and maps between an array and a list: task 4.1.
        if let Ty::User(_) | crate::collection_types!() = item {
            let msg = format!("the operation `{}` of a list of records, lists or maps", row.name);
            return Err(self.unsupported(named.at, msg));
        }
        // An array parameter's count is found after the bodies: this use is one fact about it.
        let dims = self.settle_dims_for(array, 1, t, span, Some(row.name));
        if dims != 1 {
            let msg = format!("`{}` takes an array of one dimension; `{shown}` has {dims}", row.name);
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
            crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) => {
                unreachable!("a literal where a list or map is taken")
            }
        };
        let item = self.prog.lists[id.0 as usize];
        let mut items = Vec::new();
        for node in lit.items() {
            let value = match item {
                // A nested literal and a record item: task 4.1 of `lists-and-maps`.
                Ty::User(_) | crate::collection_types!() => {
                    let msg = "a record, a list or a map as an item of a list literal";
                    return Err(self.unsupported(node.node().span(), msg));
                }
                crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) => {
                    let value = self.expr_or_enum(node)?;
                    let span = value.span;
                    self.assigned(value, item, span)?
                }
            };
            items.push(value);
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
            // Task 5.1 of `lists-and-maps` words this with `FOR EACH` once it loops over a list.
            Some(CollHint::Print) if what == "list" => format!(
                "`{shown}` is a `{ty_name}`, which is not printed whole: print its items one by one, as in \
                 `FOR i = 0 TO {shown}.Count - 1`"
            ),
            Some(CollHint::Print) => format!("`{shown}` is a `{ty_name}`, which is not printed whole"),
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

/// Whether items of type `t` have `=` and `<`: a record, a list and a map have neither.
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
