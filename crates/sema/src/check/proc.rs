//! Procedures: headers and parameters (pass 1), calls and their arguments, `EXIT SUB`/`FUNCTION`.

use super::decl::{AsPlace, name_end};
use super::{CallArg, Checker, DimFact, Failed, R, Scope};
use crate::builtins::{StmtRule, stmt_lookup};
use crate::literal;
use crate::{
    AbsArg, AddressWord, Arg, ArrayRef, Expr, ExprKind, Place, Proc, ProcId, ProcKind, Shape, Sizing, StmtKind,
};
use crate::{Stmt, Var, VarId};
use crate::{Storage, SymbolKind, Ty};
use qb64rust_base::{FileId, Span, show_bytes, to_u32};
use qb64rust_builtins::template::Item;
use qb64rust_builtins::{Kind, find_any};
use qb64rust_syntax::SyntaxKind;
use qb64rust_syntax::ast;
use qb64rust_syntax::is_keyword;
use qb64rust_syntax::tree::{Node, Tok};

impl Checker<'_> {
    // ---- procedures: pass 1 ----

    /// Enters a procedure's name and kind into the table.
    pub(super) fn declare_proc(&mut self, header: ast::ProcHeader) -> R<ProcId> {
        let span = header.node().span();
        let keyword = self.need(header.keyword(), span)?;
        let name_tok = self.need(header.name(), span)?;
        let function = self.word(keyword) == "FUNCTION";
        // `FUNCTION f$n`: a `STRING * n` result, returned as its n bytes (design D6; measured,
        // `verification\v21_c_fixed_args`).
        let fixed = if function { self.fixed_suffix(name_tok)? } else { None };
        let (name, suffix) = match fixed {
            Some((name, n)) => (name, Some(Ty::FixedStr(n))),
            // `SUB f$n`: a suffix, the old compiler's error below (design D11 of `m4-memory-records`; measured,
            // `verification\v21_x54`, `v56_x19`).
            None if !function && fixed_name(&self.name_text(name_tok)).is_some() => {
                return Err(self.error(name_tok.span, "a SUB's name has no type suffix"));
            }
            None => self.split_name(name_tok)?,
        };
        let results: Vec<ast::Param> = header.result_list().map(|l| l.results().collect()).unwrap_or_default();
        let mut multi = None;
        let kind = if let Some(list) = header.result_list().filter(|_| !results.is_empty()) {
            // `RETURNS (q AS LONG, r AS LONG)` (OpenSpec change `return-value`, design 7): the first result is the
            // FUNCTION's own, the others hidden parameters ([`Self::declare_params`]).
            if !function {
                return Err(self.error(list.node().span(), "a SUB returns no value"));
            }
            if suffix.is_some() {
                let msg = "a FUNCTION's type is given by a suffix on its name or by `RETURNS`, not both";
                return Err(self.error(list.node().span(), msg));
            }
            let mut tys = Vec::with_capacity(results.len());
            for r in &results {
                let a = self.need(r.as_clause(), r.node().span())?;
                let t = self.type_of(a)?;
                if let Ty::FixedStr(_) = t {
                    let msg = "a `STRING * n` result of a FUNCTION with several results";
                    return Err(self.unsupported(a.node().span(), msg));
                }
                tys.push(t);
            }
            let first = tys[0];
            multi = Some(tys);
            ProcKind::Function(first)
        } else if let Some(a) = header.result_type() {
            // `FUNCTION Mix (a AS Hue) RETURNS Hue` (spec `language/enums`, "The enum is a type"), and
            // `FUNCTION Twice (n AS LONG) RETURNS LONG` where `COLLECTIONS` or `RETURNVALUE` is on (design 4 of
            // `return-value`). The parser takes the clause only with one of the three on, and the `AS` form is
            // refused there.
            let returns = a.node().first_token().is_some_and(|t| self.word(t) == "RETURNS");
            let word = if returns { "RETURNS" } else { "AS" };
            if !function {
                return Err(self.error(a.node().span(), "a SUB has no type"));
            }
            if suffix.is_some() {
                // Spec `language/collections`, "A suffix and RETURNS". QB64pe rejects the clause itself ("Expected
                // )", `verification\v85_a6`), so `DIM`'s wording of [`Self::suffix_and_as`] would be a wrong note.
                let msg = format!("a FUNCTION's type is given by a suffix on its name or by `{word}`, not both");
                return Err(self.error(a.node().span(), msg));
            }
            let on = self.file_extensions(a.node().span().file);
            let collections = on.is_on(qb64rust_base::extensions::Feature::Collections);
            let return_value = on.is_on(qb64rust_base::extensions::Feature::ReturnValue);
            let enums = on.is_on(qb64rust_base::extensions::Feature::Enum);
            if !returns && (collections || return_value || enums) {
                // Spec `language/collections`, "The old form"; spec `language/enums`, "The enum is a type".
                let span = a.node().span();
                let text = show_bytes(self.text(span));
                let ty = text.split_once(char::is_whitespace).map_or("", |(_, t)| t.trim());
                let msg = format!("a FUNCTION's result is written `RETURNS {ty}`, not `AS {ty}`");
                return Err(self.error(span, msg));
            }
            let t = self.type_of(a)?;
            // An enum, or any type with `COLLECTIONS` or `RETURNVALUE` on (spec `language/collections`, "A
            // FUNCTION's result written with RETURNS"; design D10 of `lists-and-maps`).
            if collections || return_value || matches!(t, Ty::Enum(_)) {
                ProcKind::Function(t)
            } else {
                let msg = format!("a FUNCTION's type after `{word}` other than an enum");
                return Err(self.unsupported(a.node().span(), msg));
            }
        } else if function {
            if suffix.is_none() {
                let shown = show_bytes(self.text(name_tok.span));
                let msg = format!(
                    "the FUNCTION `{shown}` has no type: write `RETURNS` and the type of its result at the end of the line"
                );
                self.old_form(name_tok.span, &msg);
            }
            ProcKind::Function(suffix.unwrap_or_else(|| self.default_ty(&name)))
        } else if suffix.is_some() {
            // Measured: "Type symbols after a SUB name are invalid" (`verification\v42_x56`, `v55_x46`, `x50`).
            return Err(self.error(name_tok.span, "a SUB's name has no type suffix"));
        } else {
            ProcKind::Sub
        };
        // QB64pe's file included after the last line (design D7 of `m3-network-embed`): its names start with `_`,
        // a procedure named `_IKW_x` is a function of the language named `_x` (the old compiler registers it
        // without `_IKW`, `afterlastline.bm` lines 41–53), and any other is a helper the program cannot call.
        let auto = self.in_after_last_line(name_tok.span);
        let (name, keyword) = match name.strip_prefix("_IKW") {
            Some(rest) if auto && rest.starts_with('_') => (rest.to_string(), true),
            _ => (name, false),
        };
        // The program's OpenGL routine, which libqb calls each frame (design D3 of `m4-sub-gl`; `qb64pe.bas` 3066):
        // the first `SUB _GL` without parameters. With one, as a FUNCTION or a second time, `_GL` is a reserved
        // name as any other with `_` (measured, `verification\v59_x01`–`x05`: "Invalid name").
        let gl = !auto && name == "_GL" && kind == ProcKind::Sub && header.params().next().is_none() && !self.has_gl();
        if gl {
            self.settings.runtime_parts.insert(crate::RuntimePart::Gl);
        } else if !auto {
            self.reserved_proc(name_tok, &name, suffix, matches!(kind, ProcKind::Function(_)))?;
        }
        // A SUB and a FUNCTION may share a name: the old compiler checks a new FUNCTION's name only against other
        // FUNCTIONs and a new SUB's only against other SUBs (`qb64pe.bas` 25880–25883; measured,
        // `verification\v70_a1`–`a5`). The name as a statement is then the SUB, as a value the FUNCTION, as for a
        // library procedure beside a program one (`proc_as`).
        let first = self.procs_by_name.get(&name).copied();
        if let Some(other) = first {
            self.one_name(name_tok, function, other);
            let o = self.prog.proc(other);
            let other_kind = matches!(o.kind, ProcKind::Sub) != matches!(kind, ProcKind::Sub);
            if !other_kind
                || o.external.is_some()
                || self.proc_twins.contains_key(&name)
                || self.broken.contains(&other)
            {
                return Err(self.in_use(name_tok));
            }
        }
        let id = self.new_proc(name.clone(), kind);
        let returns = header
            .result_type()
            .is_some_and(|a| a.node().first_token().is_some_and(|t| self.word(t) == "RETURNS"));
        // `hidden_results` counts the hidden parameters as [`Self::declare_results`] adds them, so that a header
        // whose results fail part way never claims more than `params` holds.
        self.prog.procs[id.0 as usize].returns = returns || multi.is_some();
        if let Some(tys) = multi {
            self.multi_results.insert(id, tys);
        }
        if function {
            let raw = self.name_text(name_tok);
            self.function_names.insert(id, show_bytes(&raw[..name_end(&raw)]));
        }
        if !auto && self.module_builtin_name(&name) {
            self.builtin_named.insert(id);
        }
        if let Some(other) = first {
            self.procs_by_name.insert(name.clone(), other);
            self.proc_twins.insert(name.clone(), id);
        }
        if header.static_word().is_some() {
            self.static_procs.insert(id);
        }
        if auto {
            self.auto_procs.insert(id);
            if !keyword {
                self.hidden_procs.push((name, id));
            }
        }
        self.stmt.names.push((SymbolKind::Proc(id), name_tok.span));
        self.prog.symbols.mark_declaring(name_tok.span);
        self.prog.symbols.mark_declared(SymbolKind::Proc(id));
        Ok(id)
    }

    /// The error for a SUB or FUNCTION named at `t` where `other` has the name already, if one is a SUB and the other a
    /// FUNCTION and the edition `next` takes no such pair (spec `compiler/editions`, "Forms the next edition leaves
    /// out"). Two of one kind are the caller's error in every edition.
    pub(super) fn one_name(&mut self, t: Tok, function: bool, other: ProcId) {
        let o = self.prog.proc(other);
        let (kind, line) = match o.kind {
            ProcKind::Sub if function => ("SUB", o.line),
            ProcKind::Function(_) if !function => ("FUNCTION", o.line),
            ProcKind::Sub | ProcKind::Function(_) => return,
        };
        let at = if line > 0 {
            format!(" on line {line}")
        } else {
            String::new()
        };
        let msg = format!(
            "`{}` is the name of the {kind}{at} already: a SUB and a FUNCTION cannot share one",
            show_bytes(self.text(t.span))
        );
        self.old_form(t.span, &msg);
    }

    /// Enters a procedure of this name and kind, with no parameters or statements yet, and its scope of
    /// parameters.
    pub(super) fn new_proc(&mut self, name: String, kind: ProcKind) -> ProcId {
        let id = ProcId(to_u32(self.prog.procs.len()));
        self.prog.procs.push(Proc {
            name: name.clone(),
            kind,
            params: Vec::new(),
            result: None,
            returns: false,
            hidden_results: 0,
            copies: false,
            byref: Vec::new(),
            copied: Vec::new(),
            stmts: Vec::new(),
            file: FileId(0),
            line: 0,
            end_file: FileId(0),
            end_line: 0,
            external: None,
        });
        self.param_scopes.push(Scope::default());
        self.procs_by_name.insert(name, id);
        id
    }

    /// Enters the name of a procedure whose header has an error (already reported) as a broken procedure: calls
    /// of it then fail without a second error ("not a SUB", a wrong argument count). Nothing is entered when the
    /// header has no name or the name is already a procedure (a duplicate: calls go to the first one).
    pub(super) fn declare_broken(&mut self, header: ast::ProcHeader) {
        let (Some(keyword), Some(name_tok)) = (header.keyword(), header.name()) else {
            return;
        };
        let raw = self.text(name_tok.span);
        let name = show_bytes(&raw[..name_end(raw)].to_ascii_uppercase());
        if self.procs_by_name.contains_key(&name) {
            return;
        }
        // The kind matters only to keep a FUNCTION name from being used as a variable; the type is not known.
        let kind = if self.word(keyword) == "FUNCTION" {
            ProcKind::Function(Ty::F32)
        } else {
            ProcKind::Sub
        };
        let id = self.new_proc(name, kind);
        self.broken.insert(id);
    }

    /// Fails a use of a broken procedure without a diagnostic: its header's error is already reported, and its
    /// parameters are unknown.
    fn not_broken(&mut self, p: ProcId) -> R<()> {
        if self.broken.contains(&p) {
            self.stmt.stmt_error = true;
            return Err(Failed);
        }
        Ok(())
    }

    /// Whether a parameter's type may stand in a header with `above` `TYPE` blocks above it (`None` for a header of
    /// a `DECLARE LIBRARY` block, which `check\library.rs` holds to its own rule). Design D5 of
    /// `m4-builtins-param-types`; measured: "Illegal SUB/FUNCTION parameter" for a `TYPE` defined below the header,
    /// at the top level, in the procedure's own body or in a procedure below, for a scalar and an array parameter,
    /// called or not (`verification\v48_x12`, `x25`, `v49_x60`–`x65`); a `DECLARE` line changes nothing (`x64`).
    /// A type of an imported module is defined before the module that imports it is read (spec
    /// `language/modules`, "A parameter or result of an imported module's type"). The edition `next` lifts the rule
    /// (Q31 of the specification; spec `compiler/editions`, "Forms only the next edition allows").
    fn type_above(&mut self, above: Option<usize>, ty: Ty, span: Span) -> R<()> {
        let (Some(above), Ty::User(t)) = (above, ty) else {
            return Ok(());
        };
        if self.settings.next_forms {
            return Ok(());
        }
        let here = self.namespaces.current();
        if self.type_order.get(&t).is_some_and(|&(ns, k)| ns == here && k >= above) {
            let msg = format!(
                "the `TYPE {}` of a parameter must be defined above its SUB or FUNCTION",
                self.prog.type_name(ty)
            );
            return Err(self.error(span, msg));
        }
        Ok(())
    }

    /// Creates the parameter variables and the FUNCTION's result variable.
    pub(super) fn declare_params(&mut self, header: ast::ProcHeader, id: ProcId) -> R<()> {
        let mut scope = Scope::default();
        let above = self.types_above.get(&header.node().key()).copied();
        // Where `PARAMS` is on, the procedure takes copies, and a parameter may be `BYREF` (design 5 of
        // `parameter-passing`). In a `DECLARE LIBRARY` block the word before a name is `BYVAL`.
        let copies = self.prog.proc(id).external.is_none()
            && self
                .file_extensions(header.node().span().file)
                .is_on(qb64rust_base::extensions::Feature::Params);
        let byref: Vec<bool> = header.params().map(|p| copies && p.byref().is_some()).collect();
        let proc = &mut self.prog.procs[id.0 as usize];
        proc.copies = copies;
        proc.byref.clone_from(&byref);
        for (param, &marked) in header.params().zip(&byref) {
            let name_tok = self.need(param.name(), param.node().span())?;
            if param.array_parens().is_some() {
                self.declare_array_param(param, (name_tok, marked), id, above, &mut scope)?;
                continue;
            }
            if let Some(word) = param.redim() {
                let shown = show_bytes(self.text(name_tok.span));
                let msg = format!("`REDIM` in a header is for an array: `BYREF REDIM {shown}()`");
                return Err(self.error(word.span, msg));
            }
            if let Some((name, n)) = self.fixed_suffix(name_tok)? {
                // `t$n`: a `STRING` parameter of a name of its own (`t$` is another variable), `LEN` n.
                if let Some(a) = param.as_clause() {
                    return Err(self.suffix_and_as(a));
                }
                self.reserved(name_tok, &name, Some(Ty::Str))?;
                let key = (id, name.clone(), n);
                if self.procs_by_name.contains_key(&name) || self.fixed_params.contains_key(&key) {
                    return Err(self.in_use(name_tok));
                }
                let v = self.new_var(name, Ty::Str, Storage::Param(id));
                self.fixed_params.insert(key, v);
                self.param_len.insert(v, n);
                self.push_param(id, v, marked, name_tok);
                self.stmt.names.push((SymbolKind::Var(v), name_tok.span));
                continue;
            }
            let (name, suffix) = self.split_name(name_tok)?;
            let mut fixed = None;
            // The type the plain name is found by in the body: the parameter's, except for a default `STRING * n`.
            let mut key_ty = None;
            let as_clause = param.as_clause();
            let ty = match (suffix, as_clause) {
                (Some(_), Some(a)) => return Err(self.suffix_and_as(a)),
                (Some(t), None) => t,
                // Measured (`verification\v24_x33`): a parameter typed `STRING * n` by `_DEFINE` is one written
                // `AS STRING * n`: a `STRING` whose `LEN` is n.
                (None, None) => {
                    let default = self.untyped(name_tok, &name);
                    if let Ty::FixedStr(n) = default {
                        (fixed, key_ty) = (Some(n), Some(default));
                        Ty::Str
                    } else {
                        default
                    }
                }
                (None, Some(a)) if self.unsigned_string(a) => {
                    // Measured: "Illegal SUB/FUNCTION parameter" (`verification\v21_x42`, `x43`), though `DIM`
                    // takes `_UNSIGNED STRING`.
                    let span = a.node().span();
                    return Err(self.error(span, "a parameter cannot be `_UNSIGNED STRING`"));
                }
                (None, Some(a)) => match (self.fixed_string_size(a), a.size()) {
                    (true, Some(size)) => {
                        fixed = Some(self.fixed_param_len(size)?);
                        Ty::Str
                    }
                    _ => self.type_of_at(a, AsPlace::Param)?,
                },
            };
            self.type_above(above, ty, param.node().span())?;
            // A parameter of a user type is the place passed ([`Self::type_arg`]). A library procedure's `_BIT`
            // parameter is the error of its use (`library.rs`). A program's `_BIT` parameter is accepted, as
            // QB64pe does since `fae85f8e1` (`DECISIONS.md` 2026-11-02): the reference commit fails its C++ build
            // for one (`verification\v21_x20`–`x24`).
            // A library procedure's parameter is no BASIC variable: a built-in's name is accepted there (QB64pe's
            // `declare_library_header` tests, `BYVAL val AS LONG`).
            // Nor is a procedure's name in use there: raylib-64's `SetTextureWrap (…, BYVAL wrap AS LONG)` beside
            // raymath's `FUNCTION Wrap!` (measured, `verification\v79_b1`).
            let external = self.prog.proc(id).external.is_some();
            if external && crate::owns_heap(&self.prog.types, ty) {
                // Design D4 of `lists-and-maps`: a library's procedure takes no list or map.
                let msg = if matches!(ty, Ty::Ref { .. }) {
                    "a `DECLARE LIBRARY` parameter cannot be a shared record: a reference has no meaning outside the \
                     running program"
                } else {
                    "a `DECLARE LIBRARY` parameter cannot be a list or a map"
                };
                return Err(self.error(param.node().span(), msg));
            }
            if !external {
                self.reserved(name_tok, &name, suffix)?;
                self.record_name_taken(name_tok, &name, ty)?;
            }
            if (!external && self.procs_by_name.contains_key(&name)) || scope.vars.contains_key(&(name.clone(), ty)) {
                return Err(self.in_use(name_tok));
            }
            let v = self.new_var(name.clone(), ty, Storage::Param(id));
            scope.vars.insert((name.clone(), key_ty.unwrap_or(ty)), v);
            // Only an `AS` clause types the plain name. A parameter typed by a default is found as the name plus
            // the default type where it is named: after a `DEFxxx` in the body the plain name is another variable
            // (measured, `verification\v24_a_procs_subs`).
            if as_clause.is_some() {
                scope.plain.insert(name, ty);
            }
            if let Some(n) = fixed {
                self.param_len.insert(v, n);
            }
            self.push_param(id, v, marked, name_tok);
            self.stmt.names.push((SymbolKind::Var(v), name_tok.span));
        }
        if let ProcKind::Function(ty) = self.prog.proc(id).kind {
            let name = self.prog.proc(id).name.clone();
            let v = self.new_var(name.clone(), ty, Storage::Result(id));
            self.prog.procs[id.0 as usize].result = Some(v);
            // A record, list or map result is a variable of the FUNCTION by its name, so `Pair.Add a` and
            // `Origin.x = 3` reach it (design D10 of `lists-and-maps`).
            if let Ty::User(_) | crate::collection_types!() = ty
                && !self.multi_results.contains_key(&id)
            {
                scope.vars.insert((name.clone(), ty), v);
                scope.plain.insert(name, ty);
            }
        }
        if let (Some(list), Some(tys)) = (header.result_list(), self.multi_results.get(&id).cloned()) {
            self.declare_results(list, &tys, id, &mut scope)?;
        }
        self.param_scopes[id.0 as usize] = scope;
        Ok(())
    }

    /// The results of a FUNCTION with several results as its variables (OpenSpec change `return-value`, design 7;
    /// spec `language/procedures`, "The results of a FUNCTION are its variables"): the first is the FUNCTION's
    /// result variable by its name, each further one a hidden parameter after those written, which the caller
    /// passes by reference. A result's name may not be a parameter's.
    fn declare_results(&mut self, list: ast::ResultList, tys: &[Ty], id: ProcId, scope: &mut Scope) -> R<()> {
        let mut seen: Vec<String> = Vec::with_capacity(tys.len());
        for (k, (r, &ty)) in list.results().zip(tys).enumerate() {
            let name_tok = self.need(r.name(), r.node().span())?;
            let (name, suffix) = self.split_name(name_tok)?;
            if let (Some(_), Some(a)) = (suffix, r.as_clause()) {
                return Err(self.suffix_and_as(a));
            }
            self.reserved(name_tok, &name, None)?;
            self.record_name_taken(name_tok, &name, ty)?;
            if seen.contains(&name) {
                let shown = show_bytes(self.text(name_tok.span));
                let msg = format!("`{shown}` names two results; each result needs a name of its own");
                return Err(self.error(name_tok.span, msg));
            }
            seen.push(name.clone());
            let taken = scope.vars.keys().any(|(n, _)| *n == name) || scope.arrays.keys().any(|(n, _)| *n == name);
            if taken {
                let shown = show_bytes(self.text(name_tok.span));
                let msg = format!("`{shown}` is a parameter's name; a result needs a name of its own");
                return Err(self.error(name_tok.span, msg));
            }
            if self.procs_by_name.contains_key(&name) {
                return Err(self.in_use(name_tok));
            }
            let v = if k == 0 {
                self.prog.proc(id).result.expect("a FUNCTION has a result variable")
            } else {
                let v = self.new_var(name.clone(), ty, Storage::Param(id));
                let proc = &mut self.prog.procs[id.0 as usize];
                proc.params.push(v);
                proc.hidden_results += 1;
                // `RETURN a, b` sets it without naming it; like the first result, it is never "Unused variable".
                self.prog.not_reported_unused.insert(v);
                v
            };
            scope.vars.insert((name.clone(), ty), v);
            scope.plain.insert(name, ty);
            self.stmt.names.push((SymbolKind::Var(v), name_tok.span));
        }
        Ok(())
    }

    /// How many hidden parameters procedure `p` has after those written: one per result after the first, for a
    /// FUNCTION with several results.
    pub(super) fn hidden_params(&self, p: ProcId) -> usize {
        self.prog.proc(p).hidden_results
    }

    /// An array parameter, `name()` (design D6 of `m2-defxxx-common-arrays`; measured,
    /// `verification\v24_g_params`, `v24_x135`–`x160`, `x290`, `x291`): what stands between its parentheses is not
    /// read (`a(,)`, `a(1)`). Its element type is any an array may have, a `_BIT` and a user type included, which
    /// a scalar parameter cannot be. It is an array of the procedure's scope whose number of dimensions is found
    /// after the bodies ([`Checker::solve_dims`]). A scalar parameter of the same name is another variable; a
    /// second array parameter of the name and type is "Name already in use".
    fn declare_array_param(
        &mut self,
        param: ast::Param,
        (name_tok, marked): (Tok, bool),
        id: ProcId,
        above: Option<usize>,
        scope: &mut Scope,
    ) -> R<()> {
        let shown = show_bytes(self.text(name_tok.span));
        if self.fixed_suffix(name_tok)?.is_some() {
            // As `DIM a$3(2)`: not measured.
            return Err(self.unsupported(name_tok.span, format!("an array named with `$n`: `{shown}`")));
        }
        let (name, suffix) = self.split_name(name_tok)?;
        let as_clause = param.as_clause();
        let ty = match (suffix, as_clause) {
            (Some(_), Some(a)) => return Err(self.suffix_and_as(a)),
            (Some(t), None) => t,
            (None, None) => self.untyped(name_tok, &name),
            (None, Some(a)) if self.unsigned_string(a) => {
                // A scalar parameter cannot be one (`verification\v21_x42`); an array of them was not measured.
                let span = a.node().span();
                return Err(self.unsupported(span, "an `_UNSIGNED STRING` array parameter"));
            }
            (None, Some(a)) => match (self.fixed_string_size(a), a.size()) {
                (true, Some(size)) => Ty::FixedStr(self.fixed_param_len(size)?),
                _ => self.type_of_at(a, AsPlace::Param)?,
            },
        };
        self.type_above(above, ty, param.node().span())?;
        self.reserved(name_tok, &name, suffix)?;
        if self.procs_by_name.contains_key(&name) || scope.arrays.contains_key(&(name.clone(), ty)) {
            return Err(self.in_use(name_tok));
        }
        if scope.arrays.keys().any(|(n, _)| *n == name) {
            // Two array parameters of one name and two types: not measured.
            let msg = format!("a second array parameter named `{shown}`, of another type");
            return Err(self.unsupported(name_tok.span, msg));
        }
        let enums = self.param_enums(param)?;
        let next = self.no_old_forms(name_tok.span);
        if let Some(word) = param.redim().filter(|_| !next) {
            let msg = "`BYREF REDIM` in a header needs the edition `next`";
            return Err(self.error(word.span, msg));
        }
        let v = VarId(to_u32(self.prog.vars.len()));
        self.prog.vars.push(Var {
            conventional: false,
            instance: 0,
            implicit: false,
            name: name.clone(),
            ty,
            storage: Storage::Param(id),
            shape: Shape::Dynamic {
                dims: None,
                at_start: None,
            },
            sizing: match (next, param.redim()) {
                (false, _) => Sizing::Old,
                (true, Some(_)) => Sizing::Resizable,
                (true, None) => Sizing::Fixed,
            },
        });
        if !enums.is_empty() {
            // A parameter that names its dimensions has that many (spec `language/enums`, "An array parameter
            // declared by an enum").
            self.settle_dims(v, enums.len(), name_tok, param.node().span());
            self.array_enums.insert(v, enums);
        }
        scope.arrays.insert((name.clone(), ty), v);
        if as_clause.is_some() {
            scope.array_plain.insert(name, ty);
        }
        self.push_param(id, v, marked, name_tok);
        self.stmt.names.push((SymbolKind::Var(v), name_tok.span));
        Ok(())
    }

    /// Adds the variable `v` of a parameter (named `name_tok`, `BYREF` when `marked`) to procedure `id`'s
    /// parameters. Where the procedure takes copies, a parameter without `BYREF` whose value a caller's variable
    /// would share is copied on entry (design 5 of `parameter-passing`): a string, an array, a record, a list or
    /// a map. The caller's value goes to a hidden parameter, and `v`, the variable the body names, becomes a local
    /// that the procedure's first statements copy it into ([`Self::copy_params`], and for an array
    /// [`Checker::clone_array_params`] once its number of dimensions is known). A number is copied by the call
    /// itself ([`Self::one_arg`]).
    fn push_param(&mut self, id: ProcId, v: VarId, marked: bool, name_tok: Tok) {
        let shown = show_bytes(self.text(name_tok.span));
        self.param_shown.insert(v, shown.clone());
        let var = self.prog.var(v);
        let shared = var.is_array() || matches!(var.ty, Ty::Str | Ty::User(_) | crate::collection_types!());
        if !self.prog.proc(id).copies || marked || !shared {
            self.prog.procs[id.0 as usize].params.push(v);
            return;
        }
        // A lower-case letter is in no variable's name, so the hidden parameter's name is no other variable's.
        let name = format!("{}_in", var.name);
        let hidden = if var.is_array() {
            // The local is a dynamic array of the parameter's: its number of dimensions is found from everything
            // that names either, as a parameter's is.
            let mut h = var.clone();
            h.name = name;
            h.storage = Storage::Param(id);
            let hidden = VarId(to_u32(self.prog.vars.len()));
            self.prog.vars.push(h);
            if let Some(enums) = self.array_enums.get(&v).cloned() {
                self.array_enums.insert(hidden, enums);
            }
            self.dims.dims_open.insert(v);
            self.dims.dim_facts.push(DimFact::Same {
                arg: hidden,
                param: v,
                shown,
                span: name_tok.span,
                copied: true,
            });
            hidden
        } else {
            self.new_var(name, var.ty, Storage::Param(id))
        };
        self.prog.vars[v.0 as usize].storage = Storage::Local(id);
        let proc = &mut self.prog.procs[id.0 as usize];
        proc.params.push(hidden);
        proc.copied.push((hidden, v));
    }

    /// The procedure's first statements where it takes copies (design 5 of `parameter-passing`): each value a
    /// caller passed to a hidden parameter, copied into the variable of the parameter's name, as `=` copies it.
    /// They stand at the header's line.
    pub(super) fn copy_params(&mut self, id: ProcId, header: Node) {
        for (hidden, v) in self.prog.proc(id).copied.clone() {
            if self.prog.var(v).is_array() {
                // Made after the bodies, when the number of dimensions is known.
                let track = self.track(header);
                self.clone_at.insert(id, (header.span(), track, self.at.checking));
                continue;
            }
            let ty = self.prog.var(v).ty;
            let kind = if let Ty::User(_) = ty {
                StmtKind::CopyWhole {
                    from: Place::Var(hidden),
                    to: Place::Var(v),
                }
            } else {
                let value = Expr {
                    span: header.span(),
                    ty,
                    qb: ty,
                    kind: ExprKind::Load(Place::Var(hidden)),
                };
                StmtKind::Assign {
                    place: Place::Var(v),
                    value,
                }
            };
            self.push(header, kind);
        }
    }

    /// The copy of each array a procedure takes as a copy (design 5 of `parameter-passing`), made after the bodies
    /// are checked, when its number of dimensions is known. It is the procedure's first statement, at the header's
    /// line: when the array passed is allocated (`ExprKind::Allocated`), the local gets its bounds, as `REDIM`
    /// gives them, and its elements, as `a() = a_in()` copies them. An array whose number of dimensions nothing
    /// fixed is never allocated, so it needs no copy.
    pub(super) fn clone_array_params(&mut self) {
        let mut at: Vec<_> = self.clone_at.drain().collect();
        at.sort_by_key(|(id, _)| id.0);
        for (id, (span, track, checked)) in at {
            let mut clones = Vec::new();
            for (hidden, v) in self.prog.proc(id).copied.clone() {
                let Some(dims) = self.prog.var(v).shape.dim_count() else {
                    continue;
                };
                let stmt = |kind| Stmt {
                    span,
                    line: track.line,
                    include_line: track.include_line,
                    checked,
                    keeps: false,
                    skip: 0,
                    kind,
                };
                let bound = |upper: bool, k: usize| Expr {
                    span,
                    ty: Ty::I64,
                    qb: Ty::I64,
                    kind: ExprKind::Bound {
                        upper,
                        array: ArrayRef::Var(hidden),
                        dim: (k > 1).then(|| {
                            Box::new(Expr {
                                span,
                                ty: Ty::I32,
                                qb: Ty::I32,
                                kind: ExprKind::Int(i64::try_from(k).expect("a few dimensions")),
                            })
                        }),
                    },
                };
                let bounds = (1..=dims).map(|k| (bound(false, k), bound(true, k))).collect();
                let allocate = stmt(StmtKind::Allocate {
                    array: ArrayRef::Var(v),
                    bounds,
                    mode: crate::AllocMode::Redim,
                    join: crate::Join::None,
                });
                let copy = stmt(StmtKind::CopyArray {
                    from: ArrayRef::Var(hidden),
                    to: ArrayRef::Var(v),
                });
                let cond = Expr {
                    span,
                    ty: Ty::I32,
                    qb: Ty::I32,
                    kind: ExprKind::Allocated(hidden),
                };
                clones.push(stmt(StmtKind::If {
                    branches: vec![crate::Branch {
                        cond,
                        body: vec![allocate, copy],
                        line: track.line,
                        allocs: Vec::new(),
                    }],
                    else_: None,
                    end_line: track.line,
                }));
            }
            let stmts = &mut self.prog.procs[id.0 as usize].stmts;
            stmts.splice(0..0, clones);
        }
    }

    /// A name `t$n` (a fixed-length string's suffix): its name in upper case and n; `None` for any other name. n
    /// is read as the old compiler reads it ([`fixed_len`]).
    fn fixed_suffix(&mut self, t: Tok) -> R<Option<(String, u32)>> {
        match fixed_name(&self.name_text(t)) {
            None => Ok(None),
            Some((name, Some(n))) => Ok(Some((name, n))),
            Some((_, None)) => Err(self.error(t.span, FIXED_LEN_ERROR)),
        }
    }

    /// Whether an `AS` clause is `STRING * n`.
    pub(super) fn fixed_string_size(&self, a: ast::AsClause) -> bool {
        let words = self.as_words(a);
        a.size().is_some() && words == ["STRING"]
    }

    /// Whether an `AS` clause is `_UNSIGNED STRING`, with a length or not.
    fn unsigned_string(&self, a: ast::AsClause) -> bool {
        let words = self.as_words(a);
        words == ["_UNSIGNED", "STRING"]
    }

    /// The n of a parameter `AS STRING * n` (design D6): a number, read as [`fixed_len`] says. A constant's name
    /// there is not supported yet (parameters are read before any `CONST`).
    fn fixed_param_len(&mut self, size: Tok) -> R<u32> {
        let shown = show_bytes(self.text(size.span));
        if size.kind == SyntaxKind::Ident {
            let msg = format!("a constant as the length of a `STRING * n` parameter: `{shown}`");
            return Err(self.unsupported(size.span, msg));
        }
        self.fixed_len_of(size, false)
    }

    /// In a procedure, the `t$n` parameter a name token names, if any.
    pub(super) fn fixed_param_ref(&mut self, t: Tok) -> Option<VarId> {
        let p = self.cur?;
        let (name, n) = fixed_name(&self.name_text(t))?;
        let v = *self.fixed_params.get(&(p, name, n?))?;
        self.stmt.names.push((SymbolKind::Var(v), t.span));
        Some(v)
    }

    /// `RESET`, `CALL RESET`, `CALL CLOSE` or `CALL CLOSE(n, …)`: the statement `CLOSE` with those file numbers, as
    /// the old compiler writes them; `RESET` takes none ("Syntax error - RESET takes no parameters").
    fn close_call(&mut self, stmt: ast::CallStmt, name: &str) -> R<()> {
        let node = stmt.node();
        if let Some(bad) = stmt.unparsed_args() {
            return Err(self.error(bad.span(), format!("cannot read the arguments of `{name}`")));
        }
        let nodes = self.present_args(stmt.arg_list())?;
        if name == "RESET" && !nodes.is_empty() {
            return Err(self.error(node.span(), "`RESET` takes no arguments"));
        }
        let [form] = stmt_lookup("CLOSE", false)[..] else {
            unreachable!("`CLOSE` is one row with one stub entry");
        };
        let mut args = Vec::new();
        for n in nodes {
            let e = self.expr(n)?;
            if e.ty == Ty::Str {
                return Err(self.error(e.span, "`CLOSE` needs file numbers"));
            }
            args.push(crate::StmtArg::Value(self.store(e, Ty::I32)?));
        }
        self.push(node, StmtKind::Builtin { id: form.id, args });
        Ok(())
    }

    /// `CALL s(...)` or `s ...`: a SUB call, or a built-in statement (not supported yet).
    /// Where the extension `CALLPARENS` is on, a call without `CALL` takes its arguments in one pair of
    /// parentheses (spec `language/procedures`, "A call without parentheses where they are required"; design 6 of
    /// `call-parens`). The error shows the call as it is to be written when the arguments could be read.
    pub(super) fn call_needs_parens(&mut self, stmt: ast::CallStmt, shown: &str) -> R<()> {
        let node = stmt.node();
        let Some(list) = stmt.arg_list() else {
            return Ok(());
        };
        if stmt.call_keyword().is_some()
            || stmt.paren_args()
            || !self
                .file_extensions(node.span().file)
                .is_on(qb64rust_base::extensions::Feature::CallParens)
        {
            return Ok(());
        }
        let msg = match stmt.unparsed_args() {
            Some(_) => format!("a call takes its arguments in parentheses: `{shown}(…)`"),
            None => {
                let args = show_bytes(self.text(list.node().span()));
                format!("a call takes its arguments in parentheses: `{shown}({})`", args.trim())
            }
        };
        Err(self.error(node.span(), msg))
    }

    pub(super) fn call_stmt(&mut self, stmt: ast::CallStmt) -> R<()> {
        let node = stmt.node();
        let name_tok = self.need(stmt.name(), node.span())?;
        let (name, suffix) = match self.proc_fixed_name(name_tok) {
            Some((name, ty)) => (name, Some(ty)),
            None => self.split_name(name_tok)?,
        };
        let shown = show_bytes(self.text(name_tok.span));
        // `CALL ABSOLUTE(…)` is the old compiler's own, also where the program has a SUB of that name (measured,
        // `verification\v61_c9`); without parentheses the parser reported it, without `CALL` it is a call of a SUB.
        if name == "ABSOLUTE"
            && suffix.is_none()
            && stmt.call_keyword().is_some()
            && stmt.arg_list().is_some()
            && stmt.unparsed_args().is_none()
        {
            return self.call_absolute(stmt);
        }
        // libqb alone calls `SUB _GL` (design D3 of `m4-sub-gl`; `qb64pe.bas` 10863, on the path of a call of a SUB
        // the program has; measured, `verification\v59_x06`–`x08`: "Cannot call SUB _GL directly").
        // With a suffix: "Syntax error" (`x40`).
        if name == "_GL" && self.has_gl() {
            let msg = match suffix {
                None => "`SUB _GL` is called by the runtime, not by the program".to_string(),
                Some(_) => format!("`{shown}` is no statement: `SUB _GL` has no type suffix"),
            };
            return Err(self.error(name_tok.span, msg));
        }
        // An OpenGL routine written with a type suffix is no name of the table: "Syntax error", after `CALL`
        // "Expected CALL sub-name [(...)]" (measured, `verification\v59_x48`, `x49`).
        if suffix.is_some() && self.has_gl() && crate::opengl::gl_routine(&name).is_some() {
            let msg = match stmt.call_keyword() {
                Some(_) => format!("`CALL {shown}`: an OpenGL routine takes no type suffix"),
                None => format!("`{shown}` is no statement: an OpenGL routine takes no type suffix"),
            };
            return Err(self.error(name_tok.span, msg));
        }
        self.gl_routine_named(&name, suffix, false, name_tok)?;
        // A list's or a map's operation, before a SUB of the dotted name (design D6 of `lists-and-maps`).
        if let Some(named) = self.coll_op_named(name_tok, &name, suffix)? {
            return self.coll_op_stmt(stmt, named);
        }
        // The statements of memory blocks written inline (design D4 of `m3-mem`): `_MEMGET` is read as a call.
        // Measured: after `CALL` each is "Command not implemented" (`verification\v32_x90`–`x92`).
        if suffix.is_none() && matches!(name.as_str(), "_MEMGET" | "_MEMPUT" | "_MEMFILL") {
            if stmt.call_keyword().is_some() {
                return Err(self.error(name_tok.span, format!("`{shown}` cannot be written after `CALL`")));
            }
            if name == "_MEMGET" {
                return self.mem_get_stmt(stmt);
            }
        }
        if !self.procs_by_name.contains_key(&name) {
            let call = stmt.call_keyword().is_some();
            // `RESET`, `CALL RESET`, `CALL CLOSE` and `CALL CLOSE(n, …)` are `CLOSE` (design D4 of
            // `m4-statements-metacommands`; `qb64pe.bas` 10893–10902; measured, `verification\v57_s03`, `s12`, `s13`,
            // `s18`).
            if suffix.is_none() && (name == "RESET" || (call && name == "CLOSE")) {
                return self.close_call(stmt, &name);
            }
            if call && suffix.is_none() && name == "SWAP" && stmt.unparsed_args().is_none() {
                let operands = self.present_args(stmt.arg_list())?;
                return self.swap_of(node, operands);
            }
            // The old compiler's stubs with no rule of their own, and those after `CALL` the old compiler sends to
            // its generic path: "Command not implemented" (design D4; measured, `verification\v57_s01`–`s20`).
            let stub = match (name.as_str(), suffix) {
                ("TRON" | "TROFF" | "LIST" | "IOCTL", None) => true,
                ("MID", Some(Ty::Str)) => call,
                // A function after `CALL`: "Expected CALL sub-name [(...)]" (measured, `verification\v57_s19`).
                ("FRE", None) if call => {
                    return Err(self.error(name_tok.span, format!("`CALL {shown}`: no SUB of this name")));
                }
                _ => false,
            };
            if stub {
                return Err(self.error(name_tok.span, format!("`{shown}` is not implemented in QB64pe")));
            }
        }
        // A built-in statement whose entry has no template is written like a SUB call (`KILL f$`). So is one whose
        // template is a single argument, after `CALL` (measured, `verification\v26_x70`: `CALL _DEST(_CONSOLE)`;
        // without `CALL` the parser reads it by its template). A statement with a rule of its own (`SWAP`, `CLOSE`,
        // `MID$`) is none of these: after `CALL` it is "not supported yet" (the old compiler accepts `CALL SWAP(a,
        // b)`, measured, `verification\v26_x128`).
        let plain = match suffix {
            None => stmt_lookup(&name, false),
            Some(_) => Vec::new(),
        };
        let plain = match plain[..] {
            // A log statement's entry is the plain one of its row, with no template (`_LOGINFO msg$`).
            [form] if matches!(form.rule, StmtRule::Plain | StmtRule::Log(_)) => {
                let b = form.id.get();
                (b.specialformat.is_none() || matches!(b.template()[..], [Item::Arg])).then_some(form)
            }
            _ => None,
        };
        match self.proc_as(&name, true).map(|p| (p, self.prog.proc(p).kind)) {
            None if plain.is_some() => self.plain_stmt(stmt, plain.expect("checked")),
            Some((p, _)) if self.broken.contains(&p) => self.not_broken(p),
            Some((p, ProcKind::Sub)) if suffix.is_none() => {
                self.call_needs_parens(stmt, &shown)?;
                if let Some(bad) = stmt.unparsed_args() {
                    let span = bad.span();
                    let msg = match stmt
                        .arg_list()
                        .filter(|l| stmt.call_keyword().is_none() && in_one_pair(*l))
                    {
                        Some(l) => {
                            // The arguments may have a mistake of their own, such as a missing comma.
                            let (args, commas) = match l.node().tokens().len() {
                                2 => ("", ""),
                                _ => ("…", ", with its arguments separated by `,`"),
                            };
                            let call = format!("{shown}({args})");
                            format!("`{call}` needs the extension `CALLPARENS`, or `CALL`: `CALL {call}`{commas}")
                        }
                        None => {
                            format!("cannot read the arguments of `{shown}`; expected expressions separated by `,`")
                        }
                    };
                    return Err(self.error(span, msg));
                }
                let nodes = self.present_args(stmt.arg_list())?;
                let args = self.args(p, name_tok, &nodes, node.span())?;
                self.stmt.names.push((SymbolKind::Proc(p), name_tok.span));
                self.push(node, StmtKind::Call { proc: p, args });
                Ok(())
            }
            Some((p, ProcKind::Function(_))) if self.prog.proc(p).external.is_some() => {
                // Measured: "Syntax error" (`verification\v37_x33`).
                let msg = format!("the library FUNCTION `{shown}` cannot be called as a statement");
                Err(self.error(name_tok.span, msg))
            }
            // A function of QB64pe's file included after the last line is a function of the language: as a
            // statement it is the old compiler's "Syntax error" (measured, `verification\v44_x57`).
            Some((p, ProcKind::Function(_))) if self.auto_procs.contains(&p) => {
                Err(self.error(name_tok.span, format!("`{shown}` is a function, not a statement")))
            }
            // Measured: "Expected CALL sub-name [(...)]" after `CALL`, "Syntax error" without it, for every kind of
            // name (design D11 of `m4-statements-metacommands`; `verification\v21_x56`, `v57_f01`–`f11`).
            Some((_, ProcKind::Function(_))) if stmt.call_keyword().is_some() => Err(self.error(
                name_tok.span,
                format!("`CALL {shown}`: `{shown}` is a FUNCTION, not a SUB"),
            )),
            Some((_, ProcKind::Function(_))) => {
                let msg = format!("the FUNCTION `{shown}` cannot stand as a statement");
                Err(self.error(name_tok.span, msg))
            }
            // A built-in function that is no statement too (measured: `LEN("a")` alone is "Syntax error",
            // `verification\v20_x06_function_as_statement`).
            None if super::builtins::supported_builtin(&name, suffix).is_some()
                && !find_any(name.as_bytes()).any(|b| b.kind == Kind::Sub) =>
            {
                Err(self.error(name_tok.span, format!("`{shown}` is a function, not a statement")))
            }
            // The `ASC` statement without its `= code` (measured: "Expected =", `verification\v52_x07`); its stub
            // entry keeps it out of the arm above.
            None if name == "ASC" && suffix.is_none() => {
                Err(self.error(node.span(), "the `ASC` statement needs `= code` after its arguments"))
            }
            // A SUB written with a type suffix: "Syntax error" without `CALL` (measured, `verification\v66_c19`: `s$ 1`);
            // after `CALL` not measured.
            Some((_, ProcKind::Sub)) if stmt.call_keyword().is_none() => {
                let msg = format!("`{shown}` is no statement: the name of a SUB is written without a type suffix");
                Err(self.error(name_tok.span, msg))
            }
            Some((_, ProcKind::Sub)) => {
                let msg = format!("`{shown}` as a statement (a SUB of this name, written with a suffix)");
                Err(self.unsupported(name_tok.span, msg))
            }
            // A built-in statement or a keyword written with a suffix it does not take: "Syntax error" (measured,
            // `verification\v22_x20`, `v33_x50`, `v55_x21`–`x23`: `KILL$`, `_ASSERT$`, `CLS$`, `BEEP%`, `PRINT$`).
            _ if suffix.is_some() && !takes_suffix(&name, suffix) => {
                let msg = format!("`{shown}` is no statement: `{name}` does not take this suffix");
                Err(self.error(name_tok.span, msg))
            }
            _ if self.keyword_at(&name, name_tok.span) || find_any(name.as_bytes()).next().is_some() => {
                Err(self.unsupported(name_tok.span, format!("`{shown}`")))
            }
            // `ENUM Hue` in a file where `ENUM` is no word (design D6 of `extensions-switch-enum`).
            _ if (name == "ENUM" || name == "_ENUM") && suffix.is_none() && stmt.call_keyword().is_none() => {
                Err(self.enum_word_off(name_tok, &name))
            }
            // `IMPORT Words` in a file where `MODULES` is off or spelled the other way (design D2 of `modules`).
            _ if suffix.is_none()
                && stmt.call_keyword().is_none()
                && ["MODULE", "EXPORT", "IMPORT"].contains(&name.strip_prefix('_').unwrap_or(&name)) =>
            {
                Err(self.module_word_off(name_tok, &name))
            }
            // `REF TYPE City` in a file where `REF` is no word (spec `language/shared-records`, "The REF TYPE
            // block").
            _ if (name == "REF" || name == "_REF") && suffix.is_none() && stmt.call_keyword().is_none() => {
                Err(self.ref_word_off(name_tok, &name))
            }
            // `TRY` alone on a line in a file where it is no word (spec `language/try-blocks`, "The words where
            // TRYCATCH is off").
            _ if suffix.is_none()
                && stmt.call_keyword().is_none()
                && ["TRY", "CATCH", "FINALLY"].contains(&name.strip_prefix('_').unwrap_or(&name)) =>
            {
                Err(self.try_word_off(name_tok, &name))
            }
            // An OpenGL routine in a program without `SUB _GL`, or a `_GL…` name that is none (design D3 of
            // `m4-sub-gl`): the old compiler's "Syntax error".
            _ if self.is_gl_like(&name) => {
                let msg = if crate::opengl::gl_routine(&name).is_some() {
                    format!("`{shown}` is an OpenGL routine, which only a program with `SUB _GL` has")
                } else {
                    format!("`{shown}` is no statement and no SUB, and no OpenGL routine")
                };
                Err(self.error(name_tok.span, msg))
            }
            // A name with one leading underscore that the table does not hold, without `CALL`: "Syntax error"
            // (measured, `verification\v66_c24`). The table holds every SUB the old compiler registers and the names
            // `qb64pe.bas` special-cases (`tools\builtins\README.md`), and the `_GL…` names never come here (the arm
            // above).
            _ if name.starts_with('_') && !name.starts_with("__") && stmt.call_keyword().is_none() => {
                let msg = format!("`{shown}` is no statement and no SUB");
                Err(self.error(name_tok.span, msg))
            }
            // The old compiler's own calls `CALL INTERRUPT[X]` (`qb64pe.bas` 10606–10687), and a name with leading
            // underscores not measured above. `ABSOLUTE` that is no `CALL ABSOLUTE(…)` is a name like any other
            // (measured, "Syntax error", `verification\v61_c5`, `c6`).
            _ if name.starts_with('_') || matches!(name.as_str(), "INTERRUPT" | "INTERRUPTX") => {
                let msg = format!("`{shown}` as a statement (no SUB of this name)");
                Err(self.unsupported(name_tok.span, msg))
            }
            // A name that is no SUB, no keyword and no built-in, with or without arguments, also after `THEN`:
            // "Syntax error"; after `CALL` "Expected CALL sub-name [(...)]" (measured, `verification\v17_b_if_then_label`,
            // `v55_x24`–`x28`, `x33`, `x34`).
            _ if stmt.call_keyword().is_some() => {
                Err(self.error(name_tok.span, format!("`CALL {shown}`: no SUB of this name")))
            }
            _ => Err(self.error(name_tok.span, format!("`{shown}` is no statement and no SUB"))),
        }
    }

    /// `CALL ABSOLUTE([argument, …] offset)` (design D3 of `qbasic-testcases`; `qb64pe.bas` 10687–10766; measured,
    /// `verification\v61_c1`–`c4`, `c8`): each argument but the last is a variable, element or member, passed by
    /// its `VARPTR` (which puts it in conventional memory), or a number, passed through a slot there as a `SINGLE`,
    /// a `DOUBLE` or an `_INTEGER64`; the last is the code's offset, an `_UNSIGNED INTEGER`.
    fn call_absolute(&mut self, stmt: ast::CallStmt) -> R<()> {
        let node = stmt.node();
        let nodes = self.present_args(stmt.arg_list())?;
        let Some((&last, rest)) = nodes.split_last() else {
            // Measured: "Expected CALL sub-name (...)" (`qb64pe.bas` 10623).
            return Err(self.error(
                node.span(),
                "`CALL ABSOLUTE` needs the code's offset in its parentheses",
            ));
        };
        let mut args = Vec::with_capacity(rest.len());
        for &n in rest {
            let e = self.expr_as(n, super::Use::Place)?;
            let span = e.span;
            if let ExprKind::Load(_) = e.kind {
                args.push(AbsArg::Address(self.address_of(e, AddressWord::VarPtr, span)?));
                continue;
            }
            if e.ty == Ty::Str {
                return Err(self.error(span, "a `CALL ABSOLUTE` argument is a variable or a number"));
            }
            // An enum's value is no number here (spec `language/enums`, "A value of another type is refused").
            if let Ty::Enum(_) = e.qb {
                return Err(self.enum_refused(&e));
            }
            // By the type the old compiler believes the value has: `1.5!` is held as a `DOUBLE` here.
            let to = if e.qb == Ty::F32 {
                Ty::F32
            } else if e.qb.is_float() {
                Ty::F64
            } else {
                Ty::I64
            };
            let made = to_u32(self.prog.vars.len());
            args.push(AbsArg::Value(self.store(e, to)?, made));
        }
        let offset = self.expr(last)?;
        if offset.ty == Ty::Str {
            return Err(self.error(offset.span, "the offset of `CALL ABSOLUTE` is a number"));
        }
        let offset = self.store(offset, Ty::U16)?;
        self.settings.runtime_parts.insert(crate::RuntimePart::CallAbsolute);
        self.push(node, StmtKind::CallAbsolute { args, offset });
        Ok(())
    }

    pub(super) fn exit(&mut self, node: Node) -> R<()> {
        let word = ast::ExitStmt::cast(node)
            .and_then(|e| e.keyword())
            .map(|t| self.word(t));
        if !matches!(word.as_deref(), Some("SUB" | "FUNCTION")) {
            // `EXIT FOR`, `EXIT DO`... (the parser checked that the block is open).
            return self.exit_loop(node, word.as_deref().unwrap_or(""));
        }
        if self.cur.is_none() {
            let words = node.child_tokens().map(|t| self.word(t)).collect::<Vec<_>>().join(" ");
            let msg = format!("`{words}` must be inside a SUB or FUNCTION");
            return Err(self.error(node.span(), msg));
        }
        let shown = format!("EXIT {}", word.as_deref().unwrap_or(""));
        self.leaves_finally(node.span(), &shown, |_| false)?;
        self.push(node, StmtKind::Exit);
        Ok(())
    }

    /// The arguments of a call of procedure `p`, passed as design D4 says: a plain variable of exactly the
    /// parameter's type by reference, anything else as a converted copy.
    pub(super) fn args(&mut self, p: ProcId, name_tok: Tok, nodes: &[ast::Expr], span: Span) -> R<Vec<Arg>> {
        if self.bit_param(p) {
            return Err(self.in_use(name_tok));
        }
        let mut params = self.prog.proc(p).params.clone();
        // The hidden parameters of further results are passed by [`Self::multi_assign`].
        params.truncate(params.len() - self.hidden_params(p));
        let gl = self.is_gl_proc(p);
        if nodes.len() != params.len() {
            let n = params.len();
            // An OpenGL routine's is "Syntax error" (measured, `verification\v59_x09`, `x31`), a program's
            // procedure's "Incorrect number of arguments": worded apart for the note after the error.
            let msg = format!(
                "{}`{}` takes {n} argument{}, not {}",
                if gl { "the OpenGL routine " } else { "" },
                show_bytes(self.text(name_tok.span)),
                if n == 1 { "" } else { "s" },
                nodes.len()
            );
            return Err(self.error(span, msg));
        }
        let byval = self
            .prog
            .proc(p)
            .external
            .as_ref()
            .map(|e| e.byval.clone())
            .unwrap_or_default();
        let mut args = Vec::with_capacity(nodes.len());
        for (k, (&node, param)) in nodes.iter().zip(params).enumerate() {
            let at = args.len();
            self.one_arg(&mut args, (p, k), node, param, gl, &byval)?;
            let proc = self.prog.proc(p);
            let shared = proc.external.is_none() && !proc.copied.iter().any(|&(h, _)| h == param);
            let lent = args[at].element_of().filter(|_| shared);
            self.prog.lends |= lent.is_some_and(|v| {
                let var = self.prog.var(v);
                var.sizing.lends(matches!(var.storage, Storage::Param(_)))
            });
            self.keep_call_arg(&args[at], param, node.node().span());
        }
        Ok(args)
    }

    /// Keeps an argument that is a place for [`Checker::conventional_args`]: its variable moves to conventional
    /// memory when the parameter is there.
    ///
    /// A string value's copy is not in conventional memory, as the old compiler's (`verification\v61_p7`): `SADD`
    /// of it in the procedure is a heap address cut to 16 bits (a QB64pe behaviour to review in `SOMEDAY.md`).
    fn keep_call_arg(&mut self, arg: &Arg, param: VarId, span: Span) {
        let Some(root) = arg.root() else {
            return;
        };
        self.call_args.push(CallArg { param, root, span });
    }

    /// After every body is checked, the arguments of the parameters in conventional memory (those a `VARPTR`,
    /// `VARSEG`, `SADD` or `VARPTR$` names) are put there, to a fixed point: a variable, element or member passed
    /// moves its variable, an array passed moves the array, and a parameter so moved carries the need to its own
    /// callers (design D2 of `qbasic-testcases`; measured, `verification\v61_p1`–`p6`). A plain scalar variable
    /// passed there, a parameter among them, is the old compiler's internal error (`v61_px1`–`px8`); here it moves
    /// too (`DIVERGENCES-QB64PE.md` D-124). A value gets a slot of its call site when the emitter writes it
    /// ([`Arg::Temp`]).
    pub(super) fn conventional_args(&mut self) {
        let calls = std::mem::take(&mut self.call_args);
        let mut reported = vec![false; calls.len()];
        loop {
            let mut changed = false;
            for (i, c) in calls.iter().enumerate() {
                if !self.prog.var(c.param).conventional || reported[i] {
                    continue;
                }
                let ty = self.prog.var(c.root).ty;
                if self.prog.var(c.root).conventional {
                    continue;
                }
                // Each call is a statement of its own here: one error each.
                self.stmt.stmt_error = false;
                if crate::owns_desc(&self.prog.types, ty) || self.prog.is_mem(ty) {
                    reported[i] = true;
                    let msg = "a `TYPE` with a dynamic member array or a `_MEM`, passed to a parameter in conventional \
                               memory";
                    let _ = self.unsupported(c.span, msg);
                } else {
                    self.prog.vars[c.root.0 as usize].conventional = true;
                    changed = true;
                }
            }
            if !changed {
                return;
            }
        }
    }

    /// Argument `k` of a call of `p` ([`Checker::args`]), pushed onto `args`.
    fn one_arg(
        &mut self,
        args: &mut Vec<Arg>,
        (p, k): (ProcId, usize),
        node: ast::Expr,
        param: VarId,
        gl: bool,
        byval: &[bool],
    ) -> R<()> {
        let pty = self.prog.var(param).ty;
        if let Some(arg) = self.byref_marks_of((p, k), node, param)? {
            args.push(arg);
            return Ok(());
        }
        // Where the procedure's file has `PARAMS` on, an argument without `BYREF` is a copy (design 5 of
        // `parameter-passing`): a number is copied by the call, any other value by the procedure on entry
        // ([`Self::push_param`]); an item is passed as a copy that is not stored back.
        let copies = self.prog.proc(p).copies;
        if self.prog.var(param).is_array() {
            args.push(self.array_arg(node, param)?);
            return Ok(());
        }
        // To an OpenGL routine a whole array is the value it stands for, its first element (measured,
        // `verification\v59_x30`; the old compiler's C++ passes `((int32*)(__ARRAY_LONG_V[0]))[0]`).
        if let Some((_, t)) = self.whole_array(node).filter(|_| !gl) {
            // Measured: "Whole array cannot be passed to a scalar SUB parameter" (`verification\v24_x147`).
            let shown = show_bytes(self.text(t.span));
            let msg = format!("the whole array `{shown}()` cannot be passed to a parameter that is no array");
            return Err(self.error(node.node().span(), msg));
        }
        if byval.get(k).copied().unwrap_or(false) {
            args.push(self.byval_arg(node, pty, gl, k)?);
            return Ok(());
        }
        if let Ty::User(_) = pty {
            let arg = self.type_arg(node, pty)?;
            args.push(self.item_copy(arg, copies, node));
            return Ok(());
        }
        if let crate::collection_types!() = pty {
            let arg = self.coll_arg(node, pty)?;
            args.push(self.item_copy(arg, copies, node));
            return Ok(());
        }
        if let crate::ref_types!() = pty {
            let arg = self.ref_arg(node, pty, copies)?;
            args.push(arg);
            return Ok(());
        }
        // A parameter of an enum takes a value of that enum only (spec `language/enums`, "An argument of another
        // enum"); its variable, element or member is passed by reference as a `LONG`'s is.
        let e = match pty {
            Ty::Enum(id) => {
                let e = self.expr_or_enum(node)?;
                self.enum_value(e, id)?
            }
            crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::User(_) => self.expr(node)?,
            crate::collection_types!() => unreachable!("a list or map argument is passed above"),
            crate::ref_types!() => unreachable!("a reference is passed above"),
        };
        // The old compiler words a FUNCTION's "... required for function" and a SUB's "... for sub"
        // (`verification\v44_x56`), so the two are told apart for the note after the error.
        let of = match self.prog.proc(p).kind {
            ProcKind::Function(_) => " of a FUNCTION",
            ProcKind::Sub => "",
        };
        match (e.ty == Ty::Str, pty == Ty::Str) {
            (true, false) => {
                return Err(self.error(e.span, format!("a number is required for this parameter{of}")));
            }
            (false, true) => {
                return Err(self.error(e.span, format!("a string is required for this parameter{of}")));
            }
            _ => {}
        }
        // A place of exactly the parameter's type is passed by reference: a variable, an element, a member
        // (measured, `v18_c_byref`). In parentheses, `(n)`, it is a copy; a string variable is passed by reference
        // even in parentheses (measured, `s08_byref`: `addbang (s$)` changes `s$`), a string element or member
        // in parentheses was not measured.
        let parenthesized = matches!(node, ast::Expr::Paren(_));
        // A fixed-length string variable, element or member to a `STRING` parameter is passed by reference, also
        // in parentheses (measured, `v21_c_fixed_args`): the procedure's stores reach it cut and padded (design D6).
        let fixed = |t: Ty| pty == Ty::Str && matches!(t, Ty::FixedStr(_));
        // Where the procedure takes copies, a string variable, element or member goes as it is, and the procedure
        // copies it on entry ([`Self::push_param`]); a copy here too would copy it twice. The procedure reads what it
        // was given only then. An item stays a copy: a list's items may move during the call.
        if copies
            && pty == Ty::Str
            && let ExprKind::Load(place) = &e.kind
            && let ty = self.prog.place_ty(place)
            && (ty == Ty::Str || fixed(ty))
            && !place.has_item()
        {
            args.push(Arg::Ref(place.clone()));
            return Ok(());
        }
        if !copies
            && let ExprKind::Load(place) = &e.kind
            && let ty = self.prog.place_ty(place)
            && (ty == pty || fixed(ty) || same_storage(ty, pty, self.prog.pointer_bytes()) || same_bits(ty, pty))
        {
            // An element of a `_BIT` array is packed, so it has no address: "Cannot pass _BIT array offsets"
            // (`qb64pe.bas` 12172, before and after `fae85f8e1`; measured with both, `verification\v67_b_elements`).
            // In parentheses it is a copy, as for any type.
            if !parenthesized
                && matches!(ty, Ty::Bit { .. })
                && let Place::Element { .. } = place
            {
                let msg = "an element of a `_BIT` array cannot be passed to a `_BIT` parameter of its width";
                return Err(self.error(e.span, msg));
            }
            // A `STRING * n` member of an item to a `STRING` parameter: its copy in and back, cut and padded, is not
            // built. Its slot cannot be passed as a variable's is, in parentheses or not (below).
            if place.has_item() && matches!(ty, Ty::FixedStr(_)) {
                let msg = "a `STRING * n` member of a list's or map's item as an argument";
                return Err(self.unsupported(e.span, msg));
            }
            // An item passed by reference is copied in and back (design D8 of `lists-and-maps`). Its slot cannot
            // be passed itself: the procedure may add to the list and so move its items.
            if !parenthesized && place.has_item() {
                args.push(Arg::Item(place.clone()));
                return Ok(());
            }
            match (parenthesized, place) {
                (false, _) => {
                    args.push(Arg::Ref(place.clone()));
                    return Ok(());
                }
                (true, Place::Var(_)) if pty == Ty::Str => {
                    args.push(Arg::Ref(place.clone()));
                    return Ok(());
                }
                (true, Place::Element { .. } | Place::Member { .. }) if fixed(ty) => {
                    args.push(Arg::Ref(place.clone()));
                    return Ok(());
                }
                (true, Place::Element { .. } | Place::Member { .. }) if pty == Ty::Str => {
                    let msg = "a string element or member in parentheses as an argument";
                    return Err(self.unsupported(e.span, msg));
                }
                (true, _) => {}
            }
        }
        let made = to_u32(self.prog.vars.len());
        // A copy for a `_BIT` parameter is its storage type, the value not cut to the parameter's width: `s 100` to
        // `_BIT * 5` is 100 in the procedure until it is stored there (QB64pe after `fae85f8e1` writes
        // `pass1=100` into an `int32`; measured with it, `verification\v67_a_values`).
        let to = if let Ty::Bit { .. } | Ty::Enum(_) = pty {
            pty.storage()
        } else {
            pty
        };
        args.push(Arg::Temp(self.store(e, to)?, made));
        Ok(())
    }

    /// An item passed to a procedure that takes copies (`copies`): a copy that is not stored back, as an item in
    /// parentheses is (design D8 of `lists-and-maps`). Any other argument as it is.
    fn item_copy(&self, arg: Arg, copies: bool, node: ast::Expr) -> Arg {
        if !copies {
            return arg;
        }
        let Arg::Item(place) = arg else {
            return arg;
        };
        let made = to_u32(self.prog.vars.len());
        let ty = self.prog.place_ty(&place);
        let span = node.node().span();
        let kind = ExprKind::Load(place);
        Arg::Temp(Expr { span, ty, qb: ty, kind }, made)
    }

    /// The argument for a `BYVAL` parameter of a library procedure, of type `pty` (design D1 of
    /// `m3-declare-library`; measured, `verification\v37_b`, `v37_c`, `x28`): the value converted as for an
    /// assignment, or `NULL` ([`Self::null_arg`]). A user type cannot be one: "User defined types in expressions are
    /// invalid".
    ///
    /// To an OpenGL routine (`gl`) an integer is not folded into the parameter's type: the old compiler writes a
    /// constant or a literal as it stands (`3042ll` for `_GL_BLEND` into a `GLenum`, `256` into a `GLboolean`, `-1`
    /// into a `GLuint`; read in its `-z` output, design D4 of `m4-sub-gl`), and C converts it to the same value.
    ///
    /// A string is the old compiler's "Number required for sub" as the first argument, "2nd sub argument requires a
    /// number" and so on after it (measured, `verification\v59_x10`, `x29`, `x51`): worded with the same ordinal, so
    /// that the note after the error is the old message (argument `k`, from 0).
    fn byval_arg(&mut self, node: ast::Expr, pty: Ty, gl: bool, k: usize) -> R<Arg> {
        if let Ty::User(_) = pty {
            let msg = format!(
                "a `BYVAL` parameter of `TYPE {}` takes no value (a user type is passed by reference)",
                self.prog.type_name(pty)
            );
            return Err(self.error(node.node().span(), msg));
        }
        let null = self.null_arg(node);
        let e = self.expr(node)?;
        if e.ty == Ty::Str {
            // A `STRING` parameter cannot be `BYVAL` (`x10`), so this one is a number.
            let msg = match k {
                0 => "a number is required for this parameter".to_string(),
                _ => format!("a number is required for the {} argument", ordinal(k + 1)),
            };
            return Err(self.error(e.span, msg));
        }
        if null {
            return Ok(Arg::Null);
        }
        let to = pty.held_value();
        if gl && e.ty.is_int() && e.ty != to {
            let how = crate::conversion(e.ty, to);
            return Ok(Arg::Value(super::expr::conv(e, to, how)));
        }
        Ok(Arg::Value(self.store(e, pty)?))
    }

    /// The argument for a parameter of the user type `pty` (design D9 of `m2-defxxx-common-arrays`; measured,
    /// `verification\v24_h_type_params`, `v24_x211`–`x213`, `x308`): a variable, an element or a member of exactly
    /// that type, passed by reference. An element with an index outside its bounds raises error 9 and the
    /// procedure is not entered.
    ///
    /// - A place of another type is "User defined types in expressions are invalid", a number "TYPE 't1' required
    ///   for sub".
    /// - A place in parentheses, `move (q)`, is "UNEXPECTED INTERNAL COMPILER ERROR!" in the old compiler: an
    ///   error here.
    pub(super) fn type_arg(&mut self, node: ast::Expr, pty: Ty) -> R<Arg> {
        let span = node.node().span();
        let required = format!("this parameter takes a variable of `TYPE {}`", self.prog.type_name(pty));
        if let ast::Expr::Paren(p) = node
            && let Some(inner) = p.inner()
            && let Some(place) = self.whole_place(inner)?
        {
            // An item in parentheses is a copy, not stored back (spec `language/collections`, "An item as an
            // argument"): there is no variable to stand for, as there is for a record variable.
            if place.has_item() && self.prog.place_ty(&place) == pty {
                let made = to_u32(self.prog.vars.len());
                let kind = ExprKind::Load(place);
                return Ok(Arg::Temp(
                    Expr {
                        span,
                        ty: pty,
                        qb: pty,
                        kind,
                    },
                    made,
                ));
            }
            // A place of another type in parentheses is no value of the type, as without them.
            let msg = if self.prog.place_ty(&place) == pty {
                format!("{required}, which cannot stand in parentheses")
            } else {
                required
            };
            return Err(self.error(span, msg));
        }
        match self.whole_place(node)? {
            // A record item is copied in and back (design D8 of `lists-and-maps`), as in [`Self::arg`].
            Some(place) if place.has_item() && self.prog.place_ty(&place) == pty => Ok(Arg::Item(place)),
            Some(place) if self.prog.place_ty(&place) == pty => Ok(Arg::Ref(place)),
            Some(_) => Err(self.error(span, required)),
            None => {
                self.expr(node)?;
                Err(self.error(span, required))
            }
        }
    }

    /// `name()` naming an array that is visible here: the array and the name's token.
    pub(super) fn whole_array(&mut self, node: ast::Expr) -> Option<(VarId, Tok)> {
        let ast::Expr::Call(call) = node else {
            return None;
        };
        if !call.arg_list().is_some_and(|l| l.args().is_empty()) {
            return None;
        }
        let t = call.name()?;
        let (name, suffix) = self.split_name(t).ok()?;
        self.find_array(&name, suffix).map(|a| (a, t))
    }

    /// Whether an array of elements `of` may be passed to the array parameter `param`: in the edition `next` one of the
    /// parameter's own type, else one of its kind and width ([`array_kind`]).
    fn array_type_fits(&self, of: Ty, param: VarId) -> bool {
        let (p, bytes) = (self.prog.var(param), self.prog.pointer_bytes());
        match p.sizing {
            Sizing::Old => array_kind(of, bytes) == array_kind(p.ty, bytes),
            Sizing::Fixed | Sizing::Resizable => of == p.ty,
        }
    }

    /// The argument for the array parameter `param` (design D6 of `m2-defxxx-common-arrays`; measured,
    /// `verification\v24_g_params`, `v24_x135`–`x160`, `x178`–`x180`, `x286`–`x296`): a whole array written
    /// `name()`, static or dynamic, allocated or not, the procedure's own array parameter included.
    ///
    /// - Its element type has the parameter's kind and width ([`array_kind`]); else "Incorrect array type passed
    ///   to sub".
    /// - Anything that is no `name()` is "Expected arrayname()". In parentheses, `(x())`, the old compiler
    ///   accepts it and its C++ build fails (`x145`): an error here (`DECISIONS.md` 2026-10-08).
    /// - A name that names no array becomes one in the main module, as a use without `DIM` with one index does
    ///   (`x146`, `x286`, `x287`, `x293`, `x295`), and is "Expected (...)" in a procedure (`x292`).
    /// - Its number of dimensions is one fact about the parameter's ([`Checker::solve_dims`]); an array that has
    ///   no number yet (another parameter, an array listed by `COMMON a()` or `STATIC a()`, `x288`, `x289`) gets
    ///   the parameter's.
    ///
    /// A whole member array is passed as a static array with its bounds (`t.v()`, `a(1).v()`; measured,
    /// `verification\v24_x200`, `x315`).
    pub(super) fn array_arg(&mut self, node: ast::Expr, param: VarId) -> R<Arg> {
        let span = node.node().span();
        if let Some((array, parens, t)) = self.member_array(node)? {
            let shown = show_bytes(self.text(t.span));
            if !parens {
                // Measured: "Expected: Array Name()" (`verification\v24_x319`).
                let msg = format!("this parameter takes a whole array, written `{shown}()`");
                return Err(self.error(span, msg));
            }
            let (aty, pty) = (self.prog.array_ty(&array), self.prog.var(param).ty);
            if !self.array_type_fits(aty, param) {
                let msg = format!(
                    "the array `{shown}` ({}) cannot be passed to an array parameter of type {}",
                    self.prog.type_name(aty),
                    self.prog.type_name(pty)
                );
                return Err(self.error(span, msg));
            }
            if self.prog.var(param).sizing == Sizing::Resizable && !self.is_dynamic_member(&array) {
                let msg = format!(
                    "the bounds of the member array `{shown}` are fixed, and this parameter may resize the array it gets"
                );
                return Err(self.error(span, msg));
            }
            let count = self.prog.array_dims(&array).expect("a member array has its bounds");
            self.dims.dim_facts.push(DimFact::Count {
                array: param,
                shown: self.prog.var(param).name.to_ascii_lowercase(),
                count,
                span,
                passed: true,
                op: None,
            });
            return Ok(Arg::Array(array));
        }
        let call = match node {
            ast::Expr::Call(call) if call.arg_list().is_some_and(|l| l.args().is_empty()) => call,
            ast::Expr::Paren(p) if p.inner().is_some_and(|inner| self.whole_array(inner).is_some()) => {
                return Err(self.error(span, "an array argument cannot stand in parentheses"));
            }
            ast::Expr::Literal(_)
            | ast::Expr::List(_)
            | ast::Expr::Interp(_)
            | ast::Expr::New(_)
            | ast::Expr::Nothing(_)
            | ast::Expr::NameRef(_)
            | ast::Expr::Call(_)
            | ast::Expr::Field(_)
            | ast::Expr::Item(_)
            | ast::Expr::Paren(_)
            | ast::Expr::Prefix(_)
            | ast::Expr::Bin(_) => {
                return Err(self.error(span, "this parameter takes a whole array, written `name()`"));
            }
        };
        let t = self.need(call.name(), span)?;
        let (name, suffix) = self.split_name(t)?;
        let shown = show_bytes(self.text(t.span));
        let array = match self.find_array(&name, suffix) {
            Some(a) => a,
            None if self.cur.is_some() => {
                let msg = format!("`{shown}()` names no array here (an array passed in a SUB or FUNCTION must exist)");
                return Err(self.error(span, msg));
            }
            None => self.implicit_array(t, &name, suffix, 1, call.node())?,
        };
        let (aty, pty) = (self.prog.var(array).ty, self.prog.var(param).ty);
        if !self.array_type_fits(aty, param) {
            let msg = format!(
                "the array `{shown}` ({}) cannot be passed to an array parameter of type {}",
                self.prog.type_name(aty),
                self.prog.type_name(pty)
            );
            return Err(self.error(span, msg));
        }
        if self.prog.var(param).sizing == Sizing::Resizable
            && let Some(why) = self.fixed_array(array, &shown)
        {
            let msg = format!("this argument may be resized, and {why}");
            return Err(self.error(span, msg));
        }
        self.enum_array_arg(array, param, span)?;
        let fact = match self.prog.var(array).dim_count() {
            Some(count) => DimFact::Count {
                array: param,
                shown: self.prog.var(param).name.to_ascii_lowercase(),
                count,
                span,
                passed: true,
                op: None,
            },
            None => {
                if !matches!(self.prog.var(array).storage, Storage::Param(_)) {
                    self.dims.dims_open.insert(array);
                }
                DimFact::Same {
                    arg: array,
                    param,
                    shown,
                    span,
                    copied: false,
                }
            }
        };
        self.dims.dim_facts.push(fact);
        self.stmt.names.push((SymbolKind::Var(array), t.span));
        Ok(Arg::Array(ArrayRef::Var(array)))
    }

    /// A call of FUNCTION `p` (`args` is `None` for the bare name). A SUB, or the name with another suffix than
    /// the function's, is an error.
    pub(super) fn call_function(
        &mut self,
        p: ProcId,
        t: Tok,
        suffix: Option<Ty>,
        args: Option<ast::ArgList>,
        span: Span,
    ) -> R<Expr> {
        self.not_broken(p)?;
        let ProcKind::Function(ty) = self.prog.proc(p).kind else {
            return Err(self.in_use(t));
        };
        // Measured: a call of a one-bit FUNCTION (`` ` ``, `` ~` ``) that writes the suffix is "Name already in use"
        // (`verification\v21_x16`, `x17`, `x47`, `v70_h1`; uncalled it compiles, `x48`); one without a suffix is
        // called as any other (`v70_h2`, the Museum's `aouwt\QB-WM\wm.bas`). A `_BIT * n` FUNCTION (`` `3 ``,
        // `` ~`3 ``) is called as any other (`v21_a_functions`).
        if suffix.is_some_and(|s| !suffix_fits(s, ty)) || (suffix.is_some() && matches!(ty, Ty::Bit { width: 1, .. })) {
            return Err(self.in_use(t));
        }
        let proc = self.prog.proc(p);
        if proc.external.is_some() && proc.params.is_empty() && args.is_some() {
            // Measured: "Expected (...)", also when the declaration has `()` (`verification\v37_x14`, `x54`).
            let msg = format!(
                "`{}` is called without parentheses: a library FUNCTION without parameters",
                show_bytes(self.text(t.span))
            );
            return Err(self.error(span, msg));
        }
        // A program FUNCTION's argument left out: "Invalid expression" for the last, "Syntax error" for another
        // (design D11 of `m4-statements-metacommands`; measured, `verification\v57_o18`–`o20`).
        if proc.external.is_none()
            && let Some(list) = args
            && list.type_arg().is_none()
        {
            let given = list.args();
            if given.iter().any(Option::is_none) {
                let shown = show_bytes(self.text(t.span));
                let msg = if given.last().is_some_and(Option::is_none) {
                    format!("the last argument of the FUNCTION `{shown}` is left out")
                } else {
                    format!("the FUNCTION `{shown}` cannot have an argument left out")
                };
                return Err(self.error(list.node().span(), msg));
            }
        }
        if let Some(results) = self.multi_results.get(&p)
            && self.multi_call != Some(span)
        {
            // Spec `language/procedures`, "Where a call with several results may stand".
            let n = results.len();
            let shown = show_bytes(self.text(t.span));
            let msg = format!(
                "`{shown}` returns {n} values, so only a statement that takes them may call it, as `a, b = {shown}(…)`"
            );
            return Err(self.error(span, msg));
        }
        let nodes = self.present_args(args)?;
        let args = self.args(p, t, &nodes, span)?;
        self.stmt.names.push((SymbolKind::Proc(p), t.span));
        if let Ty::User(_) | crate::collection_types!() = ty
            && self.whole_result != Some(span)
            && self.multi_call != Some(span)
        {
            // Design D10 of `lists-and-maps`: such a result is taken whole only by [`Self::value_or_result`].
            let shown = show_bytes(self.text(span));
            let msg = format!(
                "`{shown}` gives a new `{}`: store it in a variable first (`x = {shown}`)",
                self.prog.type_name(ty)
            );
            return Err(self.error(span, msg));
        }
        Ok(Expr {
            span,
            ty: ty.held_value(),
            qb: ty.believed_value(),
            kind: ExprKind::CallProc { proc: p, args },
        })
    }
}

