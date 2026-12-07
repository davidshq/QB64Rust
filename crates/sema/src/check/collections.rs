//! The operations of a list and a map (spec `language/collections`; OpenSpec change `lists-and-maps`, design D6):
//! a dotted name whose part before the dot is a visible list or map variable is that variable's operation, looked
//! up in [`COLLECTION_OPS`], before a SUB or FUNCTION of the dotted name is looked up. Three forms reach it: a
//! statement (`names.Add "Ann"`), a name in an expression (`names.Count`) and a call in one (`names.Find("a")`).

use super::{Checker, R};
use crate::{Expr, ExprKind, Place, StmtKind, SymbolKind, Ty};
use qb64rust_base::{Span, show_bytes};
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
        if matches!(row.op, CollOp::ToArray | CollOp::FromArray) {
            return Err(self.unsupported(named.at, format!("the operation `{}`", row.name)));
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
