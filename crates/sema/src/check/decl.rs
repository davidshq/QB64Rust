//! Names and declarations: suffixes, reserved names, variables by scope, `DIM`, `STATIC`, `SHARED`, `OPTION`.

use super::places::{numeric_type, unsigned_of};
use super::proc::{FIXED_LEN_ERROR, fixed_len, fixed_name, suffix_fits};
use super::{Checker, Failed, R, Scope, split_unsigned};
use crate::consteval::Value;
use crate::literal::{self, NumLit};
use crate::{
    AllocMode, ArrayRef, Join, MemberId, Place, ProcId, ProcKind, Shape, Sizing, StmtKind, Storage, SymbolKind, Ty,
    Var, VarId,
};
use qb64rust_base::extensions::Feature;
use qb64rust_base::{Span, show_bytes, to_u32};
use qb64rust_builtins::{Kind, auto_constant, find_any, is_auto_include_name};
use qb64rust_syntax::SyntaxKind;
use qb64rust_syntax::ast;
use qb64rust_syntax::tree::{Element, Node, Tok};

/// The statement a declaration stands in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Declarer {
    Dim,
    Static,
    /// `COMMON`: a `DIM` whose arrays are only listed (`COMMON a()`).
    Common,
    /// `REDIM`: `mode` is [`AllocMode::Redim`], [`AllocMode::Preserve`] or [`AllocMode::Retain`].
    Redim {
        mode: AllocMode,
    },
}

/// Where an `AS` clause stands, for the error of one that names no type ([`Checker::no_type`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AsPlace {
    /// `DIM`, `REDIM`, `STATIC`, `COMMON`, and a `TYPE` member's built-in type.
    Decl,
    /// `SHARED` in a procedure.
    Shared,
    /// A parameter of a SUB or FUNCTION, of a library's too, and an array parameter.
    Param,
    /// `_DEFINE`.
    Define,
    /// A `REDIM` of a member array (`REDIM x.d(5) AS t`).
    MemberRedim,
}

/// How an `AS` clause names no type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NoType {
    /// A name that is no type word and no `TYPE`.
    Plain,
    /// A word that starts with `STRING` (`Stringfoobar`, `STRING2 * 2`).
    Glued,
    /// `* n` after a word other than `STRING` and `_BIT`.
    Sized,
    /// `_UNSIGNED` before a name that is no type word.
    Unsigned,
    /// `_UNSIGNED` before a name that is no type word, with `* n`.
    UnsignedSized,
}