/// Whether a suffix on a FUNCTION's name fits its type: its own suffix, or `$` for a FUNCTION `f$n` (measured:
/// `fs$("a")` calls `fs$5`, `fs$4("a")` is "Name already in use", `verification\v21_g_fixed_function`).
pub(super) fn suffix_fits(suffix: Ty, function: Ty) -> bool {
    suffix == function || (suffix == Ty::Str && matches!(function, Ty::FixedStr(_)))
}

/// Whether `name` written with `suffix` may stand as a statement word: true for a word that is no keyword and no
/// built-in statement (the rules after it judge those), and for a built-in statement that must have `$` (`MID$`)
/// written with it.
fn takes_suffix(name: &str, suffix: Option<Ty>) -> bool {
    let mut stmts = find_any(name.as_bytes()).filter(|b| b.kind == Kind::Sub).peekable();
    if !is_keyword(name.as_bytes()) && stmts.peek().is_none() {
        return true;
    }
    suffix == Some(Ty::Str) && stmts.any(|b| b.musthave == Some("$"))
}

/// Whether the arguments stand in one pair of parentheses, as `CALLPARENS` reads them: `(3, 4)`, not `(3), (4)`.
fn in_one_pair(list: ast::ArgList) -> bool {
    let tokens = list.node().tokens();
    let mut depth = 0;
    let closes = tokens.iter().position(|t| {
        if t.kind == SyntaxKind::LParen {
            depth += 1;
        } else if t.kind == SyntaxKind::RParen {
            depth -= 1;
        }
        depth == 0
    });
    tokens.len() > 1 && closes == Some(tokens.len() - 1)
}

