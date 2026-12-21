//! `BYREF` parameters and arguments where the extension `PARAMS` is on (spec `language/procedures`, "BYREF
//! parameters and arguments"; OpenSpec change `parameter-passing`, design 5 and 8): which argument a call marks,
//! what a `BYREF` argument may be, and the marks no call took.

use super::{Checker, Failed, R};
use crate::{Arg, ExprKind, Place, ProcId, Ty, VarId};
use qb64rust_base::extensions::Feature;
use qb64rust_base::{Span, show_bytes};
use qb64rust_syntax::SyntaxKind;
use qb64rust_syntax::ast;
use qb64rust_syntax::tree::{Element, Node};

impl Checker<'_> {
    /// Notes every argument marked `BYREF` below `node`, by its expression's span. A `$IF` branch not taken is no
    /// code.
    pub(super) fn collect_byref_marks(&mut self, node: Node) {
        for child in node.children() {
            let Element::Node(n) = child else { continue };
            if matches!(n.kind(), SyntaxKind::MetaStmt | SyntaxKind::InactiveCode) {
                continue;
            }
            if let Some(arg) = ast::ByRefArg::cast(n)
                && let (Some(word), Some(e)) = (arg.keyword(), arg.expr())
            {
                self.byref_marks.insert(e.node().span(), word);
            }
            self.collect_byref_marks(n);
        }
    }

    /// The `BYREF` word before the argument `node`, if it has one; the call takes it.
    fn byref_mark(&mut self, node: ast::Expr) -> Option<qb64rust_syntax::tree::Tok> {
        let span = node.node().span();
        let word = self.byref_marks.get(&span).copied()?;
        self.byref_taken.insert(span);
        Some(word)
    }

    /// Whether the file of `span` has `PARAMS` on, so that its calls write `BYREF`.
    fn params_on(&self, span: Span) -> bool {
        self.file_extensions(span.file).is_on(Feature::Params)
    }

    /// The parameter's name as its header writes it.
    fn param_name(&self, param: VarId) -> String {
        self.param_shown
            .get(&param)
            .cloned()
            .unwrap_or_else(|| self.prog.var(param).name.clone())
    }

    /// The marks of argument `node` for parameter `k` of procedure `p` (spec `language/procedures`, "The header and
    /// the call agree on BYREF"): `Some(arg)` for a `BYREF` parameter, passed as [`Self::byref_arg`] says; `None`
    /// for any other, which the caller passes as before. A mark before an argument whose parameter has none is an
    /// error at the mark. A `BYREF` parameter's argument without one is an error at the argument in a file with
    /// `PARAMS` on; a file with it off cannot write one (design 8).
    pub(super) fn byref_marks_of(&mut self, (p, k): (ProcId, usize), node: ast::Expr, param: VarId) -> R<Option<Arg>> {
        let byref = self.prog.proc(p).byref.get(k).copied().unwrap_or(false);
        let mark = self.byref_mark(node);
        if let Some(word) = mark
            && !byref
        {
            let msg = format!(
                "the parameter `{}` is not `BYREF`: write the argument without `BYREF`",
                self.param_name(param)
            );
            return Err(self.error(word.span, msg));
        }
        if !byref {
            return Ok(None);
        }
        let span = node.node().span();
        if mark.is_none() && self.params_on(span) {
            let shown = show_bytes(self.text(span));
            let shown = shown.trim();
            // `BYREF (q)` is an element of an array named `byref`, and `BYREF -1` a subtraction from a variable
            // named `byref`: the word stays free as a name (design 3). Only a blank or `(` after it says so:
            // `byrefs`, `byref&` and `byref.n` are names.
            let rest = shown
                .get(..5)
                .is_some_and(|w| w.eq_ignore_ascii_case("BYREF"))
                .then(|| &shown[5..])
                .filter(|r| r.starts_with(|c: char| c.is_ascii_whitespace() || c == '('))
                .map(str::trim_start);
            let msg = if let Some(rest) = rest {
                let reads = if rest.starts_with('(') {
                    "an element of an array named `byref`"
                } else {
                    "an expression with a variable named `byref`"
                };
                format!(
                    "the parameter `{}` is `BYREF`, and `{shown}` reads as {reads}: write `BYREF` before a variable, \
                     without parentheses",
                    self.param_name(param)
                )
            } else {
                format!(
                    "the parameter `{}` is `BYREF`: write `BYREF {shown}` to let the procedure change it",
                    self.param_name(param)
                )
            };
            return Err(self.error(span, msg));
        }
        self.byref_arg(node, param).map(Some)
    }

    /// The argument for the `BYREF` parameter `param` (spec `language/procedures`, "What a BYREF argument may be"):
    /// a variable, an element, a member or a whole array written `name()`, of the parameter's type, which the
    /// procedure works on. A list's or map's item is copied in and back, as an item is for any parameter that
    /// shares it (design D8 of `lists-and-maps`).
    fn byref_arg(&mut self, node: ast::Expr, param: VarId) -> R<Arg> {
        let span = node.node().span();
        let pty = self.prog.var(param).ty;
        if self.prog.var(param).is_array() {
            return self.array_arg(node, param);
        }
        if matches!(node, ast::Expr::Paren(_)) {
            return Err(self.not_a_place(span));
        }
        match pty {
            Ty::User(_) => self.type_arg(node, pty),
            crate::collection_types!() => {
                let arg = self.coll_arg(node, pty)?;
                if let Arg::Temp(..) = arg {
                    return Err(self.not_a_place(span));
                }
                Ok(arg)
            }
            crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | crate::ref_types!() => {
                if let Some((_, t)) = self.whole_array(node) {
                    let shown = show_bytes(self.text(t.span));
                    let msg = format!("the whole array `{shown}()` cannot be passed to a parameter that is no array");
                    return Err(self.error(span, msg));
                }
                let e = match pty {
                    Ty::Enum(_) => self.expr_or_enum(node)?,
                    crate::ref_types!() => self.expr_or_ref(node)?,
                    crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::User(_) | crate::collection_types!() => {
                        self.expr(node)?
                    }
                };
                let ExprKind::Load(place) = e.kind else {
                    return Err(self.not_a_place(span));
                };
                let ty = self.prog.place_ty(&place);
                // A `STRING * n` variable, element or member shares a `STRING` parameter, also one written
                // `STRING * n`, as without the mark: the procedure's stores reach it cut and padded (measured,
                // `v21_c_fixed_args`).
                let fixed = pty == Ty::Str && matches!(ty, Ty::FixedStr(_));
                if fixed && place.has_item() {
                    let msg = "a `STRING * n` member of a list's or map's item as an argument";
                    return Err(self.unsupported(span, msg));
                }
                if ty != pty && !fixed {
                    let msg = format!(
                        "`{}` is `{}` and the parameter `{}` is `{}`: a `BYREF` argument has the parameter's type",
                        show_bytes(self.text(span)).trim(),
                        self.prog.type_name(ty),
                        self.param_name(param),
                        self.prog.type_name(pty)
                    );
                    return Err(self.error(span, msg));
                }
                // An element of a `_BIT` array is packed, so it has no address (`Checker::one_arg`).
                if matches!(ty, Ty::Bit { .. })
                    && let Place::Element { .. } = place
                {
                    let msg = "an element of a `_BIT` array cannot be passed to a `_BIT` parameter of its width";
                    return Err(self.error(span, msg));
                }
                if place.has_item() {
                    return Ok(Arg::Item(place));
                }
                Ok(Arg::Ref(place))
            }
        }
    }

    /// The error of a `BYREF` argument that is no place.
    fn not_a_place(&mut self, span: Span) -> Failed {
        let shown = show_bytes(self.text(span));
        let msg = format!(
            "a `BYREF` argument is a variable, an array element, a member or a whole array: `{}` is none",
            shown.trim()
        );
        self.error(span, msg)
    }

    /// The `BYREF` marks no call took, after every body is checked: before an argument of a built-in, an array's
    /// index or a procedure that is no SUB or FUNCTION of the program. Each is an error at the mark, unless its line
    /// has an error already, which kept the call from being checked.
    pub(super) fn stray_byref_marks(&mut self) {
        let mut stray: Vec<_> = self
            .byref_marks
            .iter()
            .filter(|(span, _)| !self.byref_taken.contains(span))
            .map(|(_, &word)| word)
            .collect();
        stray.sort_by_key(|w| (w.span.file, w.span.start));
        for word in stray {
            let line = |c: &Self, s: Span| c.map.file(s.file).line_col(s.start).0;
            let at = line(self, word.span);
            let parse_error = self
                .program
                .trees
                .iter()
                .filter(|t| t.file == word.span.file)
                .any(|t| t.diagnostics.errors().any(|d| line(self, d.span) == at));
            let error = self
                .diags
                .errors()
                .any(|d| d.span.file == word.span.file && line(self, d.span) == at);
            if parse_error || error {
                continue;
            }
            self.stmt.stmt_error = false;
            let msg = "`BYREF` stands before an argument of a SUB or FUNCTION whose parameter is `BYREF`";
            let _ = self.error(word.span, msg);
        }
    }
}