impl Checker<'_> {
    // ---- names ----

    /// The one place where `name$n` is read as a procedure's name: where `name` names a procedure, `name$n` is that
    /// name with a `STRING * n` suffix (a FUNCTION `f$n`, design D6), never a variable, so the procedure's checks
    /// decide as for any other suffix. Measured: beside a SUB or a FUNCTION of another type, `x$n` is "Name already
    /// in use" as a value, an assignment or in `DIM` (`verification\v21_x50` to `x53`). Used for variable names
    /// ([`Self::split_var_name`]) and calls only; elsewhere `name$n` stays unsupported.
    pub(super) fn proc_fixed_name(&self, t: Tok) -> Option<(String, Ty)> {
        match fixed_name(&self.name_text(t)) {
            Some((name, Some(n))) if self.procs_by_name.contains_key(&name) => Some((name, Ty::FixedStr(n))),
            Some(_) | None => None,
        }
    }

    /// [`Self::split_name`] for the name of a scalar variable, which may also be `name$n`: a fixed-length string of n
    /// bytes, a variable other than `name$` (design D6; measured, `verification\v21_c_fixed_basics`; n read as
    /// [`fixed_len`]), or a procedure's name ([`Self::proc_fixed_name`]). A `t$n` parameter is found by
    /// [`Self::fixed_param_ref`] before this.
    pub(super) fn split_var_name(&mut self, t: Tok) -> R<(String, Option<Ty>)> {
        if let Some((name, ty)) = self.proc_fixed_name(t) {
            return Ok((name, Some(ty)));
        }
        match fixed_name(&self.name_text(t)) {
            Some((name, Some(n))) => {
                self.fixed_name_alone(t, &name)?;
                Ok((name, Some(Ty::FixedStr(n))))
            }
            Some((_, None)) => Err(self.error(t.span, FIXED_LEN_ERROR)),
            None => self.split_name(t),
        }
    }

    /// A name `x$n` where `x` might also name a constant, a member or a `STRING * n` parameter of the current
    /// procedure: none of that was measured. (A procedure's name is [`Self::proc_fixed_name`].)
    fn fixed_name_alone(&mut self, t: Tok, name: &str) -> R<()> {
        let param = self.cur.is_some_and(|p| {
            let params = &self.prog.proc(p).params;
            params
                .iter()
                .any(|v| self.param_len.contains_key(v) && self.prog.var(*v).name == name)
        });
        if param || self.visible_const(name).is_some() || name.contains('.') {
            let shown = show_bytes(self.text(t.span));
            let msg = format!("`{shown}` beside a constant or `STRING * n` parameter of its name, or with a `.`");
            return Err(self.unsupported(t.span, msg));
        }
        Ok(())
    }

    /// Splits `name<suffix>` and gives the suffix's type (`None` without a suffix): every suffix of
    /// [`literal::suffix_type`]; `name$n` is not supported yet here (a variable's name is read by
    /// [`Self::split_var_name`], a FUNCTION `f$n` called by [`Self::proc_fixed_name`]).
    pub(super) fn split_name(&mut self, t: Tok) -> R<(String, Option<Ty>)> {
        let text = self.name_text(t);
        let bytes = &text[..];
        let end = name_end(bytes);
        let (name, suffix) = bytes.split_at(end);
        let name = show_bytes(&name.to_ascii_uppercase());
        if suffix.is_empty() {
            return Ok((name, None));
        }
        match literal::suffix_type(suffix) {
            Some(Ok(ty)) => Ok((name, Some(ty))),
            // Measured: "Invalid symbol" for `` k`65 ``, "Cannot create a _BIT variable of size 0 bits" for `` k`0 ``
            // (`verification\v21_x14`, `x15`).
            Some(Err(msg)) => Err(self.error(t.span, msg)),
            None => {
                let what = if suffix.starts_with(b"$") {
                    "fixed-length strings".to_string()
                } else {
                    format!("the type suffix `{}`", show_bytes(suffix))
                };
                Err(self.unsupported(t.span, what))
            }
        }
    }

    /// Reserved names (design D3), measured for every keyword and built-in (`verification\v15_builtin_names.txt`,
    /// checked against this function by `crates\driver\tests\it\names.rs`):
    /// - a name starting with `_` is never a variable, parameter or procedure name (the old compiler: "Invalid
    ///   variable name", "Invalid name"), built-in or not;
    /// - a keyword, or a built-in written without a required suffix, is taken whatever suffix the name carries
    ///   (`len&`, `cls`); a built-in with its required suffix (`left$`) is taken, the bare name (`left`) is free;
    /// - `WIDTH` is the one built-in without a required suffix that is still free (`width = 5` makes a variable).
    ///
    /// With the other suffixes (`verification\v52_builtin_name_suffixes.txt`, design D6 of `m4-qb64pe-sources`,
    /// checked by the same test): a keyword or a built-in written without a required suffix is free with `$`
    /// (`key$`, `exp$`, `base$`), but for `DATA` and a name that a built-in takes with its `$` (`input$`, above),
    /// and taken with every other suffix (`exp%`); a name taken only with `$` is free with every other one (`chr%`).
    pub(super) fn reserved(&mut self, t: Tok, name: &str, suffix: Option<Ty>) -> R<()> {
        // QB64pe's file included after the last line names its own variables and procedures with a leading `_`
        // (design D7 of `m3-network-embed`).
        if self.in_after_last_line(t.span) {
            return Ok(());
        }
        // A name of a procedure of the file included after the last line (`_IKW_EncodeURL$`, the helper
        // `_WhatIsMyIP$`): the program can neither declare nor use it (measured, `verification\v44_x47`–`x50`:
        // "Invalid variable name", "Invalid name"). A constant of the first file is a reserved name like any other
        // with a leading underscore (measured, `verification\v26_x115`–`x117`: `CONST _TRUE = 1` is "Invalid
        // name", `DIM _TRUE` "Invalid variable name"); its uses are resolved before this (`auto.rs`).
        if is_auto_include_name(name.as_bytes()) && auto_constant(name.as_bytes()).is_none() {
            let shown = show_bytes(self.text(t.span));
            let msg = format!("`{shown}` is a name of QB64pe's auto-included file, reserved");
            return Err(self.error(t.span, msg));
        }
        self.long_dotted_name(t, name)?;
        self.enum_name_taken(t, name)?;
        // `validname` (`qb64pe.bas` 28271–28274) refuses a single leading `_` only: `__name$` is a parameter of
        // `qb64pe.bas` itself.
        if name.starts_with('_') && !name.starts_with("__") {
            let msg = format!(
                "names starting with `_` are reserved: `{}`",
                show_bytes(self.text(t.span))
            );
            return Err(self.error(t.span, msg));
        }
        // `LIST` passes the keyword check only where `COLLECTIONS` makes it a name; its built-in is QB64pe's stub.
        let word_taken = self.keyword_at(name, t.span)
            || (name != "WIDTH" && name != "LIST" && find_any(name.as_bytes()).any(|b| b.musthave.is_none()));
        let with_dollar_taken = suffix == Some(Ty::Str) && find_any(name.as_bytes()).any(|b| b.musthave == Some("$"));
        if with_dollar_taken || (word_taken && (suffix != Some(Ty::Str) || name == "DATA")) {
            Err(self.in_use(t))
        } else {
            Ok(())
        }
    }

    /// `validname` (`qb64pe.bas` 28256–28265) refuses a name of more than 40 characters, its dots counted: a dotted
    /// name whose parts each pass the line formatter's limit can still be too long (measured, `verification\v66_e13`
    /// a variable, "Invalid variable name"; `e17` a `CONST` and `e18` a SUB, "Invalid name", where `c.k` and `a.b`
    /// are accepted, `v66_c02`, `v55_x61`). A name without a dot, or with a part that is too long, is refused
    /// before, as a word ([`Self::long_words`]).
    fn long_dotted_name(&mut self, t: Tok, name: &str) -> R<()> {
        let words_fit = name.split('.').all(|w| w.trim_end_matches('_').len() <= 40);
        if name.len() > 40 && name.contains('.') && words_fit {
            let shown = show_bytes(self.text(t.span));
            let msg = format!(
                "`{shown}` is a name of {} characters; a name may have at most 40",
                name.len()
            );
            return Err(self.error(t.span, msg));
        }
        Ok(())
    }

    /// The old compiler's limit on a word of code, below `node`: its line formatter refuses a word of more than 40
    /// characters, whatever it names ("Identifier longer than 40 character limit", `qb64pe.bas` 25318; measured,
    /// `verification\v66_e01`–`e18`). A word is a run of letters, digits and `_` (each part of a dotted name is
    /// one), counted without its suffix and its trailing `_`. Comments, strings, `DATA` and metacommand lines are
    /// not code, and neither is a `$IF` branch not taken (`e12`, `e14`). Checked on every tree before the passes,
    /// and not by the parser, so that the statement is still checked: the name is no malformed statement.
    pub(super) fn long_words(&mut self, node: Node) {
        for child in node.children() {
            match child {
                Element::Node(n) if matches!(n.kind(), SyntaxKind::MetaStmt | SyntaxKind::InactiveCode) => {}
                Element::Node(n) => self.long_words(n),
                Element::Token(t) if t.kind == SyntaxKind::Ident => {
                    let word = self.text(t.span);
                    let mut start = t.span.start;
                    let mut long = Vec::new();
                    for part in word[..name_end(word)].split(|&b| b == b'.') {
                        let len = part.len() - part.iter().rev().take_while(|&&b| b == b'_').count();
                        let end = start + to_u32(part.len());
                        if len > 40 {
                            long.push((Span::new(t.span.file, start, end), show_bytes(part), len));
                        }
                        start = end + 1;
                    }
                    for (span, shown, len) in long {
                        let msg = format!("`{shown}` is a name of {len} characters; a name may have at most 40");
                        self.diags.error(span, msg);
                    }
                }
                Element::Token(_) => {}
            }
        }
    }

    /// Whether a procedure of the module being checked may have the name `name` (in capitals, no suffix) of a
    /// built-in: the module exports it, and the name has no `_` first (spec `language/modules`, "A module's
    /// procedure with a built-in's name"; user, 2026-12-09).
    pub(super) fn module_builtin_name(&self, name: &str) -> bool {
        !name.starts_with('_') && self.namespaces.module_exports(name) && find_any(name.as_bytes()).next().is_some()
    }

    /// Reserved names for a procedure, measured for every keyword and built-in (`verification\v19_proc_names.txt`,
    /// checked against this function by `crates\driver\tests\it\names.rs`): as for variables, a name starting with
    /// `_` and a keyword are taken; otherwise only a built-in **of the same kind** without a required suffix takes
    /// the name. A SUB may be named like a built-in function (`SUB loc`, `SUB abs`), a FUNCTION like a built-in
    /// statement (`FUNCTION beep`, `FUNCTION width`), and both like a built-in that needs `$` (`SUB left`).
    /// Measured for a SUB without a suffix and a FUNCTION without one and with `&`; other FUNCTION suffixes on
    /// a built-in function's name are "not supported yet".
    pub(super) fn reserved_proc(&mut self, t: Tok, name: &str, suffix: Option<Ty>, function: bool) -> R<()> {
        // The old compiler's `regid` (`qb64pe.bas` 25881–25896): a procedure's name, without its suffix, clashes with
        // a reserved word whatever the suffix, and with a built-in of its kind unless the built-in must have `$` and
        // the procedure's name has none ("Name already in use"; measured, `verification\v52_x28`, `v55_x47`–`x49`,
        // `x51`: `FUNCTION exp$`, `len$`, `abs%`, `timer#`; `chr&` is free).
        let in_use = |c: &mut Self| {
            let shown = show_bytes(c.text(t.span));
            c.error(
                t.span,
                format!("`{shown}`: a procedure may not have the name of a keyword or a built-in"),
            )
        };
        // A procedure a module exports may have a built-in's name, one without `_`: it is called only as `Text.Left$`,
        // and in the module the name stays the built-in (spec `language/modules`, "A module's procedure with a
        // built-in's name"; user, 2026-12-09).
        if self.module_builtin_name(name) {
            return Ok(());
        }
        let keyword = self.keyword_at(name, t.span);
        if keyword && !name.starts_with('_') && !matches!(suffix, None | Some(Ty::I32)) {
            return Err(in_use(self));
        }
        if name.starts_with('_') || keyword {
            return self.reserved(t, name, suffix);
        }
        self.long_dotted_name(t, name)?;
        self.enum_name_taken(t, name)?;
        let kind = if function { Kind::Function } else { Kind::Sub };
        let clash = |b: &qb64rust_builtins::Builtin| b.musthave != Some("$") || suffix == Some(Ty::Str);
        // `LIST` reaches here only where `COLLECTIONS` makes it a name; its built-in is QB64pe's stub.
        if name != "LIST" && find_any(name.as_bytes()).filter(|b| b.kind == kind).any(clash) {
            return Err(in_use(self));
        }
        Ok(())
    }

    /// The type named by an `AS` clause: a numeric type, `STRING`, or a user type. As measured
    /// (`verification\v21_a_decls`, `v21_x01`–`x08`): `_UNSIGNED` before an integer type, `_OFFSET` or `_BIT`, and
    /// ignored before `STRING`; `_BIT * n` with n a number from 1 to 64; `STRING * n` with n a number or (where
    /// `consts`) a constant's name, read as [`fixed_len`] says (`v21_c_fixed_basics`, `v21_x31`–`x34`).
    pub(super) fn type_of(&mut self, a: ast::AsClause) -> R<Ty> {
        self.type_of_in(a, true, AsPlace::Decl)
    }

    /// [`Self::type_of`] in another place.
    pub(super) fn type_of_at(&mut self, a: ast::AsClause, place: AsPlace) -> R<Ty> {
        self.type_of_in(a, true, place)
    }

    /// [`Self::type_of`]; `consts` false where no constant is known yet (a `TYPE` member, read in pass 1). `place`
    /// says which error a name that is no type gives ([`Self::no_type`]).
    pub(super) fn type_of_in(&mut self, a: ast::AsClause, consts: bool, place: AsPlace) -> R<Ty> {
        let span = a.node().span();
        if let Some(c) = a.coll_type() {
            if matches!(place, AsPlace::Define | AsPlace::MemberRedim) {
                return Err(self.error(span, "a list or map type cannot stand here"));
            }
            return self.coll_type_of(c, consts);
        }
        let toks: Vec<Tok> = a.type_words().collect();
        self.type_of_words(span, &toks, a.size(), consts, place)
    }

    /// The type of a list or map type clause (design D3 and D4 of `lists-and-maps`): its item type and a map's
    /// key type, each checked, then interned, so one item type gives one id.
    pub(super) fn coll_type_of(&mut self, c: ast::CollType, consts: bool) -> R<Ty> {
        let span = c.node().span();
        let item_part = self.need(c.item(), span)?;
        let item = self.coll_part_type(item_part, consts)?;
        let item_span = item_part.node().span();
        match item {
            // Spec `language/collections`, "What may be an item".
            Ty::FixedStr(_) => {
                return Err(self.error(item_span, "an item cannot be a `STRING * n`; use `STRING`"));
            }
            Ty::Bit { .. } => return Err(self.error(item_span, "an item cannot be a `_BIT`")),
            crate::numeric_value_types!()
            | Ty::Str
            | Ty::User(_)
            | Ty::Enum(_)
            | crate::collection_types!()
            | crate::ref_types!() => {}
        }
        if !c.is_map() {
            return Ok(Ty::List(self.intern_list(item)));
        }
        let key_part = self.need(c.key(), span)?;
        let key = self.coll_part_type(key_part, consts)?;
        let key_ok = match key {
            Ty::Str | Ty::Enum(_) => true,
            Ty::Bit { .. } | Ty::FixedStr(_) | Ty::User(_) | crate::collection_types!() | crate::ref_types!() => false,
            t @ crate::numeric_value_types!() => t.is_int(),
        };
        if !key_ok {
            // Spec `language/collections`, "What may be a key".
            let shown = self.prog.type_name(key);
            let msg = format!("a map's key is a `STRING`, an integer type or an enum, not `{shown}`");
            return Err(self.error(key_part.node().span(), msg));
        }
        Ok(Ty::Map(self.intern_map(key, item)))
    }

    /// The type of a key's or an item's part of a list or map type: a nested one, or type words.
    fn coll_part_type(&mut self, p: ast::CollPart, consts: bool) -> R<Ty> {
        if let Some(c) = p.coll_type() {
            return self.coll_type_of(c, consts);
        }
        let toks: Vec<Tok> = p.type_words().collect();
        self.type_of_words(p.node().span(), &toks, p.size(), consts, AsPlace::Decl)
    }

    /// The id of the list type of `item`, made if it is new.
    pub(super) fn intern_list(&mut self, item: Ty) -> crate::ListId {
        let i = match self.prog.lists.iter().position(|&t| t == item) {
            Some(i) => i,
            None => {
                self.prog.lists.push(item);
                self.prog.lists.len() - 1
            }
        };
        crate::ListId(to_u32(i))
    }

    /// The id of the map type of `key` and `item`, made if it is new.
    fn intern_map(&mut self, key: Ty, item: Ty) -> crate::MapId {
        let i = match self.prog.maps.iter().position(|&t| t == (key, item)) {
            Some(i) => i,
            None => {
                self.prog.maps.push((key, item));
                self.prog.maps.len() - 1
            }
        };
        crate::MapId(to_u32(i))
    }

    /// [`Self::type_of_in`] for the type words `toks` and the size after `*`, over `span`.
    fn type_of_words(&mut self, span: Span, toks: &[Tok], size: Option<Tok>, consts: bool, place: AsPlace) -> R<Ty> {
        let words: Vec<String> = toks.iter().map(|&t| self.word(t)).collect();
        if let Some(msg) = self.coll_words_error(span, &words) {
            return Err(self.error(span, msg));
        }
        let (unsigned, rest) = split_unsigned(&words);
        let text = rest.join(" ");
        if unsigned && text.is_empty() {
            // Measured: "Unknown type" (`v21_x08_unsigned_alone`).
            return Err(self.error(span, "`_UNSIGNED` needs a type after it"));
        }
        // A word that starts with `STRING` and is not `STRING`, also after `_UNSIGNED` (`dim2`, `qb64pe.bas` 17879;
        // measured, `verification\v51_x83`), unless a `TYPE` of the program has that name: the old compiler looks
        // the user types up first (`dim2` 17860, `typname2typ` `type.bas` 559), so `TYPE StringList` is a type.
        if rest.first().is_some_and(|w| w.len() > 6 && w.starts_with("STRING"))
            && self.user_type_of(&text).is_none()
            && self.enum_named(&text).is_none()
            && !self.types_failed.contains(&text)
        {
            return Err(self.no_type(span, &words, place, NoType::Glued));
        }
        if let Some(size) = size {
            return match text.as_str() {
                "_BIT" => {
                    let width = self.bit_width(size)?;
                    Ok(Ty::Bit {
                        width,
                        signed: !unsigned,
                    })
                }
                // Measured: `_UNSIGNED STRING * n` is a `STRING * n` (`v21_c_fixed_basics`).
                "STRING" => Ok(Ty::FixedStr(self.fixed_len_of(size, consts)?)),
                _ if !unsigned => Err(self.no_type(span, &words, place, NoType::Sized)),
                _ => Err(self.no_type(span, &words, place, NoType::UnsignedSized)),
            };
        }
        if text == "STRING" {
            // Measured: `_UNSIGNED STRING` is a `STRING` (`v21_a_decls`).
            return Ok(Ty::Str);
        }
        if let Some(t) = numeric_type(&text) {
            if !unsigned {
                return Ok(t);
            }
            return match unsigned_of(t) {
                Some(u) => Ok(u),
                // Measured: "Type cannot be _UNSIGNED" (`v21_x07_unsigned_single`).
                None => Err(self.error(span, format!("`{text}` cannot be `_UNSIGNED`"))),
            };
        }
        // A shared record type, `OR NOTHING` after it or not (spec `language/shared-records`).
        if let Some(t) = self.ref_type_of(span, rest, toks) {
            let t = t?;
            if unsigned {
                return Err(self.error(span, format!("`{text}` cannot be `_UNSIGNED`")));
            }
            if place == AsPlace::Define {
                return Err(self.error(span, "a shared record type cannot stand in `_DEFINE`"));
            }
            return Ok(t);
        }
        if let Some(id) = self.enum_named(&text) {
            // An enum (spec `language/enums`, "The enum is a type").
            if unsigned {
                let name = self.prog.enum_of(id).name.clone();
                return Err(self.error(span, format!("the enum `{name}` cannot be `_UNSIGNED`")));
            }
            self.enum_type_reference(toks);
            return Ok(Ty::Enum(id));
        }
        if let Some(t) = self.user_type_of(&text) {
            if unsigned {
                // Measured: "Type cannot be _UNSIGNED" (`v21_x46_unsigned_user_type`).
                return Err(self.error(span, format!("`{text}` cannot be `_UNSIGNED`")));
            }
            self.type_reference(toks, t);
            return Ok(t);
        }
        // A `TYPE` block that was not entered (an error or a mark) may define it.
        if self.types_failed.contains(&text) {
            let msg = format!("the type `{}`", words.join(" "));
            return Err(self.unsupported(span, msg));
        }
        let kind = if unsigned { NoType::Unsigned } else { NoType::Plain };
        Err(self.no_type(span, &words, place, kind))
    }

    /// The error of an `AS` clause whose words start as a list's or a map's type but that the parser did not read
    /// as one (design D2 of `lists-and-maps`): `LIST OF` or `MAP OF` in a file with `COLLECTIONS` off, or `LIST`
    /// or `MAP` with no `OF` after it where the feature is on. No `TYPE` has a name of two words, so these words
    /// name no type of the program.
    fn coll_words_error(&self, span: Span, words: &[String]) -> Option<String> {
        let first = words.first().filter(|w| *w == "LIST" || *w == "MAP")?;
        let second = words.get(1)?;
        let on = self.file_extensions(span.file).is_on(Feature::Collections);
        let form = if first == "LIST" {
            "LIST OF type"
        } else {
            "MAP OF keytype TO type"
        };
        if !on && second == "OF" {
            Some(format!(
                "`{first} OF` is a type of the extension `COLLECTIONS`: turn it on with `$EXTENSIONS:COLLECTIONS`"
            ))
        } else if on && second != "OF" {
            Some(format!("expected `OF` after `{first}`: the type is written `{form}`"))
        } else {
            None
        }
    }

    /// The error of an `AS` clause that names no type, by where it stands, as measured
    /// (`verification\v51_x60`–`x89`, upstream `types/*_bad_typename_*`): a form not measured in a place stays
    /// "not supported yet". The old compiler's type reader (`typname2typ`, QB64pe `source\utilities\type.bas`
    /// 559) compares whole words, so no word near a type's is one (`_BYTEF`, `BYTE` without its underscore).
    fn no_type(&mut self, span: Span, words: &[String], place: AsPlace, kind: NoType) -> Failed {
        let shown = words.join(" ");
        let msg = match (place, kind) {
            // "Unknown type" (`x60`, `x62`, `x64`, `x72`, `x80`, `x85`, `x86`, `x88`, `v24_x232`).
            (AsPlace::Decl, NoType::Plain) => format!("no type is named `{shown}`"),
            // "Expected STRING * number/constant", with or without `* n` and `_UNSIGNED` (`x67`, `x70`, `x83`).
            (AsPlace::Decl, NoType::Glued) => {
                format!("`{shown}` is no type: a fixed-length string is written `STRING * n`")
            }
            // "Unknown type" (`x65`, `x66`, `x76`–`x78`).
            (AsPlace::Decl, NoType::Sized) => format!("only `STRING` and `_BIT` take `* n`, not `{shown}`"),
            // "Type cannot be _UNSIGNED" (`x68`, `x71`, `x84` with `* n`), as for a float.
            (AsPlace::Decl, NoType::Unsigned | NoType::UnsignedSized) => {
                let text = split_unsigned(words).1.join(" ");
                format!("`{text}` cannot be `_UNSIGNED`")
            }
            // "Cannot convert type (_BYTEF) to symbol" (`x61`, and `x82` for `_DEFINE`), also after `_UNSIGNED`
            // ("Cannot convert type (_UNSIGNED NOSUCH) to symbol", `verification\v66_c09`, `c11`).
            (AsPlace::Shared, NoType::Plain | NoType::Unsigned) => {
                format!("the type `{shown}` of a `SHARED` name is no type")
            }
            (AsPlace::Define, NoType::Plain | NoType::Unsigned) => {
                format!("the type `{shown}` of `_DEFINE` is no type")
            }
            // "Illegal SUB/FUNCTION parameter", also of a library procedure and an array parameter (`x63`, `x69`,
            // `x74`, `x87`, `x89`), and after `_UNSIGNED` (`verification\v66_c10`).
            (AsPlace::Param, NoType::Plain | NoType::Glued | NoType::Unsigned) => {
                format!("the type `{shown}` of a parameter is no type")
            }
            // "Undefined type", of a `_DYNAMIC` member array and of a fixed one (`verification\v66_c08`, `v75_a1`).
            (AsPlace::MemberRedim, NoType::Plain) => {
                format!("the type `{shown}` of a member array's `REDIM` is no type")
            }
            _ => {
                let msg = format!("the type `{shown}`");
                return self.unsupported(span, msg);
            }
        };
        self.error(span, msg)
    }

    /// The n of `_BIT * n`: a number from 1 to 64 (measured: 0 and 65 are errors, a constant's name "Number expected
    /// after *", `v21_x01`–`x04`).
    fn bit_width(&mut self, size: Tok) -> R<u8> {
        let width = literal::decimal(self.text(size.span)).map(u8::try_from);
        match width {
            Some(Ok(w @ 1..=64)) => Ok(w),
            Some(_) => Err(self.error(size.span, "a `_BIT` type takes 1 to 64 bits")),
            None => Err(self.error(size.span, "a number of bits is expected after `_BIT *`")),
        }
    }

    /// The n of `STRING * n` (design D6): a number, or where `consts` the name of an integer constant, read as
    /// [`fixed_len`] says. Measured (`v21_x31`–`x34`): 0, an expression, a float and a negative number are errors.
    /// A constant's name where none is known yet, or of a float or string constant, is not supported yet.
    pub(super) fn fixed_len_of(&mut self, size: Tok, consts: bool) -> R<u32> {
        let shown = show_bytes(self.text(size.span));
        if size.kind == SyntaxKind::Ident {
            let (name, suffix) = self.split_name(size)?;
            if consts {
                self.auto_const_use(&name, size.span)?;
                // An OpenGL constant is a length outside a `TYPE` (measured, `verification\v59_x53`; a member's is
                // "Invalid number/constant after STRING * type", `x54`, where `consts` is false).
                self.gl_constant_named(&name);
            }
            // Measured (design D11 of `m4-memory-records`): a string constant and a name that is no constant (a
            // variable, a name never assigned) are "Number/Constant expected after *" (`verification\v51_x75`,
            // `v56_x15`–`x17`); a float constant is rounded half to even, as `qbr` rounds (`v56_x14`, `x18`, `x29`).
            let not_constant = |c: &mut Self| {
                let msg = format!("the length of a `STRING * n` must be a number or a numeric constant: `{shown}`");
                c.error(size.span, msg)
            };
            // A constant of an enum is no number here (spec `language/enums`, "A value of another type is refused").
            if consts
                && let Some(c) = self.visible_const(&name)
                && let Ty::Enum(e) = self.prog.constant(c).ty
            {
                return Err(self.enum_in_constant(e, &shown, size.span));
            }
            let found = match (consts, suffix, self.visible_const(&name)) {
                (true, None, Some(c)) => match &self.prog.constant(c).value {
                    Value::Int(v) => Some((c, *v)),
                    v @ Value::Float(..) => crate::consteval::as_i64(v).ok().map(|n| (c, n)),
                    Value::Str(_) => return Err(not_constant(self)),
                    Value::UInt(_) => None,
                },
                (true, Some(_), Some(c)) if matches!(self.prog.constant(c).value, Value::Str(_)) => {
                    return Err(not_constant(self));
                }
                // A `CONST` of the name elsewhere may be one this compiler did not take.
                (true, None, None) if !self.const_names.iter().any(|(n, _)| *n == name) => {
                    return Err(not_constant(self));
                }
                _ => None,
            };
            let Some((c, v)) = found else {
                let msg = format!("this name as the length of a `STRING * n`: `{shown}`");
                return Err(self.unsupported(size.span, msg));
            };
            self.stmt.names.push((SymbolKind::Const(c), size.span));
            return match fixed_len(i128::from(v)) {
                Some(n) => Ok(n),
                None => Err(self.error(size.span, FIXED_LEN_ERROR)),
            };
        }
        if let Some(n) = self.next_in_base(size.span) {
            return match n {
                Ok(n) => fixed_len(n).ok_or_else(|| self.error(size.span, FIXED_LEN_ERROR)),
                Err(e) => Err(self.literal_error(e, size.span)),
            };
        }
        match literal::number(self.text(size.span), false) {
            Ok(NumLit::Int { value, .. }) => match fixed_len(i128::from(value)) {
                Some(n) => Ok(n),
                None => Err(self.error(size.span, FIXED_LEN_ERROR)),
            },
            // Measured: "Number/Constant expected after *" (`verification\v21_x33_fixed_len_float`).
            Ok(NumLit::Float { .. }) => {
                Err(self.error(size.span, "a fixed-length string's length must be a whole number"))
            }
            Err(_) => Err(self.error(size.span, FIXED_LEN_ERROR)),
        }
    }

    // ---- default types ----

    /// The type of a name written without a suffix or an `AS` clause, here in the file: SINGLE, or what a `DEFxxx`
    /// or `_DEFINE` above this line set for its first letter (design D2). A name that starts with an underscore
    /// has an entry of its own.
    pub(super) fn default_ty(&self, name: &str) -> Ty {
        self.at.defaults[letter_slot(name.as_bytes().first().copied().unwrap_or(b'_'))]
    }

    /// The type of a declared name written without a suffix or an `AS` clause: the default one, with an error where
    /// the edition `next` asks each declaration for its type (spec `compiler/editions`, "Forms the next edition
    /// leaves out").
    pub(super) fn untyped(&mut self, t: Tok, name: &str) -> Ty {
        let shown = show_bytes(self.text(t.span));
        let msg = format!("`{shown}` has no type: write one after it with `AS`, such as `AS LONG`");
        self.old_form(t.span, &msg);
        self.default_ty(name)
    }

    /// `DEFINT a-z, x` (and `DEFLNG`, `DEFSNG`, `DEFDBL`, `DEFSTR`) and `_DEFINE a-z, x AS type`: from this line
    /// of the file on, whether or not the statement runs, a name beginning with one of the letters and written
    /// without a suffix or `AS` clause has this type. Measured (`verification\v24_a_*`, `v24_x01`–`x37`): a range
    /// may be written backwards; `_` is a letter of its own, after Z; the statement inside a block or a procedure
    /// goes on applying below it.
    pub(super) fn def_type(&mut self, stmt: ast::DefTypeStmt) -> R<()> {
        let span = stmt.node().span();
        let keyword = self.need(stmt.keyword(), span)?;
        let word = self.word(keyword);
        self.old_form(
            keyword.span,
            &format!("`{word}` gives a type by the first letter: write each declaration's type with `AS` instead"),
        );
        let ty = match word.as_str() {
            "DEFINT" => Ty::I16,
            "DEFLNG" => Ty::I32,
            "DEFSNG" => Ty::F32,
            "DEFDBL" => Ty::F64,
            "DEFSTR" => Ty::Str,
            _ => {
                let a = self.need(stmt.as_clause(), span)?;
                self.default_type_of(a)?
            }
        };
        let mut ranges = Vec::new();
        for range in stmt.ranges() {
            let (first, last) = self.need(range.letters(), range.node().span())?;
            let (a, b) = (
                letter_slot(self.text(first.span)[0]),
                letter_slot(self.text(last.span)[0]),
            );
            ranges.push((a.min(b), a.max(b)));
        }
        for (a, b) in ranges {
            self.at.defaults[a..=b].fill(ty);
        }
        Ok(())
    }

    /// The type of `_DEFINE … AS type`: any type a variable may have by a suffix. Measured: `STRING * n`, `_BIT`
    /// and `_BIT * n` are taken (`verification\v24_x01`–`x04`); a user type and `_UNSIGNED STRING` are "Cannot
    /// convert type (…) to symbol" (`v24_x05`, `x08`), though `DIM` takes `_UNSIGNED STRING`.
    fn default_type_of(&mut self, a: ast::AsClause) -> R<Ty> {
        let span = a.node().span();
        let words = self.as_words(a);
        if words == ["_UNSIGNED", "STRING"] {
            return Err(self.error(span, "a default type cannot be `_UNSIGNED STRING`"));
        }
        let ty = self.type_of_in(a, false, AsPlace::Define)?;
        if let Ty::User(_) = ty {
            return Err(self.error(span, "a default type cannot be a `TYPE`"));
        }
        Ok(ty)
    }

    pub(super) fn new_var(&mut self, name: String, ty: Ty, storage: Storage) -> VarId {
        let id = VarId(to_u32(self.prog.vars.len()));
        self.prog.vars.push(Var {
            conventional: false,
            instance: 0,
            implicit: false,
            name,
            ty,
            storage,
            shape: Shape::Scalar,
            sizing: Sizing::Old,
        });
        id
    }

    /// The storage of a procedure's own variable or array: per call, or for the program in a procedure with
    /// `STATIC` after its header, down to its first `STATIC` statement (measured, `verification\v24_g_local`,
    /// `v24_f_implicit_sub`, `v24_x279`; slice `s56_proc_arrays`).
    pub(super) fn local_storage(&self, p: ProcId) -> Storage {
        if self.at.static_scope {
            Storage::Static(p)
        } else {
            Storage::Local(p)
        }
    }

    pub(super) fn scope(&mut self) -> &mut Scope {
        if self.cur.is_some() {
            &mut self.local
        } else {
            &mut self.main
        }
    }

    /// The variable a name refers to at this point of the program, if it exists (as [`Self::variable`] finds it,
    /// without creating one).
    pub(super) fn lookup_var(&mut self, name: String, suffix: Option<Ty>) -> Option<VarId> {
        let key = self.var_key(name, suffix);
        self.find_var(&key)
    }

    /// A name's variable key: the name and the type it means here (its suffix, or the type a `DIM … AS` gave the
    /// plain name, or the default type of its first letter at this line). In a procedure a variable of its
    /// own (a parameter, a local one) of the name and the default type comes before a main-module `DIM SHARED … AS`
    /// of the name; where a `DEFxxx` in the body has changed the default, the name means the shared variable
    /// (measured, `verification\v24_a_param_shared`).
    ///
    /// `name$` where no variable of the name and `$` exists means the `STRING * n` variable of the name, if the
    /// plain name means one (design D7 of `m4-qb64pe-sources`; measured, `verification\v52_x39`, `x43`, `x44`).
    pub(super) fn var_key(&mut self, name: String, suffix: Option<Ty>) -> (String, Ty) {
        let ty = match suffix {
            Some(Ty::Str) if self.find_var(&(name.clone(), Ty::Str)).is_none() => {
                match self.var_key(name.clone(), None) {
                    (n, t @ Ty::FixedStr(_)) => return (n, t),
                    _ => Ty::Str,
                }
            }
            Some(t) => t,
            None => {
                let in_proc = self.cur.is_some();
                let default = self.default_ty(&name);
                let plain = self.scope().plain.get(&name).copied();
                let key = (name, default);
                // A main-module variable bound by `SHARED x!` is in `local.vars` too and does not count.
                let own = in_proc
                    && self
                        .local
                        .vars
                        .get(&key)
                        .is_some_and(|&v| self.prog.var(v).storage != Storage::Main);
                let shared = (in_proc && !own)
                    .then(|| self.dim_shared_plain.get(&key.0).copied())
                    .flatten();
                return (key.0, plain.or(shared).unwrap_or(default));
            }
        };
        (name, ty)
    }

    /// Whether a declaration with `AS` gave the plain name a type here, as a variable or as an array.
    fn has_plain_type(&mut self, name: &str) -> bool {
        self.scope().plain.contains_key(name) || self.array_plain_ty(name).is_some()
    }

    /// Whether a scalar variable of `name`, of any type, is visible here: one of the scope (a parameter, a local,
    /// a name bound by `SHARED`, an open loop's counter), or in a procedure a main-module `DIM SHARED` one.
    pub(super) fn name_is_a_variable(&mut self, name: &str) -> bool {
        let in_proc = self.cur.is_some();
        let scope = self.scope();
        if scope.plain.contains_key(name) || scope.vars.keys().any(|(n, _)| n == name) {
            return true;
        }
        in_proc
            && (self.dim_shared_plain.contains_key(name)
                || self
                    .main
                    .vars
                    .iter()
                    .any(|((n, _), v)| n == name && self.dim_shared.contains(v)))
    }

    /// The variable of `key` in the current scope, or in a procedure a main-module `DIM SHARED` one.
    fn find_var(&mut self, key: &(String, Ty)) -> Option<VarId> {
        self.scope().vars.get(key).copied().or_else(|| {
            let main = self.main.vars.get(key).copied();
            main.filter(|v| self.cur.is_some() && self.dim_shared.contains(v))
        })
    }

    /// The variable a name (not a procedure's) refers to at this point of the program, created on first use. In
    /// a procedure: its own variables (parameters, `STATIC`, `SHARED`, `DIM`, implicit), then the main module's
    /// `DIM SHARED` variables declared earlier in the file, else a new local.
    pub(super) fn variable(&mut self, t: Tok, name: String, suffix: Option<Ty>) -> R<VarId> {
        let key = self.var_key(name, suffix);
        let ty = key.1;
        let storage = match self.cur {
            Some(p) => self.local_storage(p),
            None => Storage::Main,
        };
        let found = self.find_var(&key);
        let id = match found {
            Some(id) => id,
            None => {
                // Beside an array typed by `DIM … AS` the plain scalar is a variable of its own, of the default type
                // (measured, `verification\v48_a_scalar_array`, `v30_x67`, `v18_d_index_none`).
                self.used_after_block(t, &key.0)?;
                self.reserved(t, &key.0, suffix)?;
                self.result_head(t, &key.0)?;
                if self.settings.explicit {
                    // A `CONST` of the name was refused: its error explains this use.
                    if self.refused_const(&key.0) {
                        return Err(self.quiet_failure());
                    }
                    return Err(self.undeclared(t, ty));
                }
                let id = self.new_var(key.0.clone(), ty, storage);
                self.prog.vars[id.0 as usize].implicit = true;
                self.scope().vars.insert(key, id);
                id
            }
        };
        let (name, storage) = (self.prog.var(id).name.clone(), self.prog.var(id).storage);
        self.note_var_name(&name, storage, t);
        self.stmt.names.push((SymbolKind::Var(id), t.span));
        Ok(id)
    }

    /// The error for a new dotted variable whose name before the first dot is a FUNCTION's with a record, list or
    /// map result (`Origin.x`, `Pair.Count` outside the FUNCTION): spec `language/collections`, "An operation is
    /// used on a place". Such a FUNCTION is new with `COLLECTIONS`, so no older program has the name.
    fn result_head(&mut self, t: Tok, name: &str) -> R<()> {
        let Some(head) = name.split_once('.').map(|(h, _)| h) else {
            return Ok(());
        };
        let Some(&p) = self.procs_by_name.get(head) else {
            return Ok(());
        };
        if !matches!(
            self.prog.proc(p).kind,
            ProcKind::Function(Ty::User(_) | crate::collection_types!())
        ) {
            return Ok(());
        }
        let shown = show_bytes(self.text(t.span));
        let head = shown.split('.').next().unwrap_or_default().trim_end();
        let msg = format!(
            "`{shown}`: `{head}` is a FUNCTION whose result is taken whole: store it in a variable first (`x = {head}`)"
        );
        Err(self.error(t.span, msg))
    }

    /// An assignment target: a variable, or inside `FUNCTION f` the name `f` (with or without its suffix), which
    /// is the function's result.
    pub(super) fn target(&mut self, t: Tok) -> R<VarId> {
        let (name, suffix) = self.split_var_name(t)?;
        if let Some(&first) = self.procs_by_name.get(&name) {
            // Inside the FUNCTION of a SUB and FUNCTION pair (`v70_a2`), its name is its result.
            let p = match self.proc_twins.get(&name) {
                Some(&twin) if self.cur == Some(twin) => twin,
                _ => first,
            };
            let proc = self.prog.proc(p);
            if let (Some(cur), ProcKind::Function(ty)) = (self.cur, proc.kind)
                && cur == p
                && suffix.is_none_or(|s| suffix_fits(s, ty))
            {
                if self.multi_results.contains_key(&p) {
                    // Spec `language/procedures`, "The results of a FUNCTION are its variables".
                    let shown = show_bytes(self.text(t.span));
                    let msg =
                        format!("`{shown}` has several results: assign to their names, or give them all with `RETURN`");
                    return Err(self.error(t.span, msg));
                }
                let v = proc.result.expect("a FUNCTION has a result variable");
                self.stmt.names.push((SymbolKind::Var(v), t.span));
                return Ok(v);
            }
            if proc.external.is_some() {
                // Measured: "Incorrect number of arguments passed to function" (`verification\v37_x41`).
                let msg = format!(
                    "cannot assign to the library procedure `{}`",
                    show_bytes(self.text(t.span))
                );
                return Err(self.error(t.span, msg));
            }
            return Err(self.in_use(t));
        }
        if self.visible_const(&name).is_some() || auto_constant(name.as_bytes()).is_some() {
            // Measured: "Expected variable =, look for conflict with a CONST name"; the same for a constant of the
            // auto-included file, named before or not (`verification\v26_x118`).
            let shown = show_bytes(self.text(t.span));
            return Err(self.error(t.span, format!("cannot assign to the constant `{shown}`")));
        }
        self.variable(t, name, suffix)
    }

    // ---- declarations ----

    /// `DIM`, `DIM SHARED` (main module only), `STATIC` (procedures only) and `REDIM` (`by`): `storage` is the
    /// class of the variables created. `list` is the type written before the names (`DIM AS LONG a, b(3)`): every
    /// name of the list is then declared as `name AS type` would declare it. `stmt` is the statement, which an
    /// array that is allocated when it runs becomes ([`Self::declare_array`]).
    fn declare_items<'t>(
        &mut self,
        items: impl Iterator<Item = ast::DimItem<'t>>,
        list: Option<ast::AsClause<'t>>,
        storage: Storage,
        shared: bool,
        by: Declarer,
        stmt: Node,
    ) -> R<()> {
        let list_ty = match list {
            Some(a) => Some(self.type_of(a)?),
            None => None,
        };
        let first = self.sink().len();
        let done = self.declare_each(items, list_ty, storage, shared, by, stmt);
        self.join_allocations(first);
        done
    }

    /// Makes the allocations of one `DIM` or `REDIM`, pushed since `first`, one statement.
    fn join_allocations(&mut self, first: usize) {
        // The allocations of one `DIM` or `REDIM` are one statement (measured, `verification\v24_x267`): an
        // error in one of them does not keep the later arrays of the list from being allocated, a second
        // allocation raises no second error, and `RESUME NEXT` goes on after the whole list.
        let mut last = true;
        for s in self.sink()[first..].iter_mut().rev() {
            if let StmtKind::Allocate { join, .. } = &mut s.kind {
                if !last && *join == Join::None {
                    *join = Join::First;
                }
                last = false;
            }
        }
    }

    /// The names of [`Self::declare_items`], one by one; `list_ty` is the type written before them.
    fn declare_each<'t>(
        &mut self,
        items: impl Iterator<Item = ast::DimItem<'t>>,
        list_ty: Option<Ty>,
        storage: Storage,
        shared: bool,
        by: Declarer,
        stmt: Node,
    ) -> R<()> {
        for item in items {
            // A value only in `DIM` (spec `language/arrays-and-types`, "Where a DIM value is refused").
            if let Some(v) = item.value() {
                match by {
                    // `STATIC n AS LONG = 5`: a constant, stored when the program starts (Q16 of the specification).
                    Declarer::Dim | Declarer::Static => {}
                    Declarer::Common => return Err(self.value_refused(v, "COMMON")),
                    Declarer::Redim { .. } => return Err(self.value_refused(v, "REDIM")),
                }
            }
            // `REDIM t.v(0 TO 3)`, `REDIM a(1).m(0 TO 5)`: a member array.
            if let Declarer::Redim { mode } = by
                && self.redim_member(item, mode, list_ty.is_some(), stmt)?
            {
                continue;
            }
            let name_tok = self.need(item.name(), item.node().span())?;
            let (name, suffix) = self.split_var_name(name_tok)?;
            if let Some(dot) = name.find('.')
                && self.name_text(name_tok).len() != self.text(name_tok.span).len()
                && self.user_head(&name[..dot])
            {
                // `DIM a . b AS LONG` beside a `TYPE` variable `a`: "DIM: Expected ," (measured,
                // `verification\v55_x62`); without the variable it declares `a.b` (`v47_x17`).
                let shown = show_bytes(self.text(name_tok.span));
                let head = shown.split('.').next().unwrap_or_default().trim_end();
                let msg = format!("`{shown}`: `{head}` is a `TYPE` variable, and a member is not declared");
                return Err(self.error(name_tok.span, msg));
            }
            if by == Declarer::Dim
                && item.bounds().is_some()
                && let Some(dot) = name.find('.')
                && let Some(v) = self.lookup_var(name[..dot].to_string(), None)
                && let Ty::User(tid) = self.prog.var(v).ty
            {
                let shown = show_bytes(self.text(name_tok.span));
                // Looked up without reporting: only the measured form, one member array without a suffix, is an
                // error; a name that is no member, a path or a suffix is not measured.
                let path = &name[dot + 1..];
                let member = (suffix.is_none())
                    .then(|| self.prog.user_type(tid).members.iter().position(|m| m.name == path))
                    .flatten()
                    .map(|i| Place::Member {
                        base: Box::new(Place::Var(v)),
                        member: MemberId(to_u32(i)),
                    });
                if member.is_some_and(|p| self.is_member_array(&p)) {
                    // Measured: "DIM: Expected ," (`verification\v35_x37`, found by `verification-compare`); a member
                    // array takes its bounds by `REDIM`.
                    let msg = format!("`DIM {shown}`: a member array takes its bounds by `REDIM`");
                    return Err(self.error(name_tok.span, msg));
                }
                // Not measured: `DIM` of another member, of a name that is no member, of a path or with a suffix.
                let msg = format!("`DIM {shown}` with the name of a `TYPE` variable before the dot");
                return Err(self.unsupported(name_tok.span, msg));
            }
            let as_clause = item.as_clause();
            if let Some(v) = item.value() {
                let typed = suffix.is_some() || as_clause.is_some() || list_ty.is_some();
                let word = if by == Declarer::Static { "STATIC" } else { "DIM" };
                self.dim_value_allowed(item, v, name_tok, typed, word)?;
            }
            let ty = match list_ty {
                Some(t) => self.list_item_type(name_tok, suffix, as_clause, t)?,
                None => match (suffix, as_clause) {
                    (Some(_), Some(a)) => return Err(self.suffix_and_as(a)),
                    (Some(t), None) => t,
                    // `REDIM a(9)` and `COMMON a` of a name that a declaration above gave its type.
                    (None, None) if !matches!(by, Declarer::Dim | Declarer::Static) && self.has_plain_type(&name) => {
                        self.default_ty(&name)
                    }
                    (None, None) => self.untyped(name_tok, &name),
                    (None, Some(a)) => self.type_of(a)?,
                },
            };
            if crate::owns_heap(&self.prog.types, ty) && by == Declarer::Common {
                // Design D4 of `lists-and-maps`: `COMMON` passes bytes, which a list's are not.
                let msg = self.heap_error("COMMON", ty, "has no bytes to pass");
                return Err(self.error(name_tok.span, msg));
            }
            if by == Declarer::Common {
                self.common_owner(ty, name_tok.span)?;
            }
            // `STATIC a()` and `COMMON a()` declare an array, and `DIM a()` in the edition `next`.
            let lists = matches!(by, Declarer::Static | Declarer::Common)
                || (by == Declarer::Dim && self.no_old_forms(name_tok.span));
            // Spec `language/shared-records`, "Where a shared record type may stand".
            let array = item.bounds().is_some_and(|b| !b.ranges().is_empty() || lists);
            self.ref_decl_allowed(name_tok, ty, array, item.value().is_some())?;
            // The type was written with `AS`, on the name or before the list: it types the plain name.
            let typed = as_clause.is_some() || list_ty.is_some();
            // With nothing between the parentheses, and in a `REDIM` without parentheses, the name is declared as
            // a scalar and no array is made (measured in the main module, `verification\v24_b_dim_empty*`,
            // `v24_x43`, `x44`, `x86`) and in a procedure (`v24_x273`, `v48_b_redim_scalar`: as `DIM`, and a run
            // changes nothing). `STATIC a()` lists an array (measured, `v24_g_local`).
            if let Some(bounds) = item.bounds()
                && (!bounds.ranges().is_empty() || lists)
            {
                // An array may not take the name of a counter known only inside its `FOR` loop, as a variable may not
                // (spec language/control-flow, "Names a declared FOR counter cannot take").
                self.declared_after_block(name_tok, &name)?;
                self.declare_array(typed, bounds, (name_tok, name, suffix, ty), storage, shared, by, stmt)?;
                continue;
            }
            if name.contains('.') && matches!(ty, Ty::User(_)) {
                let shown = show_bytes(self.text(name_tok.span));
                return Err(self.unsupported(
                    name_tok.span,
                    format!("a `TYPE` variable with a dotted name: `{shown}`"),
                ));
            }
            if self.procs_by_name.contains_key(&name) {
                return Err(self.in_use(name_tok));
            }
            if self.visible_const(&name).is_some() {
                // Measured for `DIM`, in main and in a procedure (`v17_e_err_dim_after_const`,
                // `v17_e_const_sub_dim_same`), also one with `STATIC` after its header (`v24_x283`); not for
                // `STATIC`.
                if by == Declarer::Static {
                    let shown = show_bytes(self.text(name_tok.span));
                    return Err(self.unsupported(name_tok.span, format!("`STATIC` of the constant name `{shown}`")));
                }
                return Err(self.in_use(name_tok));
            }
            // Measured (verification\v13*): `DIM x AS T` fails once an earlier `DIM … AS` typed the plain
            // name, whatever the type; a plain `DIM x` after that is accepted and changes nothing.
            let typed_plain = self.scope().plain.get(&name).copied();
            if let (true, Some(plain_ty), false) = (suffix.is_none(), typed_plain, typed) {
                if by == Declarer::Common && crate::owns_heap(&self.prog.types, plain_ty) {
                    // Design D4 of `lists-and-maps`, as above: `COMMON names` of a list declared earlier.
                    let msg = self.heap_error("COMMON", plain_ty, "has no bytes to pass");
                    return Err(self.error(name_tok.span, msg));
                }
                // The name still refers to the typed variable.
                let id = self.scope().vars[&(name.clone(), plain_ty)];
                if by == Declarer::Common {
                    self.common_owner(plain_ty, name_tok.span)?;
                    self.common_bytes(plain_ty, name_tok.span)?;
                    self.prog.commons.push(id);
                }
                self.note_var_name(&name, storage, name_tok);
                self.stmt.names.push((SymbolKind::Var(id), name_tok.span));
                continue;
            }
            // Measured likewise for `DIM s$`, `REDIM s$` and, in a procedure, `STATIC s$` after `s AS STRING * n`,
            // `DIM` and `STATIC` mixed too (`verification\v52_x49`, `x69`, `x70`, `x73`, `x74`): `s$` stays the
            // fixed-length variable ([`Self::var_key`]).
            // `COMMON` is not measured.
            if let (Some(Ty::Str), Some(plain_ty @ Ty::FixedStr(_)), false) = (suffix, typed_plain, typed)
                && !self.scope().vars.contains_key(&(name.clone(), Ty::Str))
            {
                if by == Declarer::Common {
                    let shown = show_bytes(self.text(name_tok.span));
                    let msg = format!("`{shown}` in `COMMON` beside a `STRING * n` variable of the name");
                    return Err(self.unsupported(name_tok.span, msg));
                }
                let id = self.scope().vars[&(name.clone(), plain_ty)];
                self.note_var_name(&name, storage, name_tok);
                self.stmt.names.push((SymbolKind::Var(id), name_tok.span));
                if let (Declarer::Static, Some(v)) = (by, item.value()) {
                    // A second declaration of the variable: its first value is the first `STATIC`'s.
                    let msg = "the variable is declared above, so this `STATIC` takes no value";
                    return Err(self.error(v.node().span(), msg));
                }
                self.dim_assign(stmt, id, item.value(), name_tok)?;
                continue;
            }
            let key = (name.clone(), ty);
            if (suffix.is_none() && typed_plain.is_some()) || self.scope().vars.contains_key(&key) {
                return Err(self.in_use(name_tok));
            }
            // A local `DIM` shadows a `DIM SHARED` variable of the same name (measured, `v14_dim_local_*`), also
            // in a procedure with `STATIC` after its header, where it lives for the program (`v24_x284`); a
            // `STATIC` beside one is not measured.
            let shadows_shared = self.cur.is_some()
                && (self.main.vars.get(&key).is_some_and(|v| self.dim_shared.contains(v))
                    || (suffix.is_none() && self.dim_shared_plain.contains_key(&name)));
            if shadows_shared && by == Declarer::Static {
                let msg = format!(
                    "a `STATIC` `{}` beside the `DIM SHARED` one",
                    show_bytes(self.text(name_tok.span))
                );
                return Err(self.unsupported(name_tok.span, msg));
            }
            self.declared_after_block(name_tok, &name)?;
            self.reserved(name_tok, &name, suffix)?;
            self.record_name_taken(name_tok, &name, ty)?;
            // `hides-shared` (design D7 of `lints`): a local that the name of a `DIM SHARED` variable means in the
            // procedure from here on, by `DIM` or `REDIM`: of its type, or of another type under the plain name
            // (`DIM score` beside `DIM SHARED score AS LONG`). Queued here, given by the lints only if the program
            // has no error.
            let hides = shadows_shared && matches!(by, Declarer::Dim | Declarer::Redim { .. });
            let id = self.new_var(name.clone(), ty, storage);
            if hides {
                self.prog.hidden_shared.push((name_tok.span, id));
            }
            if by == Declarer::Common {
                self.common_bytes(ty, name_tok.span)?;
                self.prog.not_reported_unused.insert(id);
                self.prog.commons.push(id);
            }
            self.number_instance(id, false);
            self.scope().declare_var(key, id);
            self.note_var_name(&name, storage, name_tok);
            self.stmt.names.push((SymbolKind::Var(id), name_tok.span));
            if suffix.is_none() && typed {
                // `DIM x AS T` changes what the plain name means.
                self.scope().declare_plain(name.clone(), ty);
                if shared {
                    self.dim_shared_plain.insert(name, ty);
                }
            } else if suffix.is_none() && shadows_shared {
                // `DIM x` declares the default (SINGLE) one. In a procedure where a `DIM SHARED x AS T` typed the
                // plain name, the plain name then means the local (`v14_dim_local_plain`: `g` is the local `g!`).
                self.local.declare_plain(name, ty);
            }
            if shared {
                self.dim_shared.insert(id);
            }
            match (by, item.value()) {
                (Declarer::Static, Some(v)) => self.static_value(id, name_tok.span, v)?,
                (Declarer::Dim, None) if self.runs_again(name_tok.span) => self.push(stmt, StmtKind::Reset(id)),
                _ => self.dim_assign(stmt, id, item.value(), name_tok)?,
            }
        }
        Ok(())
    }

    /// The error for a `COMMON` variable or array, also one never given bounds, of a `TYPE` with a dynamic member
    /// array. Measured: "_MEM cannot reference a TYPE value that contains explicit _Dynamic member arrays", for a
    /// variable at the statement and for an array at no line (`verification\v35_x39`, `x63`).
    fn common_owner(&mut self, ty: Ty, at: Span) -> R<()> {
        if !crate::owns_desc(&self.prog.types, ty) {
            return Ok(());
        }
        let name = self.prog.type_name(ty);
        let msg =
            format!("a `TYPE {name}` value in `COMMON`: a `TYPE` with a dynamic member array cannot be passed on");
        Err(self.error(at, msg))
    }

    /// The error for a `COMMON` variable or array of a type whose values `CHAIN` cannot hand on. Measured: "Variable/
    /// element cannot be _BIT aligned" and "UDT must have fixed size" (`verification\v106_x01` to `x04`).
    fn common_bytes(&mut self, ty: Ty, at: Span) -> R<()> {
        if let Ty::Bit { .. } = ty {
            return Err(self.error(at, "a `_BIT` in `COMMON`: `CHAIN` hands on whole bytes"));
        }
        if ty != Ty::Str && crate::holds_strings(&self.prog.types, ty) {
            let name = self.prog.type_name(ty);
            let msg = format!("a `TYPE {name}` value in `COMMON`: a UDT with a `STRING` member has no fixed size");
            return Err(self.error(at, msg));
        }
        Ok(())
    }

    /// [`Self::common_bytes`] of the arrays, once the whole program is read: one that nothing gives a number of
    /// dimensions is accepted (measured, `verification\v106_x05_common_bare_arrays`), and only handed on.
    pub(super) fn check_common_arrays(&mut self) {
        for (id, at) in std::mem::take(&mut self.common_arrays) {
            let var = self.prog.var(id);
            if var.dim_count().is_some() {
                // The error is noted; nothing is left to skip.
                let _ = self.common_bytes(var.ty, at);
            }
        }
    }

    /// The error for a value in a statement that takes none (`STATIC`, `REDIM`, `COMMON`, `SHARED`): spec
    /// `language/arrays-and-types`, "Where a DIM value is refused".
    pub(super) fn value_refused(&mut self, v: ast::DimValue, word: &str) -> Failed {
        let msg = format!("`{word}` takes no value: only `DIM` declares a variable with its value");
        self.error(v.node().span(), msg)
    }

    /// The errors of a `DIM` item's value (spec `language/arrays-and-types`, "Where a DIM value is refused"): on
    /// an array, and on a name with no type written (`typed` is false). The second keeps `DIM n = 5` free for a
    /// type taken from the value (design 3 of `declare-with-value`). `word` is `DIM` or `STATIC`.
    fn dim_value_allowed(&mut self, item: ast::DimItem, v: ast::DimValue, name: Tok, typed: bool, word: &str) -> R<()> {
        let span = v.node().span();
        let shown = show_bytes(self.text(name.span));
        if item.bounds().is_some() {
            let msg = format!("the array `{shown}` cannot be given a value in its `{word}`: assign its elements below");
            return Err(self.error(span, msg));
        }
        if !typed {
            let msg = format!(
                "`{shown}` has no type written: declare it `{word} {shown} AS type = value`, or with a type suffix"
            );
            return Err(self.error(span, msg));
        }
        Ok(())
    }

    /// The assignment of a `DIM` item's value to its new variable `id`, as `name = value` on the `DIM`'s line
    /// would store it (design 7 of `declare-with-value`). Nothing without a value.
    fn dim_assign(&mut self, stmt: Node, id: VarId, value: Option<ast::DimValue>, name: Tok) -> R<()> {
        let Some(v) = value else {
            return Ok(());
        };
        let e = self.need(v.expr(), v.node().span())?;
        self.assign_place(stmt, Place::Var(id), e, name.span)
    }

    /// The type of a name in a list with the type before the names. Measured (`verification\v24_x227`–`x229`): a
    /// type suffix on the name, also the list's own, is "Cannot use type symbol with DIM AS type variable-list";
    /// an `AS` clause on it "DIM: Expected ,".
    fn list_item_type(&mut self, name: Tok, suffix: Option<Ty>, own: Option<ast::AsClause>, list: Ty) -> R<Ty> {
        if suffix.is_some() {
            let shown = show_bytes(self.text(name.span));
            let msg = format!("a name in a list with the type before the names cannot have a type suffix: `{shown}`");
            return Err(self.error(name.span, msg));
        }
        if let Some(a) = own {
            let msg = "a name in a list with the type before the names cannot have an `AS` clause";
            return Err(self.error(a.node().span(), msg));
        }
        Ok(list)
    }

    pub(super) fn dim(&mut self, stmt: ast::DimStmt) -> R<()> {
        let shared = stmt.shared().is_some();
        if shared && self.in_scoped_block() {
            let msg = "`DIM SHARED` cannot stand inside a block, where the code below the block would not know the \
                       name: write it above the block (the edition `next`)";
            return Err(self.error(stmt.node().span(), msg));
        }
        let storage = match (self.cur, shared) {
            (None, _) => Storage::Main,
            (Some(_), true) => {
                // Measured: "DIM/REDIM SHARED invalid within a SUB/FUNCTION" (`verification\v24_x128`).
                let span = stmt.node().span();
                return Err(self.error(span, "`DIM SHARED` cannot stand inside a SUB or FUNCTION"));
            }
            (Some(p), false) => self.local_storage(p),
        };
        let node = stmt.node();
        self.declare_items(stmt.items(), stmt.as_clause(), storage, shared, Declarer::Dim, node)
    }

    pub(super) fn static_stmt(&mut self, stmt: ast::StaticStmt) -> R<()> {
        let Some(p) = self.cur else {
            // Measured: "STATIC must be used within a SUB/FUNCTION" (`verification\v24_x127`).
            let span = stmt.node().span();
            return Err(self.error(span, "`STATIC` must stand inside a SUB or FUNCTION"));
        };
        let node = stmt.node();
        let done = self.declare_items(
            stmt.items(),
            stmt.as_clause(),
            Storage::Static(p),
            false,
            Declarer::Static,
            node,
        );
        // Below its first `STATIC` statement a procedure with `STATIC` after its header is one like any other.
        self.at.static_scope = false;
        done
    }

    /// `COMMON [SHARED] name [AS type], name() [AS type], …` (design D6 of `m2-defxxx-common-arrays`; measured,
    /// `verification\v24_g_common`, `v24_a_common`, `v24_x161`-`x175`, `x181`): each name is declared as `DIM`
    /// declares it, shared after `SHARED` as by `DIM SHARED`, wherever the statement stands in the main module.
    /// `name()` lists a dynamic array that is not allocated; a `DIM` or `REDIM` of that name and type below gives
    /// it its bounds when it runs. `CHAIN` hands the values on in the order of the names
    /// ([`crate::Program::commons`]).
    pub(super) fn common(&mut self, stmt: ast::CommonStmt) -> R<()> {
        let node = stmt.node();
        if self.cur.is_some() {
            // Measured: "COMMON cannot be used within a SUB/FUNCTION" (`verification\v24_x162`).
            return Err(self.error(node.span(), "`COMMON` cannot stand inside a SUB or FUNCTION"));
        }
        if self.in_scoped_block() {
            let msg = "`COMMON` cannot stand inside a block, where the code below the block would not know its names: \
                       write it above the block (the edition `next`)";
            return Err(self.error(node.span(), msg));
        }
        if let Some(slash) = stmt.block() {
            // Measured: "Invalid variable name", with and without `SHARED` and without a variable
            // (`verification\v24_x170`, `x174`, `x175`).
            return Err(self.error(slash.span, "a `COMMON` block name (`/name/`) is not accepted"));
        }
        let shared = stmt.shared().is_some();
        self.declare_items(
            stmt.items(),
            stmt.as_clause(),
            Storage::Main,
            shared,
            Declarer::Common,
            node,
        )
    }

    /// `REDIM [_PRESERVE | _RETAIN] [SHARED] name(bounds) [AS type], …` (design D3, D4 of `m2-defxxx-common-arrays`,
    /// D2 of `m3-redim-retain`): each name is a dynamic array, declared here when no array of the name and type is
    /// visible, and given new bounds and new elements when the statement runs. Measured
    /// (`verification\v24_c_redim*`, `v24_x39`–`x56`, `v34_x01`–`x23`): the words come in this order, one of
    /// `_PRESERVE` and `_RETAIN`; every other order is "Invalid variable name" in the old compiler, an error at
    /// the second word here.
    pub(super) fn redim(&mut self, stmt: ast::RedimStmt) -> R<()> {
        let node = stmt.node();
        let words: Vec<Tok> = stmt.words().collect();
        let texts: Vec<String> = words.iter().map(|&t| self.word(t)).collect();
        let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
        let mode_of = |w: &str| match w {
            "_PRESERVE" => Some(AllocMode::Preserve),
            "_RETAIN" => Some(AllocMode::Retain),
            _ => None,
        };
        let (mode, shared) = match texts[..] {
            [] => (AllocMode::Redim, false),
            ["SHARED"] => (AllocMode::Redim, true),
            [w] => (mode_of(w).expect("the parser takes only these words"), false),
            [w, "SHARED"] if mode_of(w).is_some() => (mode_of(w).expect("checked"), true),
            ["SHARED", w] if mode_of(w).is_some() => {
                return Err(self.error(words[1].span, format!("`{w}` comes before `SHARED` in a `REDIM`")));
            }
            [a, b] if a == b => {
                return Err(self.error(words[1].span, format!("`{b}` stands twice in a `REDIM`")));
            }
            _ => {
                return Err(self.error(words[1].span, "a `REDIM` takes one of `_PRESERVE` and `_RETAIN`"));
            }
        };
        let storage = match (self.cur, shared) {
            (None, _) => Storage::Main,
            (Some(_), true) => {
                // Measured: "DIM/REDIM SHARED invalid within a SUB/FUNCTION" (`verification\v24_x129`).
                return Err(self.error(node.span(), "`REDIM SHARED` cannot stand inside a SUB or FUNCTION"));
            }
            (Some(p), false) => self.local_storage(p),
        };
        let by = Declarer::Redim { mode };
        let before = self.sink().len();
        if self.no_old_forms(node.span()) {
            if !shared {
                let done = self.resize_items(stmt, storage, mode);
                self.join_targets(before);
                return done;
            }
            let word = words
                .iter()
                .find(|&&t| self.word(t) == "SHARED")
                .expect("matched above");
            let msg = "`REDIM SHARED` declares no array: write `DIM SHARED name() AS type`, and `REDIM name(…)` for its \
                       bounds";
            self.old_form(word.span, msg);
        }
        let done = self.declare_items(stmt.items(), stmt.as_clause(), storage, shared, by, node);
        self.join_targets(before);
        done
    }

    /// `REDIM` in the edition `next` (spec `language/arrays-and-types`, "REDIM in the edition next"): each name is a
    /// resizable array known here, or a member array.
    fn resize_items(&mut self, stmt: ast::RedimStmt, storage: Storage, mode: AllocMode) -> R<()> {
        let list = stmt.as_clause();
        let list_ty = match list {
            Some(a) => Some(self.type_of(a)?),
            None => None,
        };
        let first = self.sink().len();
        for item in stmt.items() {
            if self.resize_item(item, list_ty, mode, stmt.node())? {
                continue;
            }
            // It declares: an older form. The check goes on as if the name were declared here.
            let t = self.need(item.name(), item.node().span())?;
            let shown = show_bytes(self.text(t.span));
            let ty = item
                .as_clause()
                .or(list)
                .map(|a| show_bytes(self.text(a.node().span())));
            let how = match ty {
                Some(ty) => format!("`DIM {shown}() {ty}`"),
                None if name_end(shown.as_bytes()) < shown.len() => format!("`DIM {shown}()`"),
                None => format!("`DIM {shown}() AS` and a type"),
            };
            let msg = format!("`{shown}` is no array known here, and `REDIM` only resizes one: declare it with {how}");
            self.old_form(t.span, &msg);
            let by = Declarer::Redim { mode };
            self.declare_items(std::iter::once(item), list, storage, false, by, stmt.node())?;
        }
        self.join_allocations(first);
        Ok(())
    }

    /// One name of [`Self::resize_items`]; false when it names no array.
    fn resize_item(&mut self, item: ast::DimItem, list_ty: Option<Ty>, mode: AllocMode, stmt: Node) -> R<bool> {
        if let Some(v) = item.value() {
            return Err(self.value_refused(v, "REDIM"));
        }
        if self.redim_member(item, mode, list_ty.is_some(), stmt)? {
            return Ok(true);
        }
        let t = self.need(item.name(), item.node().span())?;
        let (name, suffix) = self.split_var_name(t)?;
        let by_suffix = self.find_array(&name, suffix);
        let Some(id) = by_suffix.or_else(|| self.find_array(&name, None)) else {
            self.used_after_block(t, &name)?;
            return Ok(false);
        };
        let shown = show_bytes(self.text(t.span));
        let written = match (list_ty, suffix, item.as_clause()) {
            (Some(list), _, own) => Some(self.list_item_type(t, suffix, own, list)?),
            (None, Some(_), Some(a)) => return Err(self.suffix_and_as(a)),
            (None, None, Some(a)) => Some(self.type_of(a)?),
            // `a$` may name a `STRING * n` array (`Self::array_key_ty`).
            (None, Some(_), None) if by_suffix.is_some() => None,
            (None, suffix, None) => suffix,
        };
        let ty = self.prog.var(id).ty;
        if written.is_some_and(|w| w != ty) {
            let of = self.prog.a_type_name(ty);
            let msg = format!("each element of `{shown}` is {of}, and `REDIM` cannot change the type");
            return Err(self.error(t.span, msg));
        }
        if let Some(msg) = self.fixed_array(id, &shown) {
            return Err(self.error(t.span, msg));
        }
        let Some(bounds) = item.bounds().filter(|b| !b.ranges().is_empty()) else {
            let msg = format!("`REDIM` needs the new bounds, as `REDIM {shown}(9)`; `ERASE` takes the elements away");
            return Err(self.error(t.span, msg));
        };
        self.resize_array(id, bounds, t, mode, stmt)?;
        Ok(true)
    }

    /// The error for an array of the edition `next` that a `REDIM` may not resize, with the declaration to write;
    /// `None` for one that it may.
    pub(super) fn fixed_array(&self, id: VarId, shown: &str) -> Option<String> {
        let var = self.prog.var(id);
        if var.sizing != Sizing::Fixed {
            return None;
        }
        let copied = |p: ProcId| self.prog.proc(p).copied.iter().any(|&(_, v)| v == id);
        Some(match var.storage {
            Storage::Param(_) => {
                format!("the parameter `{shown}` cannot be resized: write `BYREF REDIM {shown}()` in the header")
            }
            Storage::Local(p) if copied(p) => format!(
                "the parameter `{shown}` is a copy that cannot be resized: write `BYREF REDIM {shown}()` in the header to \
                 resize the caller's array"
            ),
            Storage::Main | Storage::Static(_) | Storage::Local(_) | Storage::Result(_) => {
                let word = match var.storage {
                    Storage::Static(_) => "STATIC",
                    Storage::Main if self.dim_shared.contains(&id) => "DIM SHARED",
                    Storage::Main | Storage::Local(_) | Storage::Param(_) | Storage::Result(_) => "DIM",
                };
                let ty = self.prog.type_name(var.ty);
                format!("`{shown}` is a fixed array: declare it with `{word} {shown}() AS {ty}` to resize it")
            }
        })
    }

    /// The targets of one `ERASE` or `REDIM`, the statements made since `before`, as parts of one statement when
    /// a member array of one is found through an index, which may raise: each target is cleared or given its new
    /// bounds in turn, and an error is handled after the last, as the old compiler goes on with the other targets
    /// first (design D9 of `m4-memory-records`; measured, `verification\v24_x312`, `v64_a1`, `v65_a1`).
    fn join_targets(&mut self, before: usize) {
        let sink = self.sink();
        let made = &mut sink[before..];
        let raises = made.iter().any(|s| {
            matches!(&s.kind, StmtKind::Clear { array, .. } | StmtKind::Release { array, .. }
                | StmtKind::Allocate { array, .. } if array.may_raise())
        });
        let Some((_, first)) = made.split_last_mut() else {
            return;
        };
        if !raises {
            return;
        }
        for s in first {
            if let StmtKind::Clear { join, .. } | StmtKind::Release { join, .. } | StmtKind::Allocate { join, .. } =
                &mut s.kind
                && *join == Join::None
            {
                *join = Join::First;
            }
        }
    }

    /// `ERASE name, …` (design D4 of `m2-defxxx-common-arrays`; measured, `verification\v24_d_*`, `v24_x57`–`x63`):
    /// a static array is cleared, a dynamic one released, in order. Anything that is no declared array is
    /// "Undefined array passed to ERASE": a scalar, a name never used (no array is made for it), `name()`, an
    /// element, a suffix of another type than the array's.
    ///
    /// A member array (`ERASE t.v`, `ERASE a(1).v`, `ERASE x(0).n(1).q`) is cleared: its bounds never change
    /// (design D8; measured, `verification\v24_x188`, `x189`, `x224`, `x312`).
    pub(super) fn erase(&mut self, stmt: ast::EraseStmt) -> R<()> {
        let before = self.sink().len();
        let done = self.erase_targets(stmt);
        self.join_targets(before);
        done
    }

    fn erase_targets(&mut self, stmt: ast::EraseStmt) -> R<()> {
        let node = stmt.node();
        for target in stmt.targets() {
            let expr = match target {
                ast::EraseTarget::Name { name, .. } => ast::Expr::NameRef(name),
                ast::EraseTarget::Other(other) => other,
            };
            // Empty parentheses after a member array change nothing (measured, `verification\v24_x320`).
            if let Some((array, _, _)) = self.member_array(expr)? {
                self.clear_member_array(array, node)?;
                continue;
            }
            let (t, array_name, suffix) = match target {
                ast::EraseTarget::Name { name, parens: false } => {
                    let t = self.need(name.name(), node.span())?;
                    let (array_name, suffix) = self.split_name(t)?;
                    (t, array_name, suffix)
                }
                ast::EraseTarget::Name { name, parens: true } => {
                    let span = name.node().span();
                    return Err(self.error(span, "`ERASE` takes the array's name without `()`"));
                }
                // `ERASE p . q`: the plain dotted array `P.Q` (design D2 of `m4-devices-continue-paths`,
                // `verification\v47_x28`).
                ast::EraseTarget::Other(ast::Expr::Field(f))
                    if f.arg_list().is_none()
                        && let Some((array_name, suffix, t)) = self.plain_spelled(f)? =>
                {
                    (t, array_name, suffix)
                }
                ast::EraseTarget::Other(other) => {
                    return Err(self.error(other.node().span(), "`ERASE` takes a whole array, by its name"));
                }
            };
            let Some(array) = self.find_array(&array_name, suffix) else {
                self.used_after_block(t, &array_name)?;
                let shown = show_bytes(self.text(t.span));
                if self.implicit_names.contains(&array_name) {
                    let msg = format!("`ERASE` of `{shown}`, an array used without `DIM`");
                    return Err(self.unsupported(t.span, msg));
                }
                return Err(self.error(t.span, format!("`{shown}` is no declared array (`ERASE`)")));
            };
            self.stmt.names.push((SymbolKind::Var(array), t.span));
            let sizing = self.prog.var(array).sizing;
            if sizing != Sizing::Fixed {
                self.note_param_resize(array, stmt.node().span());
            }
            let var = self.prog.var(array);
            let kind = match var.shape {
                // In the edition `next` the bounds of an array that `REDIM` may not resize stay.
                _ if sizing == Sizing::Fixed => StmtKind::Clear {
                    array: ArrayRef::Var(array),
                    join: Join::None,
                },
                // An array parameter is cleared or released by what is passed (measured,
                // `verification\v24_g_params`).
                _ if matches!(var.storage, Storage::Param(_)) => StmtKind::EraseParam { array },
                Shape::Static { .. } => StmtKind::Clear {
                    array: ArrayRef::Var(array),
                    join: Join::None,
                },
                Shape::Dynamic { .. } => StmtKind::Release {
                    array: ArrayRef::Var(array),
                    join: Join::None,
                },
                Shape::Scalar => unreachable!("an array is no scalar"),
            };
            self.push(node, kind);
        }
        Ok(())
    }

    /// `OPTION _EXPLICIT` and `OPTION _EXPLICITARRAY` (design D7). Their flags were set by the pre-pass, since
    /// they apply to the whole program; `_EXPLICITARRAY` concerns only arrays used without `DIM`
    /// ([`Self::implicit_array`]).
    /// `OPTION BASE 0` and `1` (design D3 of `m2-defxxx-common-arrays`): the lower bound of the dimensions declared
    /// without `TO` below this line of the file, wherever the statement stands and whether or not it runs
    /// (measured, `verification\v24_e_option_base`, `v24_x70`).
    pub(super) fn option_stmt(&mut self, stmt: ast::OptionStmt) -> R<()> {
        let node = stmt.node();
        let word = self.need(stmt.word(), node.span())?;
        match self.word(word).as_str() {
            "_EXPLICIT" | "_EXPLICITARRAY" => Ok(()),
            "BASE" => {
                let base = self.need(stmt.base(), node.span())?;
                self.at.option_base = match option_base_of(self.text(base.span)) {
                    Some(n) => n,
                    None => return Err(self.error(base.span, "`OPTION BASE` takes `0` or `1`")),
                };
                Ok(())
            }
            // Measured without `$NOPREFIX` (`v17_f_explicit_no_underscore`): "Expected OPTION BASE or OPTION
            // _EXPLICIT or OPTION _EXPLICITARRAY".
            _ => Err(self.error(
                word.span,
                "expected `OPTION BASE`, `OPTION _EXPLICIT` or `OPTION _EXPLICITARRAY`",
            )),
        }
    }

    /// A variable used without a declaration under `OPTION _EXPLICIT`: a real error. After a declaration marked
    /// "not supported yet" (which may have declared the name) the follow-on rule drops it (design D10, which
    /// replaced the narrower rule first applied here).
    fn undeclared(&mut self, t: Tok, ty: Ty) -> Failed {
        // In a module's procedure, a variable of the module's top level that is not shared (spec `language/modules`,
        // "A plain DIM in a procedure").
        if let Some(msg) = self.module_top_variable(t) {
            return self.error(t.span, msg);
        }
        let shown = show_bytes(self.text(t.span));
        let msg = format!(
            "variable `{shown}` ({}) is not declared (`OPTION _EXPLICIT`)",
            ty.qb_name()
        );
        self.error(t.span, msg)
    }

    /// `SHARED name [AS type]` in a procedure: binds the main-module variable of that name and type, created if
    /// missing. Measured: without `AS` or a suffix the type is the default one, whatever the main module's plain name
    /// means (`v14_shared_plain_typed`); with `AS` it types the main module's plain name too, as a `DIM` there
    /// would (`v14_shared_plain_main`). Under `OPTION _EXPLICIT` a missing one is an error instead.
    pub(super) fn shared(&mut self, stmt: ast::SharedStmt) -> R<()> {
        if self.cur.is_none() {
            // Measured: "SHARED must be used within a SUB/FUNCTION", declared name or not (design D11 of
            // `m4-statements-metacommands`; `verification\v57_e13`).
            let at = stmt.node().first_token().map_or(stmt.node().span(), |t| t.span);
            return Err(self.error(at, "`SHARED` can stand only in a SUB or FUNCTION"));
        }
        let list_ty = match stmt.as_clause() {
            Some(a) => Some(self.type_of_at(a, AsPlace::Shared)?),
            None => None,
        };
        for item in stmt.items() {
            if let Some(v) = item.value() {
                return Err(self.value_refused(v, "SHARED"));
            }
            let name_tok = self.need(item.name(), item.node().span())?;
            if let Some(b) = item.bounds().filter(|b| !b.ranges().is_empty()) {
                // Measured: "Expected ()" (`verification\v24_x133`).
                let msg = "`SHARED` names an array with nothing between its parentheses: `name()`";
                return Err(self.error(b.node().span(), msg));
            }
            let (name, suffix) = self.split_var_name(name_tok)?;
            let as_clause = item.as_clause();
            let ty = match list_ty {
                Some(t) => self.list_item_type(name_tok, suffix, as_clause, t)?,
                None => match (suffix, as_clause) {
                    (Some(_), Some(a)) => return Err(self.suffix_and_as(a)),
                    (Some(t), None) => t,
                    (None, None) => self.untyped(name_tok, &name),
                    (None, Some(a)) => self.type_of_at(a, AsPlace::Shared)?,
                },
            };
            let typed = as_clause.is_some() || list_ty.is_some();
            if self.procs_by_name.contains_key(&name) {
                return Err(self.in_use(name_tok));
            }
            if self.visible_const(&name).is_some() {
                let shown = show_bytes(self.text(name_tok.span));
                return Err(self.unsupported(name_tok.span, format!("`SHARED` of the constant name `{shown}`")));
            }
            if item.bounds().is_some() {
                self.shared_array(name_tok, name, ty, suffix.is_none() && typed)?;
                continue;
            }
            // What a loop's line or a block of this procedure declared is known only inside it.
            self.declared_after_block(name_tok, &name)?;
            let key = (name.clone(), ty);
            if self.local.vars.contains_key(&key) {
                return Err(self.in_use(name_tok));
            }
            if typed && self.main.plain.get(&name).is_some_and(|&t| t != ty) {
                let msg = format!(
                    "`SHARED {}` with another type than the main module's",
                    show_bytes(self.text(name_tok.span))
                );
                return Err(self.unsupported(name_tok.span, msg));
            }
            let id = match self.main.vars.get(&key) {
                Some(&id) => id,
                None => {
                    // What a loop's line or a block of the main module declares is known only inside it, so `SHARED`
                    // cannot reach it (spec `language/control-flow`, "The scope of a declared FOR counter").
                    self.shared_after_block(name_tok, &name)?;
                    self.reserved(name_tok, &name, suffix)?;
                    if self.settings.explicit {
                        // In a module, a top-level variable of another type: `SHARED count` names a `SINGLE`.
                        if let Some(msg) = self.module_shared_type(name_tok, &name, ty) {
                            return Err(self.error(name_tok.span, msg));
                        }
                        // Measured: also when the main module declares the name later in the file
                        // (`v17_f_explicit_shared_before_dim`) or with another type (`..._shared_other_type`).
                        return Err(self.undeclared(name_tok, ty));
                    }
                    self.record_name_taken(name_tok, &name, ty)?;
                    let id = self.new_var(name.clone(), ty, Storage::Main);
                    // Not "Unused variable" (measured, `verification\v68_a3_more`).
                    self.prog.not_reported_unused.insert(id);
                    self.main.vars.insert(key.clone(), id);
                    id
                }
            };
            self.local.vars.insert(key, id);
            // `SHARED` declares the name, also of a main-module variable made by its first use.
            self.prog.symbols.mark_declared(SymbolKind::Var(id));
            self.note_var_name(&name, Storage::Main, name_tok);
            if typed {
                self.main.plain.insert(name.clone(), ty);
                self.local.plain.insert(name, ty);
            }
            self.stmt.names.push((SymbolKind::Var(id), name_tok.span));
        }
        Ok(())
    }

    /// `SHARED name() [AS type]` (design D6 of `m2-defxxx-common-arrays`; measured, `verification\v24_g_shared`,
    /// `v24_x130`–`x134`, `x274`, `x275`, `x277`): the name means the main-module array of that name and type in
    /// this procedure, whether it was declared or used without `DIM`. It must stand above the procedure in the
    /// file, and none is made: "Array 'a' not defined" otherwise, also when the type differs (without `AS` or a
    /// suffix the type is the default one, as for a scalar). Where the procedure has an array of the name and
    /// type already, that one stays what the name means. `typed`: the type was written with `AS`, which types
    /// the plain name.
    fn shared_array(&mut self, name_tok: Tok, name: String, ty: Ty, typed: bool) -> R<()> {
        let shown = show_bytes(self.text(name_tok.span));
        let key = (name.clone(), ty);
        let Some(&id) = self.main.arrays.get(&key) else {
            let msg = format!(
                "array `{shown}` ({}) is not declared in the main module above this procedure (`SHARED`)",
                ty.qb_name()
            );
            return Err(self.error(name_tok.span, msg));
        };
        if let Some(&own) = self.local.arrays.get(&key) {
            self.stmt.names.push((SymbolKind::Var(own), name_tok.span));
            return Ok(());
        }
        if typed && self.local.array_plain.get(&name).is_some_and(|&t| t != ty) {
            let msg = format!("`SHARED {shown}()` beside an array of that name typed otherwise by `DIM … AS`");
            return Err(self.unsupported(name_tok.span, msg));
        }
        self.local.arrays.insert(key, id);
        if typed {
            self.local.array_plain.insert(name, ty);
        }
        self.prog.symbols.mark_declared(SymbolKind::Var(id));
        self.stmt.names.push((SymbolKind::Var(id), name_tok.span));
        Ok(())
    }
}