/// `n` as an English ordinal, as the old compiler writes an argument's place: `2nd`, `3rd`, `11th`, `21st`.
fn ordinal(n: usize) -> String {
    let end = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{end}")
}

/// Whether a place of integer type `place` is passed by reference to a parameter of integer type `param` of
/// another type: the same width (the 64-bit integer and `_OFFSET` types are one width), as the old compiler passes
/// the same bytes with a pointer cast (measured, `verification\v21_b_passing`, `v21_g_passing_places`: variables,
/// elements and members). A `_BIT` place is always a copy: its value is not of its own width.
fn same_storage(place: Ty, param: Ty, pointer_bytes: u32) -> bool {
    let bit = |t: Ty| matches!(t, Ty::Bit { .. });
    place.is_int()
        && param.is_int()
        && !bit(place)
        && !bit(param)
        && place.stored_bits(pointer_bytes) == param.stored_bits(pointer_bytes)
}

/// Whether a `_BIT` place is passed by reference to a `_BIT` parameter of another signedness: the same width, as
/// QB64pe after `fae85f8e1` compares a `_BIT` argument without `_UNSIGNED` (`qb64pe.bas` 12136; measured with it,
/// `verification\v67_c_signs`: a store of 6 through `_UNSIGNED _BIT * 3` leaves a `_BIT * 3` variable 6).
fn same_bits(place: Ty, param: Ty) -> bool {
    matches!((place, param), (Ty::Bit { width: a, .. }, Ty::Bit { width: b, .. }) if a == b)
}

