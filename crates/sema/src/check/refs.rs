//! Shared records (spec `language/shared-records`; OpenSpec change `ref-type`): the `REF TYPE` blocks of pass 1,
//! the type words `type OR NOTHING`, where a shared record type may stand, and the words `REF`, `NEW` and
//! `NOTHING` where a file does not have them.
//!
//! Pass 1 reads the blocks in two steps around the `TYPE` blocks (design D3): first every `REF TYPE`'s name, so a
//! `TYPE` member and another `REF TYPE` may name it in either order, then, after the `TYPE`s, every field, which
//! may be of a `TYPE`.

use super::decl::name_end;
use super::{Checker, Failed, R, Skips};
use crate::{Arg, BinOp, Expr, ExprKind, FieldId, RefField, RefId, RefType, SymbolKind, Ty};
use qb64rust_base::extensions::{Feature, Spelling};
use qb64rust_base::{Span, show_bytes, to_u32};
use qb64rust_syntax::ast;
use qb64rust_syntax::tree::Tok;

impl Checker<'_> {
    /// Pass 1, before the `TYPE` blocks: the name of each `REF TYPE` block in file order, as a type with no fields
    /// yet. Gives the id of each block, `None` for one with an error, whose name then counts as a type that was
    /// not entered.
    pub(super) fn declare_ref_names(&mut self, blocks: &[ast::TypeBlock], skips: &Skips) -> Vec<Option<RefId>> {
        let mut ids = Vec::new();
        for &b in blocks {
            let s = b.node();
            if skips.past_cap(s) {
                break;
            }
            if !skips.usable(s) {
                ids.push(None);
                continue;
            }
            self.stmt.stmt_error = false;
            let id = self.declare_ref_name(b).ok();
            if id.is_none()
                && let Some(t) = b.header().and_then(|h| h.name())
            {
                let word = self.text(t.span);
                let name = show_bytes(&word[..name_end(word)].to_ascii_uppercase());
                self.types_failed.insert(name);
            }
            ids.push(id);
            self.flush_names();
        }
        ids
    }

    /// The name of one `REF TYPE` block (spec "The REF TYPE block").
    fn declare_ref_name(&mut self, b: ast::TypeBlock) -> R<RefId> {
        let span = b.node().span();
        let header = self.need(b.header(), span)?;
        let name_tok = self.need(header.name(), header.node().span())?;
        let (name, suffix) = self.split_name(name_tok)?;
        let shown = show_bytes(self.text(name_tok.span));
        if name.contains('.') {
            return Err(self.error(name_tok.span, format!("a `REF TYPE` name cannot have a dot: `{shown}`")));
        }
        if suffix.is_some() {
            return Err(self.error(
                name_tok.span,
                format!("a `REF TYPE` name cannot have a type suffix: `{shown}`"),
            ));
        }
        if self.keyword_at(&name, name_tok.span)
            || super::places::TYPE_WORDS.contains(&name.as_str())
            || qb64rust_builtins::find_any(name.as_bytes()).next().is_some()
        {
            let msg = format!("`{shown}` is a word of the language, which cannot name a `REF TYPE`");
            return Err(self.error(name_tok.span, msg));
        }
        self.module_name_taken(name_tok, &name, false)?;
        if let Some(&id) = self.refs_by_name.get(&name) {
            let line = self.line(self.prog.ref_type(id).span);
            let msg = format!("`{shown}` is the name of the `REF TYPE` of line {line} already");
            return Err(self.error(name_tok.span, msg));
        }
        if let Some(id) = self.enum_named(&name) {
            let line = self.line(self.prog.enum_of(id).span);
            let msg = format!("`{shown}` is the name of the enum of line {line} already");
            return Err(self.error(name_tok.span, msg));
        }
        let id = RefId(to_u32(self.prog.refs.len()));
        self.prog.refs.push(RefType {
            name: shown,
            fields: Vec::new(),
            span: name_tok.span,
        });
        self.refs_by_name.insert(name, id);
        self.stmt.names.push((SymbolKind::RefType(id), name_tok.span));
        self.prog.symbols.mark_declared(SymbolKind::RefType(id));
        Ok(id)
    }

    /// Pass 1, after the `TYPE` blocks: the fields of each `REF TYPE` block `declare_ref_names` entered, then the
    /// check that no circle of fields that must refer to a record stands among them.
    pub(super) fn declare_ref_fields(&mut self, blocks: &[ast::TypeBlock], ids: &[Option<RefId>]) {
        for (&b, &id) in blocks.iter().zip(ids) {
            let Some(id) = id else { continue };
            self.stmt.stmt_error = false;
            if let Ok(fields) = self.ref_fields(b, id) {
                self.prog.refs[id.0 as usize].fields = fields;
            }
            self.flush_names();
        }
        self.ref_circles();
    }

    /// The fields of one block (spec "The REF TYPE block"): any type a variable may have but `_BIT`, never an
    /// array.
    fn ref_fields(&mut self, b: ast::TypeBlock, id: RefId) -> R<Vec<RefField>> {
        let mut fields: Vec<RefField> = Vec::new();
        // Where each field's name stands, for its symbol, which a block with an error does not get.
        let mut names: Vec<Span> = Vec::new();
        for field in b.fields() {
            let fspan = field.node().span();
            let a = self.need(field.as_clause(), fspan)?;
            let ty = self.type_of_in(a, false, super::decl::AsPlace::Decl)?;
            if let Ty::Bit { .. } = ty {
                return Err(self.error(a.node().span(), "a field of a `REF TYPE` cannot be a `_BIT`"));
            }
            for f in field.names() {
                let t = self.need(f.name(), f.node().span())?;
                let shown = show_bytes(self.text(t.span));
                if f.bounds().is_some() {
                    let item = self.prog.type_name(ty);
                    let msg = format!("a field of a `REF TYPE` cannot be an array: use a `LIST OF {item}`");
                    return Err(self.error(f.node().span(), msg));
                }
                let (name, suffix) = self.split_name(t)?;
                if suffix.is_some() || super::proc::fixed_name(&self.name_text(t)).is_some() {
                    return Err(self.error(t.span, format!("a field cannot have a type suffix: `{shown}`")));
                }
                if name.contains('.') {
                    return Err(self.error(t.span, format!("a field's name cannot have a dot: `{shown}`")));
                }
                if fields.iter().any(|m| m.name.eq_ignore_ascii_case(&name)) {
                    return Err(self.error(t.span, format!("a second field `{shown}`")));
                }
                fields.push(RefField { name: shown, ty });
                names.push(t.span);
            }
        }
        for (i, &at) in names.iter().enumerate() {
            let kind = SymbolKind::Field(id, FieldId(to_u32(i)));
            self.stmt.names.push((kind, at));
            self.prog.symbols.mark_declared(kind);
        }
        Ok(fields)
    }

    /// The error at the first `REF TYPE` of each circle of fields that must refer to a record (spec "A field that
    /// must refer to a record", scenario "Neither can be made first"): no record of the circle can be made first.
    fn ref_circles(&mut self) {
        let n = self.prog.refs.len();
        // `edges[i]`: the types a record of type `i` must refer to, each with the first field that does.
        let edges: Vec<Vec<(usize, String)>> = self
            .prog
            .refs
            .iter()
            .map(|r| {
                r.fields
                    .iter()
                    .filter_map(|f| {
                        if let Ty::Ref { id, nothing: false } = f.ty {
                            Some((id.0 as usize, f.name.clone()))
                        } else {
                            None
                        }
                    })
                    .collect()
            })
            .collect();
        let reach = |from: usize| -> Vec<bool> {
            let mut seen = vec![false; n];
            let mut stack: Vec<usize> = edges[from].iter().map(|e| e.0).collect();
            while let Some(k) = stack.pop() {
                if !seen[k] {
                    seen[k] = true;
                    stack.extend(edges[k].iter().map(|e| e.0));
                }
            }
            seen
        };
        let reached: Vec<Vec<bool>> = (0..n).map(reach).collect();
        let mut reported = vec![false; n];
        for i in 0..n {
            if reported[i] || !reached[i][i] {
                continue;
            }
            let circle: Vec<usize> = (0..n).filter(|&k| reached[i][k] && reached[k][i]).collect();
            for &k in &circle {
                reported[k] = true;
            }
            let name = self.prog.refs[i].name.clone();
            let field = edges[i]
                .iter()
                .find(|e| circle.contains(&e.0))
                .map(|e| e.1.clone())
                .unwrap_or_default();
            let msg = if circle.len() == 1 {
                format!(
                    "each `{name}` must refer to another `{name}`, so none can be made first: write `OR NOTHING` after \
                     the type of the field `{field}`"
                )
            } else {
                let names: Vec<String> = circle
                    .iter()
                    .map(|&k| format!("`{}`", self.prog.refs[k].name))
                    .collect();
                format!(
                    "the shared record types {} must refer to one another, so none of them can be made first: \
                     write `OR NOTHING` after the type of one of their fields, such as `{field}` of `{name}`",
                    names.join(" and ")
                )
            };
            let span = self.prog.refs[i].span;
            // Each circle has its error, not only the first.
            self.stmt.stmt_error = false;
            self.error(span, msg);
        }
    }

    /// The shared record type the type words `words` (in capitals) name, with `OR NOTHING` at their end where the
    /// file has the word: `None` when they name none and do not end so. `OR NOTHING` after any other type is the
    /// error (spec "A reference that may be NOTHING"). `toks` are the clause's type words, where the name is
    /// recorded as a reference of its symbol.
    pub(super) fn ref_type_of(&mut self, span: Span, words: &[String], toks: &[Tok]) -> Option<R<Ty>> {
        let nothing_word = match self.file_extensions(span.file).spelling(Feature::RefTypes) {
            Some(Spelling::Underscore) => "_NOTHING",
            Some(Spelling::Plain) => "NOTHING",
            None => "",
        };
        let (base, nothing) = match words {
            [rest @ .., or, last] if !nothing_word.is_empty() && or == "OR" && last == nothing_word => (rest, true),
            _ => (words, false),
        };
        let text = base.join(" ");
        if let Some(&id) = self.refs_by_name.get(&text) {
            let at = toks.iter().find(|&&t| self.word(t) == text).map_or(span, |t| t.span);
            return Some(self.ref_use_on(at, id).map(|()| {
                self.stmt.names.push((SymbolKind::RefType(id), at));
                Ty::Ref { id, nothing }
            }));
        }
        if nothing {
            let msg =
                format!("`OR {nothing_word}` stands only after a shared record type (`REF TYPE`), not after `{text}`");
            return Some(Err(self.error(span, msg)));
        }
        None
    }

    /// The error of a use at `at` of the shared record type `id`, which a module brought into a file that does not
    /// turn `REFTYPES` on (spec "Shared records with the feature off").
    fn ref_use_on(&mut self, at: Span, id: RefId) -> R<()> {
        if self.file_extensions(at.file).is_on(Feature::RefTypes) {
            return Ok(());
        }
        let msg = format!(
            "`{}` is a shared record type (`REF TYPE`), which this file does not turn on: add the line \
             `$EXTENSIONS:REFTYPES` before its first statement",
            self.prog.ref_type(id).name
        );
        Err(self.error(at, msg))
    }

    /// The error of a declaration of a shared record type that must refer to a record where none is given (spec
    /// "Where a shared record type may stand"): an array's elements, or a variable declared without a value.
    /// `name` is the declared name as written, `array` whether it is an array, `valued` whether a value is given.
    pub(super) fn ref_decl_allowed(&mut self, name: Tok, ty: Ty, array: bool, valued: bool) -> R<()> {
        let Ty::Ref { id, nothing: false } = ty else {
            return Ok(());
        };
        let shown = show_bytes(self.text(name.span));
        let ty_name = self.prog.ref_type(id).name.clone();
        if array {
            let msg = format!(
                "an array's elements start as `NOTHING`: write `AS {ty_name} OR NOTHING`, or use a `LIST OF {ty_name}`"
            );
            return Err(self.error(name.span, msg));
        }
        if valued {
            return Ok(());
        }
        let shown = shown.split('(').next().unwrap_or_default().trim_end().to_string();
        let mut msg = format!(
            "`{shown}` must refer to a record from the start: write `DIM {shown} AS {ty_name} = NEW {ty_name}(…)`, or `DIM \
             {shown} AS {ty_name} OR NOTHING`"
        );
        if !self.file_extensions(name.span.file).is_on(Feature::DimInit) {
            msg.push_str("; a value in `DIM` needs `$EXTENSIONS:DIMINIT`");
        }
        Err(self.error(name.span, msg))
    }

    /// The error of a `TYPE` member of a shared record type that must refer to a record (spec "Where a shared
    /// record type may stand", scenario "A TYPE's member"): the member starts with a zero value.
    pub(super) fn ref_member_allowed(&mut self, at: Span, ty: Ty) -> R<()> {
        let Ty::Ref { id, nothing: false } = ty else {
            return Ok(());
        };
        let ty_name = self.prog.ref_type(id).name.clone();
        let msg = format!("a `TYPE`'s member starts as `NOTHING`: write `AS {ty_name} OR NOTHING`");
        Err(self.error(at, msg))
    }

    /// The error of a statement that starts with `REF` or `_REF` (`word`, in capitals) in a file where that word
    /// is none, and that calls no SUB of the name (spec `language/shared-records`, "The REF TYPE block", scenario
    /// "With the feature off"): it names the `$EXTENSIONS` line that turns the word on, or the word the file's
    /// spelling has.
    pub(super) fn ref_word_off(&mut self, t: Tok, word: &str) -> Failed {
        let shown = show_bytes(self.text(t.span));
        let msg = match self.file_extensions(t.span.file).spelling(Feature::RefTypes) {
            None => {
                let line = if word.starts_with('_') {
                    "$EXTENSIONS:_REFTYPES"
                } else {
                    "$EXTENSIONS:REFTYPES"
                };
                format!(
                    "`{shown}` is a language extension of QB64Rust, which this file does not turn on: add the line \
                     `{line}` before its first statement"
                )
            }
            Some(Spelling::Underscore) => format!(
                "`{shown}` is spelled `_REF` in this file, whose `$EXTENSIONS` line gives `REFTYPES` its underscore \
                 spelling"
            ),
            Some(Spelling::Plain) => format!(
                "`{shown}` is spelled `REF` in this file, whose `$EXTENSIONS` line gives `REFTYPES` its plain \
                 spelling"
            ),
        };
        self.error(t.span, msg)
    }
}