/// The base an `OPTION BASE` sets, from the text after `BASE`. Measured: plain digits that are 0 or 1, leading
/// zeros allowed (`01`, `00`, `verification\v24_x239`, `x240`, `x243`); "Expected OPTION BASE 0 or 1" for `2`,
/// `1.0`, `1&` and `&H1` (`v24_x64`, `x68`, `x241`, `x242`): `None`.
pub(super) fn option_base_of(digits: &[u8]) -> Option<i64> {
    let (zeros, last) = digits.split_at(digits.len().saturating_sub(1));
    match last {
        b"0" if zeros.iter().all(|&b| b == b'0') => Some(0),
        b"1" if zeros.iter().all(|&b| b == b'0') => Some(1),
        _ => None,
    }
}

/// The entry of the default-type table for a name's first character: A to Z, then one for `_` (and anything else).
fn letter_slot(first: u8) -> usize {
    match first.to_ascii_uppercase() {
        c @ b'A'..=b'Z' => usize::from(c - b'A'),
        _ => 26,
    }
}

/// Where the name part of a name token ends (letters, digits, `_`, `.`); its type suffix follows.
pub(super) fn name_end(bytes: &[u8]) -> usize {
    bytes
        .iter()
        .position(|&b| !(b.is_ascii_alphanumeric() || b == b'_' || b == b'.'))
        .unwrap_or(bytes.len())
}