/// What the old compiler compares between the element type of an array argument and of its parameter
/// (`qb64pe.bas` 12029; measured, `verification\v24_x135`–`x142`, `x160`, `x178`, `x179`): the size in bits or the
/// user type, whether it is a `_BIT` type, a string, a fixed-length string (and its length), a float. Not
/// `_UNSIGNED`, and not `_OFFSET` beside `_INTEGER64`.
#[derive(PartialEq, Eq)]
enum ArrayKind {
    Int(u32),
    Bit(u8),
    Float(u32),
    Str,
    FixedStr(u32),
    User(crate::TypeId),
    Enum(crate::EnumId),
    /// A list, a map or a shared record type: the same type (design D3 of `lists-and-maps` and of `ref-type`).
    Coll(Ty),
}

fn array_kind(t: Ty, pointer_bytes: u32) -> ArrayKind {
    match t {
        Ty::Bit { width, .. } => ArrayKind::Bit(width),
        Ty::F32 => ArrayKind::Float(32),
        Ty::F64 => ArrayKind::Float(64),
        Ty::F80 => ArrayKind::Float(256),
        Ty::Str => ArrayKind::Str,
        Ty::FixedStr(n) => ArrayKind::FixedStr(n),
        Ty::User(id) => ArrayKind::User(id),
        Ty::Enum(id) => ArrayKind::Enum(id),
        crate::collection_types!() | crate::ref_types!() => ArrayKind::Coll(t),
        Ty::I8 | Ty::U8 => ArrayKind::Int(8),
        Ty::I16 | Ty::U16 => ArrayKind::Int(16),
        Ty::I32 | Ty::U32 => ArrayKind::Int(32),
        Ty::I64 | Ty::U64 => ArrayKind::Int(64),
        // The stored width: 4 bytes on wasm, where an `_INTEGER64` array is not the same storage.
        Ty::Off | Ty::UOff => ArrayKind::Int(pointer_bytes * 8),
    }
}

