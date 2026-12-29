//! `CONST` (design D6 of `m2-control-flow-slice`): the walk of the old compiler's evaluator over a value (the
//! arithmetic is [`crate::consteval`]), the scopes of constants, and their uses, which become literal nodes.
//!
//! Scopes, as measured (`verification\v17_e_*`): a constant is defined where its line stands, whatever control
//! flow surrounds it. A main-module constant is visible from its line on, in main and in the procedures defined
//! later; a name used as a variable before the line, anywhere, is "name already in use" at that use. A
//! procedure's constant is visible in that procedure from its line on, and may reuse the name of a main constant
//! or variable. A parameter with a main constant's name hides the constant.

use super::numbers::Mark;
use super::{Checker, R, decl};
use crate::consteval::{self, FloatTy, Problem, Value};
use crate::f80::Integral;
use crate::literal::{self, NumLit};
use crate::{BinOp, Const, ConstId, EnumId, Expr, ExprKind, Storage, SymbolKind, Ty, UnOp};
use qb64rust_base::{Span, show_bytes, to_u32};
use qb64rust_builtins::{find_any, find_function_form};
use qb64rust_syntax::SyntaxKind;
use qb64rust_syntax::ast;
use qb64rust_syntax::tree::Tok;

impl Checker<'_> {
    /// `CONST name = value, ...`. Defines no statement: uses of the constants become literals.
    pub(super) fn const_stmt(&mut self, stmt: ast::ConstStmt) -> R<()> {
        // A label before it on its line is no problem here (the old compiler fails, `DIVERGENCES-QB64PE.md` D-008).
        self.stmt.const_at = Some(self.main_offset(stmt.node().key()));
        self.stmt.consts_before = self.consts_before.get(&stmt.node().key()).copied();
        let in_colors = self.color_file == Some(stmt.node().span().file);
        let items: Vec<ast::ConstItem> = stmt.items().collect();
        for (i, &item) in items.iter().enumerate() {
            let name_tok = self.need(item.name(), item.node().span())?;
            let value_node = self.need(item.value(), item.node().span())?;
            if super::proc::fixed_name(&self.name_text(name_tok)).is_some() {
                // Measured: "Invalid constant type" (design D11 of `m4-memory-records`; `verification\v21_x55`,
                // `v56_x20`).
                return Err(self.error(name_tok.span, "a `CONST` name cannot have a `STRING * n` suffix"));
            }
            let (name, suffix) = self.split_name(name_tok)?;
            if let Err(failed) = self.const_item(item, name_tok, value_node, name.clone(), suffix, in_colors) {
                // This item and the ones after it, which the statement skips, are refused constants: their uses
                // give no error of their own.
                self.refuse_const(name);
                for later in &items[i + 1..] {
                    if let Some(t) = later.name()
                        && let Ok((n, _)) = self.split_name(t)
                    {
                        self.refuse_const(n);
                    }
                }
                return Err(failed);
            }
        }
        Ok(())
    }

    /// Notes `name` as a refused `CONST` in the scope a constant of the name would have.
    fn refuse_const(&mut self, name: String) {
        match self.cur {
            Some(_) => self.refused_local.insert(name),
            None => self.refused_main.insert(name),
        };
    }

    /// Whether `name` means a refused `CONST` here (an error or a "not supported yet" mark), as
    /// [`Self::visible_const`] would find it had it been taken: a use of it fails with no diagnostic, since the
    /// refusal already rejects the program.
    pub(super) fn refused_const(&self, name: &str) -> bool {
        if self.cur.is_some() {
            if self.refused_local.contains(name) {
                return true;
            }
            // A local variable of the name hides the main module's constant, but not one that only a use made:
            // that use would have read the constant, had it been taken.
            if self
                .local
                .vars
                .iter()
                .any(|((n, _), &v)| n == name && !self.prog.var(v).implicit)
            {
                return false;
            }
        }
        self.refused_main.contains(name)
    }

    /// One item of a `CONST` statement, `name = value`, whose name is `name` with `suffix`.
    fn const_item(
        &mut self,
        item: ast::ConstItem,
        name_tok: Tok,
        value_node: ast::Expr,
        name: String,
        suffix: Option<Ty>,
        in_colors: bool,
    ) -> R<()> {
        let mut declared = None;
        if let Some(a) = item.as_clause() {
            // `CONST n AS LONG = 3` where `DIMINIT` is on (Q20 of the specification): the type is read as a
            // suffix would be.
            if suffix.is_some() {
                let shown = show_bytes(&self.name_text(name_tok));
                let msg = format!("`{shown}` has a type suffix, so it takes no `AS`");
                return Err(self.error(a.node().span(), msg));
            }
            let ty = self.type_of(a)?;
            if let Ty::Enum(_) = ty {
                let msg = "a constant of an enum takes its type from the member: leave out `AS`";
                return Err(self.error(a.node().span(), msg));
            }
            if !(ty == Ty::Str || ty.is_numeric()) {
                let msg = "a `CONST` is a number or a `STRING`: declare it `AS LONG`, `AS DOUBLE`, `AS STRING` …";
                return Err(self.error(a.node().span(), msg));
            }
            declared = Some((ty, a.node().span()));
        }
        if self.procs_by_name.contains_key(&name) {
            return Err(self.in_use(name_tok));
        }
        if !matches!(suffix, None | Some(Ty::I32))
            && !name.starts_with('_')
            && (self.keyword_at(&name, name_tok.span) || find_any(name.as_bytes()).any(|b| b.musthave.is_none()))
        {
            // Unlike a variable's, a constant's name is looked up without its suffix: a keyword, or a built-in
            // without a required suffix, is taken whatever the suffix (`qb64pe.bas` 2651–2692; measured,
            // `verification\v52_x32`, `x67`, `x68`: `CONST key$`, `exp$`, `key!`).
            return Err(self.in_use(name_tok));
        }
        self.reserved(name_tok, &name, suffix)?;
        consteval::take_fallback();
        let (ty, value) = match self.enum_const(value_node, suffix.map(|_| name_tok))? {
            Some(_) if let Some((_, at)) = declared => {
                return Err(self.error(at, "a constant of an enum takes no `AS`: `CONST name = Hue.Red`"));
            }
            Some(member) => member,
            None if self.next_numbers(value_node.node().span()) => {
                let value = self.next_constant(value_node)?;
                let to = suffix.or(declared.map(|(ty, _)| ty));
                self.next_settle(value, to, name_tok.span)?
            }
            None => {
                let value = self.const_value(value_node)?;
                let value = self.problem(consteval::reread(value, true), value_node.node().span())?;
                if let Some((ty, _)) = declared
                    && ty.is_int()
                    && !matches!(value, Value::Str(_))
                    && !int_fits(ty, &value)
                {
                    // Unlike a suffix's, as a `STATIC` value (`static_value`).
                    let msg = format!("the value does not fit the `{}` constant", self.prog.type_name(ty));
                    return Err(self.error(value_node.node().span(), msg));
                }
                let as_suffix = suffix.or(declared.map(|(ty, _)| ty));
                self.problem(consteval::settle(value, as_suffix), name_tok.span)?
            }
        };
        let fell_back = consteval::take_fallback();
        if fell_back {
            // `DIVERGENCES-QB64PE.md` D-026: the old compiler's value depends on the CPU and the system's library.
            self.diags.warning(
                value_node.node().span(),
                "this `CONST` is computed with correctly rounded math functions; QB64pe's value depends on the \
                     CPU and the system's library and may differ",
            );
        }
        let existing = match self.cur {
            Some(_) => self.consts_local.get(&name),
            None => self.consts_main.get(&name),
        };
        if let Some(&id) = existing {
            // Measured: the same constant again is accepted, with another value "name already in use".
            let c = self.prog.constant(id);
            if c.ty != ty || c.value != value {
                return Err(self.in_use(name_tok));
            }
            // The old compiler's warning, with the name as written without its suffix and the value as it
            // shows it (`qb64pe.bas` 2662–2679; measured, `verification\v68_f1_const_same`).
            let text = self.name_text(name_tok);
            let written = show_bytes(&text[..decl::name_end(&text)]);
            let msg = format!(
                "Duplicate constant definition\n    {written} = {}",
                crate::lints::const_value_text(c.ty, &c.value)
            );
            let code = crate::lints::DUPLICATE_CONST;
            self.prog.qb64pe_warnings.push((name_tok.span, code, msg));
            self.stmt.names.push((SymbolKind::Const(id), name_tok.span));
            return Ok(());
        }
        self.before_const(name_tok, &name)?;
        let id = ConstId(to_u32(self.prog.consts.len()));
        self.prog.consts.push(Const {
            name: name.clone(),
            ty,
            value,
            proc: self.cur,
        });
        match self.cur {
            Some(_) => self.consts_local.insert(name, id),
            None => self.consts_main.insert(name, id),
        };
        if in_colors {
            self.color_consts.insert(id);
        }
        if suffix.is_none() && declared.is_none() {
            self.plain_consts.insert(id);
        }
        if fell_back {
            self.fell_back.insert(id);
        }
        self.stmt.names.push((SymbolKind::Const(id), name_tok.span));
        self.prog.symbols.mark_declared(SymbolKind::Const(id));
        Ok(())
    }

    /// The first value of a `STATIC` variable, `STATIC n AS LONG = 5` (Q16 of the specification; spec
    /// `language/arrays-and-types`, "A STATIC item with a value"): a constant expression, read as a `CONST`'s value
    /// is, of the variable's kind, stored when the program starts ([`crate::Program::start_values`]). A whole number
    /// that does not fit the variable's type is an error, as the edition `next` makes a written number that does not
    /// fit where it is stored.
    pub(super) fn static_value(&mut self, id: crate::VarId, name: Span, v: ast::DimValue) -> R<()> {
        let e = self.need(v.expr(), v.node().span())?;
        let span = e.node().span();
        let ty = self.prog.var(id).ty;
        if let Ty::Enum(want) = ty {
            // The IR holds an enum as a `LONG`.
            let Some((Ty::Enum(got), Value::Int(n))) = self.enum_const(e, None)? else {
                return Err(self.error(
                    span,
                    "the first value of a `STATIC` enum variable is one of its members",
                ));
            };
            if got != want {
                return Err(self.error(span, "the member is of another enum than the variable"));
            }
            let value = Expr {
                span,
                ty: Ty::I32,
                qb: Ty::I32,
                kind: ExprKind::Int(n),
            };
            self.prog.start_values.push((id, value));
            return Ok(());
        }
        let to = if let Ty::FixedStr(_) = ty { Ty::Str } else { ty };
        if !(to == Ty::Str || to.is_numeric()) || matches!(to, Ty::Bit { .. }) {
            let shown = self.prog.type_name(ty);
            let msg = format!("a `STATIC` variable of the type `{shown}` takes no value: assign it in the procedure");
            return Err(self.error(span, msg));
        }
        let mismatch = |c: &mut Self, string: bool| match (to == Ty::Str, string) {
            (false, true) => Err(c.error(span, "cannot store a string in a number variable")),
            (true, false) => Err(c.error(span, "cannot store a number in a string variable")),
            _ => Ok(()),
        };
        if self.next_numbers(span) {
            let value = self.next_constant(e)?;
            mismatch(self, matches!(value.value, super::constants_next::Known::Text(_)))?;
            let (held, value) = self.next_settle(value, Some(to), name)?;
            self.prog.start_values.push((id, literal_expr(span, held, value)));
            return Ok(());
        }
        consteval::take_fallback();
        let value = self.const_value(e)?;
        let value = self.problem(consteval::reread(value, true), span)?;
        consteval::take_fallback();
        mismatch(self, matches!(value, Value::Str(_)))?;
        if to.is_int() && !int_fits(to, &value) {
            let msg = format!("the value does not fit the `{}` variable", self.prog.type_name(ty));
            return Err(self.error(span, msg));
        }
        let (held, value) = self.problem(consteval::settle(value, Some(to)), span)?;
        self.prog.start_values.push((id, literal_expr(span, held, value)));
        Ok(())
    }

    /// Whether a `CONST` of this name stands above the one being checked, in any body ([`Checker::const_names`]);
    /// true where that is not known.
    fn const_above(&self, name: &str) -> bool {
        self.stmt
            .consts_before
            .is_none_or(|n| self.const_names[..n].iter().any(|(c, _)| c == name))
    }

    /// The checks of a new constant's name against what came before it.
    fn before_const(&mut self, name_tok: Tok, name: &str) -> R<()> {
        if self.cur.is_none() {
            // Measured: the error is reported at the earlier use, in main or in a procedure.
            if let Some(&used) = self.used_names.get(name) {
                let shown = show_bytes(self.text(used));
                let line = self.line(name_tok.span);
                let msg = format!("name already in use: `{shown}` (a `CONST` of this name follows on line {line})");
                return Err(self.error(used, msg));
            }
            return Ok(());
        }
        let local_var = self.local.vars.keys().any(|(n, _)| n == name);
        let shared = self.dim_shared_plain.contains_key(name)
            || self
                .main
                .vars
                .iter()
                .any(|((n, _), v)| n == name && self.dim_shared.contains(v));
        if local_var || shared || self.used_local.contains_key(name) {
            let shown = show_bytes(self.text(name_tok.span));
            let msg = format!("a `CONST` `{shown}` beside a variable of that name in a SUB or FUNCTION");
            return Err(self.unsupported(name_tok.span, msg));
        }
        Ok(())
    }

    /// The constant a name means here, if any: in a procedure its own constants, then (unless a variable of the
    /// procedure has the name, such as a parameter) the main module's.
    pub(super) fn visible_const(&self, name: &str) -> Option<ConstId> {
        if self.cur.is_some() {
            if let Some(&id) = self.consts_local.get(name) {
                return Some(id);
            }
            if self.local.vars.keys().any(|(n, _)| n == name) {
                return None;
            }
        }
        self.consts_main.get(name).copied()
    }

    /// Whether a variable of this name (any type) that a declaration made, not a use, is visible here.
    fn is_declared_variable(&self, name: &str) -> bool {
        let declared = |vars: &std::collections::HashMap<(String, Ty), crate::VarId>| {
            vars.iter().any(|((n, _), &v)| n == name && !self.prog.var(v).implicit)
        };
        match self.cur {
            Some(_) => declared(&self.local.vars) || self.dim_shared_plain.contains_key(name),
            None => declared(&self.main.vars),
        }
    }

    /// Whether a variable of this name (any type) is visible here.
    fn is_variable_name(&self, name: &str) -> bool {
        let in_scope =
            |vars: &std::collections::HashMap<(String, Ty), crate::VarId>| vars.keys().any(|(n, _)| n == name);
        match self.cur {
            Some(_) => in_scope(&self.local.vars) || self.dim_shared_plain.contains_key(name),
            None => in_scope(&self.main.vars),
        }
    }

    /// Notes a variable name used or declared at `t`, for the check of a later `CONST` of the name. Parameters and
    /// FUNCTION results are not noted (not measured).
    pub(super) fn note_var_name(&mut self, name: &str, storage: Storage, t: Tok) {
        if matches!(storage, Storage::Param(_) | Storage::Result(_)) {
            return;
        }
        self.used_names.entry(name.to_string()).or_insert(t.span);
        if self.cur.is_some() {
            self.used_local.entry(name.to_string()).or_insert(t.span);
        }
    }

    /// A use of constant `id` as `name<suffix>` in an expression: a literal of its type, or of the suffix's type
    /// (measured: `c%`, `c&`, `c!`, `c#` of a plain constant are the constant; `c$` of a numeric one is an error).
    ///
    /// A constant with an integer suffix other than `&&` is a literal with that suffix and its value's digits,
    /// believed the suffix's type and held as C++ types the digits (design D7 of `m2-numeric-types`): `CONST c% =
    /// 40000` prints -25536, `c% + 0` is 40000.
    pub(super) fn const_use(&mut self, id: ConstId, t: Tok, suffix: Option<Ty>, span: Span) -> R<Expr> {
        let c = self.prog.constant(id).clone();
        if let (Ty::Enum(e), Value::Int(v)) = (c.ty, &c.value) {
            // A constant of an enum is a value of it (spec `language/enums`, "A constant").
            if suffix.is_some() {
                let shown = show_bytes(self.text(t.span));
                return Err(self.error(t.span, format!("a constant of an enum has no type suffix: `{shown}`")));
            }
            self.stmt.names.push((SymbolKind::Const(id), t.span));
            return Ok(Expr {
                span,
                ty: Ty::I32,
                qb: Ty::Enum(e),
                kind: ExprKind::Int(*v),
            });
        }
        if c.ty == Ty::Str && suffix.is_some_and(|s| s != Ty::Str) {
            let shown = show_bytes(self.text(t.span));
            return Err(self.unsupported(t.span, format!("a string constant with a number suffix: `{shown}`")));
        }
        if self.next_numbers(span) {
            if let Some(to) = suffix.filter(|&s| s.is_int() && s != c.ty) {
                self.constant_as(&c, to, span)?;
            }
            if suffix.is_none() && self.plain_consts.contains(&id) {
                self.marks.insert(span, Mark::Written);
            } else if c.ty == Ty::U32 && self.color_consts.contains(&id) {
                self.marks.insert(span, Mark::Color);
            }
        }
        let to = suffix.unwrap_or(c.ty);
        let bit = |t: Ty| matches!(t, Ty::Bit { .. });
        if to != c.ty && (bit(to) || bit(c.ty)) {
            let shown = show_bytes(self.text(t.span));
            let msg = format!("a constant used with another suffix, one of them `_BIT`: `{shown}`");
            return Err(self.unsupported(t.span, msg));
        }
        // With an integer suffix, its own or another, the constant is a literal of that suffix with its value's digits,
        // rounded half to even if a float, in range of the suffix's type or not (measured, `verification\v21_d_const`,
        // `v21_g_const_suffix`: `CONST u~& = 4294967295` used as `u%` prints -1, `u% + 0` is 4294967295). A plain
        // constant used plainly or as `&&` is an `_INTEGER64` as it is.
        if to.is_int() && !(to == Ty::I64 && c.ty == Ty::I64) && c.ty != Ty::Str {
            let (_, value) = self.problem(consteval::settle(c.value, Some(to)), t.span)?;
            let Value::Int(v) = value else {
                unreachable!("an integer suffix settles to an integer");
            };
            let NumLit::Int { value, ty, qb } = literal::constant_literal(v, to) else {
                unreachable!("an integer constant is an integer literal");
            };
            self.stmt.names.push((SymbolKind::Const(id), t.span));
            return Ok(Expr {
                span,
                ty,
                qb,
                kind: ExprKind::Int(value),
            });
        }
        let (ty, value) = self.problem(consteval::convert(c.ty, c.value, to), t.span)?;
        self.stmt.names.push((SymbolKind::Const(id), t.span));
        Ok(literal_expr(span, ty, value))
    }

    /// The type and value of a `CONST` whose value is an enum's member, `CONST Default = Hue.Green` (spec
    /// `language/enums`, "What may be done with an enum value"); `None` for any other value. `suffixed` is the
    /// `CONST`'s name when it has a type suffix: the error goes on the name that has the suffix, as in a statement.
    fn enum_const(&mut self, node: ast::Expr, suffixed: Option<Tok>) -> R<Option<(Ty, Value)>> {
        let no_suffix = |c: &mut Self, t: Tok| {
            let shown = show_bytes(c.text(t.span));
            c.error(t.span, format!("a constant of an enum has no type suffix: `{shown}`"))
        };
        let mut inner = node;
        while let ast::Expr::Paren(p) = inner {
            inner = self.need(p.inner(), node.node().span())?;
        }
        let ast::Expr::NameRef(n) = inner else {
            return Ok(None);
        };
        let t = self.need(n.name(), inner.node().span())?;
        let Some(member) = self.enum_member_use(t) else {
            // A constant of an enum, `CONST Other = Default`, is a value of its enum too.
            let (name, own_suffix) = self.split_name(t)?;
            let Some(id) = self.visible_const(&name) else {
                return Ok(None);
            };
            let c = self.prog.constant(id);
            let (ty, value) = (c.ty, c.value.clone());
            if !matches!(ty, Ty::Enum(_)) {
                return Ok(None);
            }
            if own_suffix.is_some() {
                return Err(no_suffix(self, t));
            }
            if let Some(name) = suffixed {
                return Err(no_suffix(self, name));
            }
            self.stmt.names.push((SymbolKind::Const(id), t.span));
            return Ok(Some((ty, value)));
        };
        let e = member?;
        if let Some(name) = suffixed {
            return Err(no_suffix(self, name));
        }
        let ExprKind::Int(v) = e.kind else {
            unreachable!("a member is an integer literal");
        };
        Ok(Some((e.qb, Value::Int(v))))
    }

    /// The error of an enum's value, `shown`, in a constant expression: a `CONST`'s arithmetic, an array bound,
    /// `STRING * n`. It names no `CLNG`, which a constant expression cannot use.
    pub(super) fn enum_in_constant(&mut self, id: EnumId, shown: &str, span: Span) -> super::Failed {
        let enum_name = self.prog.enum_of(id).name.clone();
        let msg =
            format!("`{shown}` is a value of the enum `{enum_name}`, which is no number in a constant expression");
        self.error(span, msg)
    }

    pub(super) fn problem<T>(&mut self, r: Result<T, Problem>, span: Span) -> R<T> {
        r.map_err(|p| match p {
            Problem::Error(msg) | Problem::OldRunTime(msg) => self.error(span, msg),
            Problem::Unsupported(what) => self.unsupported(span, what),
        })
    }

    /// A constant expression where the old compiler reads a whole number with its constant evaluator, rounded as
    /// `qbr` rounds (half to even): a member array's bound that names a constant (design D7 of
    /// `m4-memory-records`; measured, `verification\v51_x10`, `x11`, `x14`) and the length of `STRING * n` (D11,
    /// `v56_x14`, `x29`). A string is an error.
    pub(super) fn const_integer(&mut self, node: ast::Expr) -> R<i64> {
        let span = node.node().span();
        if self.next_numbers(span) {
            return self.next_const_integer(node);
        }
        consteval::take_fallback();
        let value = self.const_value(node)?;
        let value = self.problem(consteval::reread(value, true), span)?;
        let (_, value) = self.problem(consteval::settle(value, None), span)?;
        if let Value::Str(_) = value {
            return Err(self.error(span, "a whole number is needed here, not a string"));
        }
        self.problem(consteval::as_i64(&value), span)
    }

    /// The value of a `CONST` expression, as the old evaluator computes it. Operands are literals and constants
    /// already defined.
    fn const_value(&mut self, node: ast::Expr) -> R<Value> {
        let span = node.node().span();
        match node {
            ast::Expr::Literal(lit) => {
                let t = self.need(lit.token(), span)?;
                if t.kind == SyntaxKind::StringLit {
                    let inside = super::string_inside(self.text(t.span), t.span);
                    return Ok(Value::Str(self.literal_text(inside)?));
                }
                let text = self.text(t.span).to_vec();
                self.problem(consteval::literal(&text), t.span)
            }
            ast::Expr::NameRef(n) => {
                let t = self.need(n.name(), span)?;
                let Some(id) = self.const_name(t)? else {
                    return Ok(Value::float(consteval::pi(), FloatTy::Float));
                };
                let c = self.prog.constant(id);
                let v = consteval::lookup(c.ty, &c.value);
                // A constant that took the correctly rounded value passes it on (D-026).
                if self.fell_back.contains(&id) {
                    consteval::fell_back();
                }
                self.stmt.names.push((SymbolKind::Const(id), t.span));
                Ok(v)
            }
            ast::Expr::Call(call) => {
                let (word, args) = self.const_call(call, span)?;
                let mut values = Vec::new();
                for arg in args {
                    // Each argument is computed and read back as a parenthesised group is.
                    let v = self.const_value(arg)?;
                    values.push(self.problem(consteval::reread(v, false), arg.node().span())?);
                }
                let v = self.problem(consteval::function(&word, &values), span)?;
                // The result is printed and read back into the expression (`EvaluateFunction$`).
                self.problem(consteval::reread(v, false), span)
            }
            ast::Expr::Paren(p) => {
                let inner = self.need(p.inner(), span)?;
                let v = self.const_value(inner)?;
                // The old evaluator computes each parenthesised group and reads its printed result back.
                self.problem(consteval::reread(v, false), span)
            }
            ast::Expr::Prefix(prefix) => {
                let op_tok = self.need(prefix.op(), span)?;
                let operand = self.need(prefix.operand(), span)?;
                let op = match ast::signs_negative(prefix.node()) {
                    Some(true) => UnOp::Neg,
                    // Measured: `+5`, `--5` and `2 * - -3` are errors of the old compiler ("Unexpected element
                    // '+'"), `- - -3`, `-+5` and `+-3` are -3, -5 and -3 (`verification\v25_signs_const`,
                    // `v25_x*`).
                    Some(false) => {
                        let msg = "the signs before a value in a `CONST` amount to `+`, which cannot start a value";
                        return Err(self.error(span, msg));
                    }
                    None => self.const_unary_op(op_tok)?,
                };
                if prefix_op(self, operand) == Some(UnOp::Not) {
                    return Err(self.unsupported(span, "`NOT` as an operand in a `CONST`"));
                }
                let v = self.const_value(operand)?;
                self.problem(consteval::unary(op, &v), span)
            }
            ast::Expr::Bin(bin) => self.const_binary(bin),
            ast::Expr::Field(_)
            | ast::Expr::Item(_)
            | ast::Expr::List(_)
            | ast::Expr::Interp(_)
            | ast::Expr::New(_)
            | ast::Expr::Nothing(_) => Err(self.not_constant(node)),
        }
    }

    /// The constant that the name `t` means in a constant expression, or `None` for `_PI` alone.
    pub(super) fn const_name(&mut self, t: Tok) -> R<Option<ConstId>> {
        let (name, suffix) = self.split_name(t)?;
        let shown = show_bytes(self.text(t.span));
        if self.is_gl_constant(&name) {
            let msg = format!("`{shown}` is an OpenGL constant, which a `CONST` cannot name");
            return Err(self.error(t.span, msg));
        }
        // An enum's member, `Hue.Red`, is no number here (spec `language/enums`, "A value of another type
        // is refused"); alone it is the value of a `CONST`, which `enum_const` takes.
        if let Some(member) = self.enum_member_use(t)
            && let Ty::Enum(id) = member?.qb
        {
            return Err(self.enum_in_constant(id, &shown, t.span));
        }
        self.auto_const(&name, t.span)?;
        match (self.visible_const(&name), suffix) {
            // With a suffix or without, the constant itself, with its own value and type (the old
            // evaluator drops the suffix, design D6; measured, `verification\v45_b_asc_suffix`), but a
            // string suffix on a number or a number suffix on a string is an error (`v45_x21`–`x23`).
            (Some(id), suffix) => {
                let c = self.prog.constant(id);
                // A constant of an enum, as a member above.
                if let Ty::Enum(e) = c.ty {
                    return Err(self.enum_in_constant(e, &shown, t.span));
                }
                let string = c.ty == Ty::Str;
                if suffix.is_some_and(|s| (s == Ty::Str) != string) {
                    return Err(self.error(t.span, format!("type mismatch: `{shown}`")));
                }
                // The old compiler's first pass includes the colour file at the `$COLOR` line, so a `CONST`
                // above it does not know the colours (measured, `verification\v45_x59`).
                if self.color_consts.contains(&id)
                    && self
                        .first_color
                        .zip(self.stmt.const_at)
                        .is_some_and(|(color, at)| at < color)
                {
                    let msg = format!(
                        "`{shown}` is a `$COLOR` constant, which a `CONST` above the `$COLOR` line cannot name"
                    );
                    return Err(self.error(t.span, msg));
                }
                Ok(Some(id))
            }
            // Measured, `verification\v43_x06`: `CHR$ 65` is an error.
            (None, _) if self.word(t) == "CHR$" => {
                Err(self.error(t.span, format!("`{shown}` needs its code in parentheses")))
            }
            // `_PI` alone is pi (`const_eval.bas` `Numeric&`); another function's name alone is an error.
            (None, None) if self.word(t) == "_PI" => Ok(None),
            (None, _) if consteval::function_arity(&self.word(t)).is_some() => {
                Err(self.error(t.span, format!("`{shown}` needs its arguments in parentheses")))
            }
            // A `CONST` of this name above was refused, which explains this use, also where a use of the
            // name since made it an implicit variable. A variable declared since keeps its error below.
            (None, _) if self.refused_const(&name) && !self.is_declared_variable(&name) => Err(self.quiet_failure()),
            // Measured: a variable is an error (`v17_e_err_const_var`). Another name may be a constant
            // of an auto-included file (`$COLOR`), or one whose `CONST` was not supported.
            (None, _) if self.is_variable_name(&name) => {
                // Spec `language/collections`, "What a list or a map is refused for": the error names the type.
                let ty = self.lookup_var(name.clone(), None).map(|v| self.prog.var(v).ty);
                if let Some(ty @ (Ty::List(_) | Ty::Map(_))) = ty {
                    let ty_name = self.prog.type_name(ty);
                    let msg = format!("`{shown}` is a `{ty_name}` variable, and a `CONST` takes no variable");
                    return Err(self.error(t.span, msg));
                }
                Err(self.error(t.span, format!("`{shown}` is a variable, not a constant")))
            }
            // A built-in function's name is no constant's (measured, `verification\v43_x40`: `CONST c =
            // _ERRORLINE` is an error).
            (None, suffix) if find_function_form(name.as_bytes(), suffix == Some(Ty::Str)).is_some() => {
                Err(self.error(t.span, format!("`{shown}` cannot be used in a `CONST`")))
            }
            // A `CONST` of this name above may be one this compiler did not take (an error, a mark, a body
            // not reached); any other name is an error (measured: "Unexpected element 'B'" for an
            // undefined name, a constant defined below, a SUB's, a label's, a FUNCTION's or an array's name,
            // upstream `const/undefined_argument*`, `verification` `v51_x44`-`x49`, `x52`, `x53`).
            (None, _) if self.const_above(&name) => {
                Err(self.unsupported(t.span, format!("`{shown}`, not a constant defined so far")))
            }
            (None, _) => Err(self.error(t.span, format!("`{shown}` is no constant defined above"))),
        }
    }

    /// The function that `call` names in a constant expression, in capitals, and its arguments.
    pub(super) fn const_call<'t>(&mut self, call: ast::CallExpr<'t>, span: Span) -> R<(String, Vec<ast::Expr<'t>>)> {
        let t = self.need(call.name(), span)?;
        let shown = show_bytes(self.text(t.span));
        let word = self.word(t);
        if consteval::function_arity(&word).is_none() {
            return Err(self.error(t.span, format!("`{shown}` cannot be used in a `CONST`")));
        }
        let args = call.arg_list().map(ast::ArgList::args).unwrap_or_default();
        if word == "CHR$" && !matches!(args[..], [Some(_)]) {
            // Measured: `CHR$()` and `CHR$(1, 2)` are errors (`verification\v43_x04`, `x05`).
            return Err(self.error(t.span, format!("`{shown}` in a `CONST` takes one code")));
        }
        let mut given = Vec::with_capacity(args.len());
        for arg in args {
            // Measured, `verification\v45_x11`, `x14`: `SIN()` is an error.
            let Some(arg) = arg else {
                return Err(self.error(
                    t.span,
                    format!("`{shown}` in a `CONST` needs a value for each argument"),
                ));
            };
            given.push(arg);
        }
        Ok((word, given))
    }

    /// The error of an expression that no `CONST` takes.
    pub(super) fn not_constant(&mut self, node: ast::Expr) -> super::Failed {
        let span = node.node().span();
        match node {
            ast::Expr::Field(f) => self.field(f),
            ast::Expr::Item(_) => self.error(span, "a `CONST`'s value is known when compiling: no list's item"),
            ast::Expr::List(_) => self.error(span, "a `CONST` cannot be a list"),
            // Spec `language/string-interpolation`; design 8 of `string-interpolation`.
            ast::Expr::Interp(_) => self.error(
                span,
                "a `CONST` cannot be an interpolated string: join plain strings with `+`, or use a variable",
            ),
            // Spec `language/shared-records`.
            ast::Expr::New(_) | ast::Expr::Nothing(_) => {
                self.error(span, "a `CONST` cannot be a shared record: use a variable")
            }
            ast::Expr::Literal(_)
            | ast::Expr::NameRef(_)
            | ast::Expr::Call(_)
            | ast::Expr::Paren(_)
            | ast::Expr::Prefix(_)
            | ast::Expr::Bin(_) => unreachable!("a `CONST` takes it"),
        }
    }

    /// A prefix operator that is no sign.
    pub(super) fn const_unary_op(&mut self, t: Tok) -> R<UnOp> {
        match self.word(t).as_str() {
            "NOT" => Ok(UnOp::Not),
            other => Err(self.unsupported(t.span, format!("operator `{other}` in a `CONST`"))),
        }
    }

    fn const_binary(&mut self, bin: ast::BinExpr) -> R<Value> {
        let span = bin.node().span();
        let op_tok = self.need(bin.op(), span)?;
        // A run of signs between the operands is one sign: `2 - -3` is `2 + 3`, `2 + -3` is `2 - 3`.
        let op = match ast::signs_negative(bin.node()) {
            Some(true) => Some(BinOp::Sub),
            Some(false) => Some(BinOp::Add),
            None => self.bin_op(op_tok),
        };
        let Some(op) = op.or_else(|| (self.word(op_tok) == "ROOT").then_some(BinOp::Pow)) else {
            let shown = self.word(op_tok);
            return Err(self.unsupported(op_tok.span, format!("operator `{shown}`")));
        };
        let short = matches!(op, BinOp::AndAlso | BinOp::OrElse);
        if short {
            // Measured: "Unexpected element '_ANDALSO'". Only the edition `next` allows them (Q20), which does not
            // come here (`constants_next.rs`).
            return Err(self.unsupported(op_tok.span, "`_ANDALSO` and `_ORELSE` in a `CONST`"));
        }
        let (l, r) = (self.need(bin.lhs(), span)?, self.need(bin.rhs(), span)?);
        let logical = matches!(op, BinOp::And | BinOp::Or | BinOp::Xor | BinOp::Eqv | BinOp::Imp);
        if !logical && (prefix_op(self, l) == Some(UnOp::Not) || prefix_op(self, r) == Some(UnOp::Not)) {
            return Err(self.unsupported(span, "`NOT` as an operand in a `CONST`"));
        }
        if let Some(first_root) = self.exponent_op(op_tok) {
            // `^` and `ROOT` are right-associative in the old evaluator: `a ^ b ^ c` (parsed `(a ^ b) ^ c`) is
            // `a ^ (b ^ c)`.
            let mut operands = vec![(first_root, r)];
            let mut left = l;
            while let ast::Expr::Bin(b) = left
                && let Some(root) = b.op().and_then(|t| self.exponent_op(t))
            {
                operands.push((root, self.need(b.rhs(), span)?));
                left = self.need(b.lhs(), span)?;
            }
            if operands.len() > 1 {
                // The spec's warning (`language/constants`): the same text in a statement means another value.
                self.diags.warning(
                    span,
                    "a chain of `^` in a `CONST` is computed right to left (`2 ^ 3 ^ 2` is 512), in a statement left \
                     to right (64); add parentheses to say which",
                );
            }
            // `operands` runs from the rightmost operand to the leftmost, each with the operator on its left.
            let mut v = self.const_value(operands[0].1)?;
            let mut root = operands[0].0;
            for &(next_root, o) in &operands[1..] {
                let base = self.const_value(o)?;
                v = self.exponent(root, &base, &v, span)?;
                root = next_root;
            }
            let base = self.const_value(left)?;
            return self.exponent(root, &base, &v, span);
        }
        let a = self.const_value(l)?;
        let b = self.const_value(r)?;
        self.problem(consteval::binary(op, &a, &b), op_tok.span)
    }

    /// Whether `t` is `^` (`Some(false)`) or `ROOT` (`Some(true)`).
    fn exponent_op(&self, t: Tok) -> Option<bool> {
        if t.kind == SyntaxKind::Caret {
            Some(false)
        } else {
            (self.word(t) == "ROOT").then_some(true)
        }
    }

    /// `base ^ v` or `base ROOT v`.
    fn exponent(&mut self, root: bool, base: &Value, v: &Value, span: Span) -> R<Value> {
        let r = if root {
            consteval::root(base, v)
        } else {
            consteval::binary(BinOp::Pow, base, v)
        };
        self.problem(r, span)
    }
}