impl Checker<'_> {
    /// `NEW name(field = value, …)` (spec "Making a record with NEW", "A field that must refer to a record").
    pub(super) fn new_record(&mut self, n: ast::NewExpr, span: Span) -> R<Expr> {
        let t = self.need(n.type_name(), span)?;
        let word = self.word(t);
        let shown = show_bytes(self.text(t.span));
        let Some(&id) = self.refs_by_name.get(&word) else {
            let msg = if self.types_by_name.contains_key(&word) {
                format!("`{shown}` is a `TYPE`, which `DIM` makes: `NEW` makes a record of a `REF TYPE`")
            } else {
                format!("no shared record type (`REF TYPE`) is named `{shown}`")
            };
            return Err(self.error(t.span, msg));
        };
        self.stmt.names.push((SymbolKind::RefType(id), t.span));
        let ty_name = self.prog.ref_type(id).name.clone();
        let mut fields: Vec<(FieldId, Expr)> = Vec::new();
        for arg in n.args() {
            let name = self.need(arg.name(), arg.node().span())?;
            let written = show_bytes(self.text(name.span));
            let Some(i) = self.prog.ref_type(id).field(&written) else {
                return Err(self.error(name.span, format!("`{written}` is no field of `{ty_name}`")));
            };
            let field = FieldId(to_u32(i));
            if fields.iter().any(|(f, _)| *f == field) {
                return Err(self.error(name.span, format!("the field `{written}` is given twice")));
            }
            self.stmt.names.push((SymbolKind::Field(id, field), name.span));
            let node = self.need(arg.value(), arg.node().span())?;
            let ty = self.prog.ref_type(id).fields[i].ty;
            fields.push((field, self.item_value(node, ty, name.span)?));
        }
        let left_out: Vec<String> = (self.prog.ref_type(id).fields.iter().enumerate())
            .filter(|(i, f)| {
                matches!(f.ty, Ty::Ref { nothing: false, .. }) && !fields.iter().any(|(g, _)| g.0 as usize == *i)
            })
            .map(|(_, f)| format!("`{}`", f.name))
            .collect();
        if !left_out.is_empty() {
            let msg = format!(
                "a `{ty_name}` must have its {} from the start: give {} in `NEW {ty_name}(…)`",
                left_out.join(" and "),
                if left_out.len() == 1 { "it" } else { "them" }
            );
            return Err(self.error(span, msg));
        }
        let ty = Ty::Ref { id, nothing: false };
        Ok(Expr {
            span,
            ty,
            qb: ty,
            kind: ExprKind::New { id, fields },
        })
    }

    /// The field `name` (in capitals) of the record `record` refers to, read by the dotted name `shown` at `t`, the
    /// field's own name standing at `at`.
    pub(super) fn field_of(
        &mut self,
        record: &Expr,
        name: &str,
        (shown, t): (&str, Tok),
        at: Option<Span>,
    ) -> R<FieldId> {
        let Ty::Ref { id, .. } = record.ty else {
            unreachable!("a field of a value that is no reference");
        };
        self.ref_use_on(t.span, id)?;
        let ty = self.prog.ref_type(id);
        if let Some(i) = ty.field(name) {
            let field = FieldId(to_u32(i));
            if let Some(at) = at {
                self.stmt.names.push((SymbolKind::Field(id, field), at));
            }
            return Ok(field);
        }
        let msg = format!("`{name}` is no field of `{}` (`{shown}`)", ty.name);
        Err(self.error(t.span, msg))
    }

    /// What a reference is, for an error: "`c` refers to a `City`", "`NOTHING` refers to no record".
    pub(super) fn ref_shown(&self, e: &Expr) -> String {
        let shown = show_bytes(self.text(e.span));
        if let Ty::Ref { id, .. } = e.ty {
            format!("`{shown}` refers to {}", self.a_record(id))
        } else {
            format!("`{shown}` refers to no record")
        }
    }

    /// The error of a reference where a number or a string is taken.
    pub(super) fn ref_refused(&mut self, e: &Expr) -> Failed {
        let msg = format!("{}, which is no number and no string", self.ref_shown(e));
        let field = if let Ty::Ref { id, .. } = e.ty {
            self.prog.ref_type(id).fields.first().map(|f| f.name.clone())
        } else {
            None
        };
        let msg = match field {
            Some(field) => {
                let shown = show_bytes(self.text(e.span));
                format!("{msg}: name one of its fields, as in `{shown}.{field}`")
            }
            None => msg,
        };
        self.error(e.span, msg)
    }

    /// The value `e` where a reference of the type `want` is taken (spec "A reference that may be NOTHING",
    /// "Assignment shares the record"): one of the same shared record type, or `NOTHING` where `want` has it. A value
    /// that may be `NOTHING` where a record must be is an [`ExprKind::Record`], which a test has to allow (design
    /// D9).
    pub(super) fn ref_value(&mut self, e: Expr, want: Ty) -> R<Expr> {
        let Ty::Ref { id, nothing } = want else {
            unreachable!("a reference is wanted");
        };
        let name = self.prog.ref_type(id).name.clone();
        match e.ty {
            Ty::Nothing if nothing => Ok(Expr {
                ty: want,
                qb: want,
                ..e
            }),
            Ty::Nothing => {
                let msg = format!(
                    "`NOTHING` cannot stand here: a value of type `{name}` always refers to a record; only one of \
                     `{name} OR NOTHING` may be `NOTHING`"
                );
                Err(self.error(e.span, msg))
            }
            Ty::Ref {
                id: other,
                nothing: maybe,
            } if other == id => {
                if nothing || !maybe {
                    return Ok(e);
                }
                Ok(Expr {
                    span: e.span,
                    ty: want,
                    qb: want,
                    kind: ExprKind::Record(Box::new(e)),
                })
            }
            Ty::Ref { .. } => {
                let msg = format!("{}, where {} is expected", self.ref_shown(&e), self.a_record(id));
                Err(self.error(e.span, msg))
            }
            other @ (crate::numeric_types!()
            | Ty::Str
            | Ty::FixedStr(_)
            | Ty::User(_)
            | Ty::Enum(_)
            | crate::collection_types!()) => {
                let shown = show_bytes(self.text(e.span));
                let msg = match other {
                    Ty::User(_) | Ty::Enum(_) | crate::collection_types!() => {
                        format!("`{shown}` is {}", self.prog.a_type_name(other))
                    }
                    Ty::Str | Ty::FixedStr(_) => format!("`{shown}` is a string"),
                    crate::numeric_types!() | crate::ref_types!() => format!("`{shown}` is a number"),
                };
                let msg = format!("{msg}, where {} is expected", self.a_record(id));
                Err(self.error(e.span, msg))
            }
        }
    }

    /// "a `City`" or "an `Army`", of a shared record type.
    fn a_record(&self, id: RefId) -> String {
        self.prog.a_type_name(Ty::Ref { id, nothing: false })
    }

    /// `=` or `<>` of two values of which one at least is a reference or `NOTHING` (spec "Comparing references"):
    /// whether they refer to the same record. `op_at` is the operator.
    pub(super) fn ref_compare(&mut self, op: BinOp, (span, op_at): (Span, Span), lhs: Expr, rhs: Expr) -> R<Expr> {
        if !matches!(op, BinOp::Eq | BinOp::Ne) {
            let msg = "records have no order: `=` and `<>` ask whether two values refer to the same record";
            return Err(self.error(op_at, msg));
        }
        let typed = |e: Expr, id: RefId| {
            let ty = Ty::Ref { id, nothing: true };
            Expr { ty, qb: ty, ..e }
        };
        let (lhs, rhs) = match (lhs.ty, rhs.ty) {
            (Ty::Ref { id: a, .. }, Ty::Ref { id: b, .. }) if a == b => (lhs, rhs),
            (Ty::Ref { id, .. }, Ty::Nothing) => (lhs, typed(rhs, id)),
            (Ty::Nothing, Ty::Ref { id, .. }) => (typed(lhs, id), rhs),
            (Ty::Ref { id: a, .. }, Ty::Ref { id: b, .. }) => {
                let msg = format!(
                    "{} and {} are never the same record",
                    self.a_record(a),
                    self.a_record(b)
                );
                return Err(self.error(span, msg));
            }
            (Ty::Nothing, Ty::Nothing) => {
                let msg = "`NOTHING` is compared with a value that may refer to a record";
                return Err(self.error(span, msg));
            }
            (crate::ref_types!(), _) => {
                let msg = format!("{}, which only another reference can equal", self.ref_shown(&lhs));
                return Err(self.error(span, msg));
            }
            _ => {
                let msg = format!("{}, which only another reference can equal", self.ref_shown(&rhs));
                return Err(self.error(span, msg));
            }
        };
        Ok(Expr {
            span,
            ty: Ty::I32,
            qb: Ty::I32,
            kind: ExprKind::RefCompare {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            },
        })
    }

    /// The argument for a parameter of the shared record type `pty` with no `BYREF` mark (spec "Passing a shared
    /// record"). Where the procedure takes copies (`copies`: its file has `PARAMS` on), a copy of the reference.
    /// Else as any other argument: a variable, element, member, field or item of exactly the parameter's type is
    /// passed itself, and any other value, or one in parentheses, as a copy.
    pub(super) fn ref_arg(&mut self, node: ast::Expr, pty: Ty, copies: bool) -> R<Arg> {
        let made = to_u32(self.prog.vars.len());
        let e = self.expr_or_ref(node)?;
        let e = self.ref_value(e, pty)?;
        if !copies
            && !matches!(node, ast::Expr::Paren(_))
            && let ExprKind::Load(place) = &e.kind
            && self.prog.place_ty(place) == pty
        {
            let place = place.clone();
            return Ok(if place.has_item() {
                Arg::Item(place)
            } else {
                Arg::Ref(place)
            });
        }
        Ok(Arg::Temp(e, made))
    }
}
