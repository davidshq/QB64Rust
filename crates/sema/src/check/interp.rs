//! Interpolated strings: `$"…{expression}…"` where the extension `INTERPOLATION` is on (spec
//! `language/string-interpolation`; OpenSpec change `string-interpolation`). The string is the joining, left to
//! right, of its text pieces and the text of each expression's value (design 8): a string as it is, a number as
//! `_TOSTR$` with one argument gives it. Nothing new reaches the IR: a joining and a call of `_TOSTR$`.

use super::expr::Use;
use super::{Checker, R};
use crate::{ConvKind, Expr, ExprKind, Ty};
use qb64rust_base::{Span, show_bytes};
use qb64rust_syntax::ast::{self, InterpPart, interp_text_value};

impl Checker<'_> {
    /// The value of the interpolated string `node`, whose span is `span`.
    pub(super) fn interp_string(&mut self, node: ast::InterpString, span: Span) -> R<Expr> {
        let mut joined: Option<Expr> = None;
        for part in node.parts() {
            let piece = match part {
                InterpPart::Text(t) => {
                    let text = self.literal_text(t.span)?;
                    Expr {
                        span: t.span,
                        ty: Ty::Str,
                        qb: Ty::Str,
                        kind: ExprKind::Str(interp_text_value(&text)),
                    }
                }
                InterpPart::Hole(hole) => {
                    let at = hole.node().span();
                    let inner = self.need(hole.expr(), at)?;
                    self.interp_value(inner)?
                }
            };
            joined = Some(match joined {
                None => piece,
                Some(left) => Expr {
                    span,
                    ty: Ty::Str,
                    qb: Ty::Str,
                    kind: ExprKind::Concat(Box::new(left), Box::new(piece)),
                },
            });
        }
        let mut e = joined.unwrap_or(Expr {
            span,
            ty: Ty::Str,
            qb: Ty::Str,
            kind: ExprKind::Str(Vec::new()),
        });
        e.span = span;
        Ok(e)
    }

    /// The text of the value in one pair of braces (spec `language/string-interpolation`, "The text of a value in
    /// an interpolated string"): a string as it is, a number through `_TOSTR$`, an enum's value as `PRINT` writes
    /// it, its member's name or `Hue(99)` (Q19 of the specification), any other type an error at it. A record, a
    /// whole array, a list and a map get the errors of a value of that kind.
    ///
    /// A string other than a literal is copied where it stands ([`ConvKind::Copy`]): a later pair of braces that
    /// changes the variable does not change the text already taken (`$"{s$}{Change$()}"`), and `$"{s$}"` is a
    /// value, never the variable `s$` passed by reference.
    fn interp_value(&mut self, node: ast::Expr) -> R<Expr> {
        let at = node.node().span();
        let e = self.expr_as(node, Use::Enum)?;
        if let Ty::Enum(id) = e.qb {
            return Ok(Expr {
                span: e.span,
                ty: Ty::Str,
                qb: Ty::Str,
                kind: ExprKind::EnumLookup {
                    id,
                    op: crate::EnumOp::Text,
                    arg: Box::new(Expr { qb: Ty::I32, ..e }),
                },
            });
        }
        if e.qb.is_string() {
            if matches!(e.kind, ExprKind::Str(_)) {
                return Ok(e);
            }
            return Ok(Expr {
                span: e.span,
                ty: Ty::Str,
                qb: Ty::Str,
                kind: ExprKind::Convert {
                    how: ConvKind::Copy,
                    from: Box::new(e),
                },
            });
        }
        if e.qb.is_numeric() {
            return self.tostr_of(e, at);
        }
        let shown = show_bytes(self.text(at));
        let what = self.prog.a_type_name(e.qb);
        Err(self.error(
            at,
            format!("an interpolated string holds the text of a number or a string, and `{shown}` is {what}"),
        ))
    }
}