/// The prefix operator of `e` (`-` or `NOT`), if it is a prefix expression.
fn prefix_op(c: &Checker, e: ast::Expr) -> Option<UnOp> {
    let ast::Expr::Prefix(p) = e else {
        return None;
    };
    let t = p.op()?;
    if t.kind == SyntaxKind::Minus {
        Some(UnOp::Neg)
    } else if c.word(t) == "NOT" {
        Some(UnOp::Not)
    } else {
        None
    }
}

/// Whether the number `v` fits the integer type `ty` once a fraction is rounded half to even. A float is rounded
/// exactly, not through an `i64`, so `1E19` fits an `_UNSIGNED _INTEGER64`. A `_BIT * n` holds `n` bits.
fn int_fits(ty: Ty, v: &Value) -> bool {
    let n: i128 = match v {
        Value::Int(i) => (*i).into(),
        Value::UInt(u) => (*u).into(),
        // Beyond `i128` (or infinite) fits no type.
        Value::Float(r, _) => match r.mid.round_integral(Integral::NearestEven).to_i128() {
            Some(n) => n,
            None => return false,
        },
        Value::Str(_) => return false,
    };
    let (bits, unsigned) = if let Ty::Bit { width, signed } = ty {
        (u32::from(width), !signed)
    } else {
        (
            ty.int_bits().unwrap_or(64),
            matches!(ty, Ty::U8 | Ty::U16 | Ty::U32 | Ty::U64 | Ty::UOff),
        )
    };
    let (lo, hi) = if unsigned {
        (0, (1i128 << bits) - 1)
    } else {
        (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1)
    };
    lo <= n && n <= hi
}