/// The error for a fixed-length string's length that is 0 or negative once read in 32 bits.
pub(super) const FIXED_LEN_ERROR: &str =
    "a fixed-length string's length must be 1 to 2147483647 (it is read in 32 bits)";

/// The length n of `STRING * n` or `name$n` as the old compiler reads it: its low 32 bits as a signed integer
/// (measured, `verification\v21_c_fixed_len_*`: 4294967297 is 1); `None` when that is 0 or negative (0 is "Cannot
/// create a fixed string of length 0", a negative one fails the old compiler's C++ build).
pub(super) fn fixed_len(v: i128) -> Option<u32> {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        clippy::cast_sign_loss,
        reason = "the old compiler keeps the low 32 bits, read as signed: the truncation is the point"
    )]
    let n = v as u32 as i32;
    u32::try_from(n).ok().filter(|&n| n > 0)
}

/// A name `t$n`: its name in upper case and n (`None` when n is 0 or negative in 32 bits, or too long to read);
/// `None` for any other name.
pub(super) fn fixed_name(raw: &[u8]) -> Option<(String, Option<u32>)> {
    let end = name_end(raw);
    let digits = raw[end..].strip_prefix(b"$").filter(|d| !d.is_empty())?;
    let name = show_bytes(&raw[..end].to_ascii_uppercase());
    let value = literal::decimal(digits).and_then(|v| i128::try_from(v).ok());
    Some((name, value.and_then(fixed_len)))
}