/// A constant's value as a literal node of type `ty`, as the old compiler substitutes it: an integer typed `ty`,
/// a float as the text the old compiler writes (its 19 digits, design D2; C++ reads it as a `long double` for a
/// `_FLOAT`, else as a `double`, a SINGLE one held as a DOUBLE), a string.
fn literal_expr(span: Span, ty: Ty, value: Value) -> Expr {
    let (held, kind) = match value {
        Value::Int(i) => (ty, ExprKind::Int(i)),
        Value::UInt(u) => (ty, ExprKind::Int(u.cast_signed())),
        Value::Float(r, _) => {
            let v = r.one().expect("a constant's value is one value (`consteval::settle`)");
            (
                if ty == Ty::F32 { Ty::F64 } else { ty },
                ExprKind::Float(consteval::c_text(v)),
            )
        }
        Value::Str(s) => (Ty::Str, ExprKind::Str(s)),
    };
    Expr {
        span,
        ty: held,
        qb: ty,
        kind,
    }
}

#[cfg(test)]
mod tests {
    //! The fit of a `STATIC` first value and of `CONST name AS type` (Q16 and Q20 of the specification).

    use super::int_fits;
    use crate::Ty;
    use crate::consteval::{Value, literal};

    /// A number as the evaluator reads it from its text.
    fn num(text: &str) -> Value {
        literal(text.as_bytes()).unwrap()
    }

    /// Each kind of integer type at its edges, a fraction rounded half to even, and floats beyond `i64`.
    #[test]
    fn values_fit_their_types() {
        assert!(int_fits(Ty::I16, &num("32767")));
        assert!(!int_fits(Ty::I16, &num("32768")));
        assert!(!int_fits(Ty::I8, &num("127.5")));
        assert!(int_fits(Ty::I8, &num("126.5")));
        assert!(int_fits(Ty::U8, &num("255")));
        assert!(!int_fits(Ty::U8, &Value::Int(-1)));
        assert!(int_fits(Ty::U64, &num("18446744073709551615")));
        assert!(int_fits(Ty::U64, &num("1E19")));
        assert!(int_fits(Ty::UOff, &num("1E19")));
        assert!(!int_fits(Ty::U64, &num("2E19")));
        assert!(!int_fits(Ty::I64, &num("1E19")));
        assert!(!int_fits(Ty::I32, &num("1E30")));
        assert!(!int_fits(Ty::I64, &num("1E300")));
        assert!(!int_fits(Ty::I32, &Value::Str(b"1".to_vec())));
    }

    /// A `_BIT * n` holds `n` bits, signed or not.
    #[test]
    fn a_bit_type_holds_its_width() {
        let unsigned3 = Ty::Bit {
            width: 3,
            signed: false,
        };
        let signed3 = Ty::Bit { width: 3, signed: true };
        assert!(int_fits(unsigned3, &num("7")));
        assert!(!int_fits(unsigned3, &num("8")));
        assert!(!int_fits(unsigned3, &Value::Int(-1)));
        assert!(int_fits(signed3, &Value::Int(-4)));
        assert!(int_fits(signed3, &num("3")));
        assert!(!int_fits(signed3, &num("4")));
        assert!(int_fits(
            Ty::Bit {
                width: 64,
                signed: false
            },
            &num("18446744073709551615")
        ));
    }
}
