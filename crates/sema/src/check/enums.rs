//! Enums (spec `language/enums`; OpenSpec change `extensions-switch-enum`, design D7): the `ENUM` blocks, entered
//! in pass 1 beside the `TYPE` blocks, and the checks of an enum's value where one is used.
//!
//! An enum's value is held as a `LONG`: its expression's `ty` is [`Ty::I32`], and its `qb` is [`Ty::Enum`], which
//! the checker reads. A value is refused wherever no rule takes it ([`Checker::expr_as`] with [`Use::Value`]); a
//! place that takes one asks for it with [`Use::Enum`] and checks it with [`Checker::enum_value`], which gives the
//! value as a plain `LONG` from there on.

use super::decl::name_end;
use super::expr::Use;
use super::{Checker, R, Skips};
use crate::{Enum, EnumId, EnumMember, Expr, ExprKind, Ty};
use qb64rust_base::extensions::{Extensions, Feature, Spelling};
use qb64rust_base::{Span, show_bytes};
use qb64rust_builtins::find_any;
use qb64rust_syntax::SyntaxKind;
use qb64rust_syntax::ast;
use qb64rust_syntax::is_keyword;
use qb64rust_syntax::tree::Tok;
use std::collections::HashMap;

impl<'a> Checker<'a> {
    /// Pass 1: every `ENUM` block in file order, wherever it stands, each a type of the whole program, so an enum
    /// may be used above its block (spec `language/enums`, "An enum belongs to the whole program"). Runs before
    /// [`Self::declare_types`], since a `TYPE` member may be of an enum. A block with an error is not entered.
    pub(super) fn declare_enums(&mut self, blocks: &[ast::EnumBlock<'a>], skips: &Skips) {
        for &b in blocks {
            let s = b.node();
            if skips.past_cap(s) {
                break;
            }
            if !skips.usable(s) {
                continue;
            }
            self.stmt.stmt_error = false;
            if let Ok(id) = self.declare_enum(b) {
                self.enum_defs.insert(s.key(), id);
            }
            self.flush_names();
        }
    }

    fn declare_enum(&mut self, b: ast::EnumBlock<'a>) -> R<EnumId> {
        let span = b.node().span();
        let header = self.need(b.header(), span)?;
        let name_tok = self.need(header.name(), header.node().span())?;
        let written = show_bytes(self.text(name_tok.span));
        let name = self.enum_name_form(name_tok, "an enum's name")?;
        let upper = name.to_ascii_uppercase();
        // Spec "An enum is not named like a reserved word or a built-in".
        if is_keyword(upper.as_bytes()) {
            return Err(self.error(
                name_tok.span,
                format!("an enum cannot be named `{written}`: `{upper}` is a reserved word"),
            ));
        }
        if find_any(upper.as_bytes()).next().is_some() {
            return Err(self.error(
                name_tok.span,
                format!("an enum cannot be named `{written}`: `{upper}` is a built-in"),
            ));
        }
        self.module_name_taken(name_tok, &upper, true)?;
        if let Some(&other) = self.enums_by_name.get(&upper) {
            let line = self.line(self.prog.enum_of(other).span);
            return Err(self.error(
                name_tok.span,
                format!("`{written}` is the name of the enum of line {line} already"),
            ));
        }
        // A `TYPE` of the same name: the second block in file order is the error (spec, "A TYPE of the same name").
        let own_seq = self.block_seq.get(&b.node().key()).copied().unwrap_or(0);
        let type_before = self.type_blocks.iter().any(|t| {
            let same = t.header().and_then(|h| h.name()).is_some_and(|n| {
                let w = self.text(n.span);
                w[..name_end(w)].eq_ignore_ascii_case(upper.as_bytes())
            });
            same && self.block_seq.get(&t.node().key()).copied().unwrap_or(0) < own_seq
        });
        if type_before {
            return Err(self.error(name_tok.span, format!("`{written}` is the name of a `TYPE` already")));
        }

        let id = EnumId(qb64rust_base::to_u32(self.prog.enums.len()));
        let mut members: Vec<EnumMember> = Vec::new();
        // Each member entered so far, by name in capitals: its value and its place.
        let mut values: HashMap<String, (i64, u32)> = HashMap::new();
        // The bare names of earlier members in the values, for their symbols.
        let mut refs: Vec<(u32, Span)> = Vec::new();
        let mut next: Option<i64> = Some(0);
        let mut failed = false;
        for m in b.members() {
            self.stmt.stmt_error = false;
            let line_span = m.node().span();
            let Some(t) = m.name() else {
                failed = true;
                continue;
            };
            let Ok(member) = self.enum_name_form(t, "a member's name") else {
                failed = true;
                continue;
            };
            let key = member.to_ascii_uppercase();
            if values.contains_key(&key) {
                self.error(t.span, format!("`{member}` is a member of `{name}` already"));
                failed = true;
                continue;
            }
            let value = match m.value() {
                Some(e) => match self.member_value(e, &values, &mut refs) {
                    Ok(v) => v,
                    Err(msg) => {
                        self.error(line_span, msg);
                        failed = true;
                        next = None;
                        continue;
                    }
                },
                None => match next {
                    Some(v) => v,
                    None => {
                        failed = true;
                        continue;
                    }
                },
            };
            if i32::try_from(value).is_err() {
                let msg = match m.value() {
                    Some(_) => format!("the value of `{member}`, {value}, is outside a `LONG`'s range"),
                    None => {
                        format!("the value of `{member}` would be {value}, one past the largest value a `LONG` holds")
                    }
                };
                self.error(line_span, msg);
                failed = true;
                next = None;
                continue;
            }
            if let Some(first) = members.iter().find(|x| i64::from(x.value) == value) {
                let first = first.name.clone();
                self.error(
                    line_span,
                    format!(
                        "`{member}` has the value {value}, as `{first}` has; two members of an enum cannot have one \
                         value"
                    ),
                );
                failed = true;
                next = Some(value + 1);
                continue;
            }
            values.insert(key, (value, qb64rust_base::to_u32(members.len())));
            next = Some(value + 1);
            members.push(EnumMember {
                name: member,
                value: i32::try_from(value).expect("in a `LONG`'s range, checked above"),
                span: t.span,
            });
        }
        let end_span = b.end().map_or(span, |e| e.node().span());
        self.stmt.stmt_error = false;
        if failed {
            return Err(super::Failed);
        }
        if members.is_empty() {
            return Err(self.error(end_span, format!("the enum `{name}` has no member")));
        }
        if !members.iter().any(|m| m.value == 0) {
            return Err(self.error(
                end_span,
                format!("the enum `{name}` needs a member with the value 0, which a new variable of it holds"),
            ));
        }
        let kind = crate::SymbolKind::Enum(id);
        self.stmt.names.push((kind, name_tok.span));
        self.prog.symbols.mark_declared(kind);
        for (i, m) in members.iter().enumerate() {
            let kind = crate::SymbolKind::EnumMember(id, qb64rust_base::to_u32(i));
            self.stmt.names.push((kind, m.span));
            self.prog.symbols.mark_declared(kind);
        }
        for (i, span) in refs {
            self.stmt.names.push((crate::SymbolKind::EnumMember(id, i), span));
        }
        self.prog.enums.push(Enum {
            name,
            members,
            span: name_tok.span,
        });
        self.enums_by_name.insert(upper, id);
        Ok(id)
    }

    /// The name of an enum or a member as written, which must have no type suffix and no dot (spec `language/enums`,
    /// "The form of the names").
    fn enum_name_form(&mut self, t: Tok, what: &str) -> R<String> {
        let word = self.text(t.span).to_vec();
        let shown = show_bytes(&word);
        if name_end(&word) != word.len() {
            return Err(self.error(t.span, format!("{what} has no type suffix: `{shown}`")));
        }
        if word.contains(&b'.') {
            return Err(self.error(t.span, format!("{what} has no dot: `{shown}`")));
        }
        Ok(shown)
    }

    /// The value after a member's `=` (spec `language/enums`, "Member values"): numbers, operators and the bare names
    /// of the block's earlier members (`earlier`, by name in capitals), computed exactly. A fraction, or a value of
    /// another form, is the error's message.
    fn member_value(
        &mut self,
        e: ast::Expr,
        earlier: &HashMap<String, (i64, u32)>,
        refs: &mut Vec<(u32, Span)>,
    ) -> Result<i64, String> {
        const FORM: &str = "a member's value is made of numbers, operators and the names of earlier members";
        let text = |c: &Self, s: Span| show_bytes(c.text(s));
        let fraction = |c: &Self| {
            format!(
                "the value `{}` is not a whole number; a member's value is a `LONG`, and none is rounded",
                text(c, e.node().span())
            )
        };
        let v: i128 = match e {
            ast::Expr::Literal(lit) => {
                let t = lit.token().ok_or(FORM)?;
                if t.kind != SyntaxKind::Number {
                    return Err(FORM.to_string());
                }
                if let Some(n) = self.next_in_base(t.span) {
                    let n = n.map_err(|_| "a member's value is too large")?;
                    return i64::try_from(n).map_err(|_| "a member's value is too large".to_string());
                }
                match crate::literal::number(self.text(t.span), false) {
                    Ok(crate::literal::NumLit::Int { value, .. }) => i128::from(value),
                    Ok(crate::literal::NumLit::Float { text: digits, .. }) => {
                        let f: f64 = digits
                            .trim_end_matches(['!', '#', 'f', 'F', 'l', 'L'])
                            .replace(['d', 'D'], "E")
                            .parse()
                            .map_err(|_| FORM.to_string())?;
                        if !f.is_finite() || f.abs() > 9.0e15 {
                            return Err("a member's value is too large".to_string());
                        }
                        if f.fract() != 0.0 {
                            return Err(fraction(self));
                        }
                        #[expect(
                            clippy::cast_possible_truncation,
                            reason = "a whole number below 2^53, checked above"
                        )]
                        let whole = f as i128;
                        whole
                    }
                    Err(_) => return Err(FORM.to_string()),
                }
            }
            ast::Expr::NameRef(n) => {
                let t = n.name().ok_or(FORM)?;
                let word = self.text(t.span);
                let key = show_bytes(word).to_ascii_uppercase();
                match earlier.get(&key) {
                    Some(&(v, i)) => {
                        refs.push((i, t.span));
                        i128::from(v)
                    }
                    None => {
                        return Err(format!(
                            "`{}` is no earlier member of this enum; {FORM}",
                            show_bytes(word)
                        ));
                    }
                }
            }
            ast::Expr::Paren(p) => i128::from(self.member_value(p.inner().ok_or(FORM)?, earlier, refs)?),
            ast::Expr::Prefix(p) => {
                let op = p.op().ok_or(FORM)?;
                let v = i128::from(self.member_value(p.operand().ok_or(FORM)?, earlier, refs)?);
                if op.kind == SyntaxKind::Minus {
                    -v
                } else if op.kind == SyntaxKind::Plus {
                    v
                } else if self.text(op.span).eq_ignore_ascii_case(b"NOT") {
                    !v
                } else {
                    return Err(FORM.to_string());
                }
            }
            ast::Expr::Bin(b) => {
                let op = b.op().ok_or(FORM)?;
                let l = i128::from(self.member_value(b.lhs().ok_or(FORM)?, earlier, refs)?);
                let r = i128::from(self.member_value(b.rhs().ok_or(FORM)?, earlier, refs)?);
                let word = show_bytes(self.text(op.span)).to_ascii_uppercase();
                match (op.kind, word.as_str()) {
                    (SyntaxKind::Plus, _) => l + r,
                    (SyntaxKind::Minus, _) => l - r,
                    (SyntaxKind::Star, _) => l * r,
                    (SyntaxKind::Slash | SyntaxKind::Backslash, _) | (_, "MOD") if r == 0 => {
                        return Err("a member's value divides by zero".to_string());
                    }
                    (SyntaxKind::Slash, _) => {
                        if l % r != 0 {
                            return Err(fraction(self));
                        }
                        l / r
                    }
                    (SyntaxKind::Backslash, _) => l / r,
                    (_, "MOD") => l % r,
                    (SyntaxKind::Caret, _) => {
                        if r < 0 {
                            if l.abs() == 1 {
                                if r % 2 == 0 { 1 } else { l }
                            } else {
                                return Err(fraction(self));
                            }
                        } else {
                            let exp = u32::try_from(r).map_err(|_| "a member's value is too large".to_string())?;
                            l.checked_pow(exp).ok_or("a member's value is too large")?
                        }
                    }
                    (_, "AND") => l & r,
                    (_, "OR") => l | r,
                    (_, "XOR") => l ^ r,
                    _ => return Err(FORM.to_string()),
                }
            }
            ast::Expr::Call(_)
            | ast::Expr::Field(_)
            | ast::Expr::Item(_)
            | ast::Expr::List(_)
            | ast::Expr::Interp(_)
            | ast::Expr::New(_)
            | ast::Expr::Nothing(_) => {
                return Err(FORM.to_string());
            }
        };
        i64::try_from(v).map_err(|_| "a member's value is too large".to_string())
    }

    /// `Hue.Red`: a name whose part before its first dot is an enum's is that enum's member, or the error that lists
    /// its members (spec `language/enums`, "Members are named with the enum's name"). `None` for any other name.
    pub(super) fn enum_member_use(&mut self, t: Tok) -> Option<R<Expr>> {
        let word = self.text(t.span).to_vec();
        // An enum of an imported module is named with the module's: `Shapes.Hue.Red`.
        let skip = self.module_prefix_len(&word);
        let dot = skip + word[skip..].iter().position(|&b| b == b'.')?;
        let id = self.enum_named(&show_bytes(&word[..dot]).to_ascii_uppercase())?;
        let rest = show_bytes(&word[dot + 1..]);
        let found = self
            .prog
            .enum_of(id)
            .member(&rest)
            .filter(|_| name_end(rest.as_bytes()) == rest.len());
        Some(match found {
            Some((i, _)) => {
                self.enum_member_names(id, i, t.span);
                Ok(self.member_expr(id, i, t.span))
            }
            None => {
                let e = self.prog.enum_of(id);
                let names: Vec<&str> = e.members.iter().map(|m| m.name.as_str()).collect();
                let msg = format!(
                    "`{}` is no member of the enum `{}`; its members are {}",
                    show_bytes(&word),
                    e.name,
                    names.join(", ")
                );
                Err(self.error(t.span, msg))
            }
        })
    }

    /// Whether `word` is named with an enum's name, `Hue.Red`, with no error made and the member not looked at:
    /// pass 1 lets it through as a bound that may be constant, and pass 2 reads it ([`Self::enum_member_use`]).
    pub(super) fn names_an_enum(&self, word: &[u8]) -> bool {
        let skip = self.module_prefix_len(word);
        word[skip..].iter().position(|&b| b == b'.').is_some_and(|d| {
            self.enum_named(&show_bytes(&word[..skip + d]).to_ascii_uppercase())
                .is_some()
        })
    }

    /// Records the two references of `Hue.Red` at `span`: the enum before the dot, the member after it (design D9
    /// of `extensions-switch-enum`).
    pub(super) fn enum_member_names(&mut self, id: EnumId, member: u32, span: Span) {
        let text = self.text(span);
        let skip = self.module_prefix_len(text);
        let dot = text[skip..].iter().position(|&b| b == b'.').map_or(0, |d| d + skip);
        let dot = qb64rust_base::to_u32(dot);
        let before = Span::new(span.file, span.start, span.start + dot);
        let after = Span::new(span.file, span.start + dot + 1, span.end);
        self.stmt.names.push((crate::SymbolKind::Enum(id), before));
        self.stmt.names.push((crate::SymbolKind::EnumMember(id, member), after));
    }

    /// An enum's name names nothing else of the program, with any suffix, nor is it the part before the first dot of
    /// another name (spec `language/enums`, "An enum belongs to the whole program"): an error at `t`, the name of a
    /// variable, a constant or a procedure, that names the enum's line, so that the enum is renamed. Also in a file
    /// with the extension off. `name` is in capitals, without its suffix.
    pub(super) fn enum_name_taken(&mut self, t: Tok, name: &str) -> R<()> {
        // In a file with `ENUM` on, its words name nothing of the program (spec `language/enums`, "The words of the
        // feature are reserved where it is on"). The parser lets `ENUMNAME$(` and `ENUMVALID(` through, as calls;
        // as the name of an array, a procedure or a label they are refused here.
        if let Some(spelling) = self.file_extensions(t.span.file).spelling(Feature::Enum) {
            let plain = match spelling {
                Spelling::Plain => Some(name),
                Spelling::Underscore => name.strip_prefix('_'),
            };
            if plain.is_some_and(|w| matches!(w, "ENUM" | "ENUMNAME" | "ENUMVALID")) {
                let shown = show_bytes(self.text(t.span));
                let keep = match spelling {
                    Spelling::Plain => "; to keep the name, write `$EXTENSIONS:_ENUM`",
                    Spelling::Underscore => "",
                };
                return Err(self.error(
                    t.span,
                    format!("`{shown}` is a reserved word in this file, since the extension `ENUM` is on{keep}"),
                ));
            }
        }
        self.module_name_taken(t, name, false)?;
        let head = name.split('.').next().unwrap_or(name);
        let Some(id) = self.enum_named(head) else {
            return Ok(());
        };
        let e = self.prog.enum_of(id);
        let (enum_name, at) = (e.name.clone(), e.span);
        let line = self.line(at);
        let file = self.map.file(at.file).name.clone();
        let where_ = if at.file == t.span.file {
            format!("line {line}")
        } else {
            format!("line {line} of {file}")
        };
        let shown = show_bytes(self.text(t.span));
        Err(self.error(
            t.span,
            format!(
                "`{shown}` has the name of the enum `{enum_name}` ({where_}); an enum's name names nothing else, so \
                 rename the enum or this name"
            ),
        ))
    }

    /// The language extensions on in a file: its tree's (design D3 of `extensions-switch-enum`).
    pub(super) fn file_extensions(&self, file: qb64rust_base::FileId) -> Extensions {
        self.program
            .trees
            .iter()
            .find(|t| t.file == file)
            .map_or(Extensions::OFF, |t| t.extensions)
    }

    /// Whether `name` is a reserved word where `span` stands, by its file's extensions
    /// ([`qb64rust_syntax::is_keyword_in`]: `LIST` is a name where `COLLECTIONS` is on).
    pub(super) fn keyword_at(&self, name: &str, span: qb64rust_base::Span) -> bool {
        qb64rust_syntax::is_keyword_in(name.as_bytes(), self.file_extensions(span.file))
    }

    /// The error of a statement `ENUM name` or `_ENUM name` in a file where that word is none (spec
    /// `language/enums`, "ENUM where it is no word of the language"): it names the `$EXTENSIONS` line that turns
    /// the word on, or the word the file's spelling has.
    pub(super) fn enum_word_off(&mut self, t: Tok, name: &str) -> super::Failed {
        let shown = show_bytes(self.text(t.span));
        let msg = match self.file_extensions(t.span.file).spelling(Feature::Enum) {
            None => format!(
                "`{shown}` is a language extension of QB64Rust, which this file does not turn on: add the line \
                 `$EXTENSIONS:{name}` before its first statement"
            ),
            Some(Spelling::Underscore) => format!(
                "`{shown}` is spelled `_ENUM` in this file, whose `$EXTENSIONS` line gives `ENUM` its underscore \
                 spelling"
            ),
            Some(Spelling::Plain) => format!(
                "`{shown}` is spelled `ENUM` in this file, whose `$EXTENSIONS` line gives `ENUM` its plain spelling"
            ),
        };
        self.error(t.span, msg)
    }

    /// Records the enum an `AS` clause names as a reference of its symbol, at the clause's type word.
    pub(super) fn enum_type_reference(&mut self, words: &[qb64rust_syntax::tree::Tok]) {
        if let Some(&t) = words.first() {
            let upper = show_bytes(self.text(t.span)).to_ascii_uppercase();
            if let Some(id) = self.enum_named(&upper) {
                self.stmt.names.push((crate::SymbolKind::Enum(id), t.span));
            }
        }
    }

    /// The enum a dimension of an array names, `DIM cash(Side)`: a bound that is one name, an enum's, with no
    /// suffix (spec `language/enums`, "An array declared by an enum"). Records the reference.
    pub(super) fn enum_dimension(&mut self, bound: ast::Expr) -> Option<(EnumId, Span)> {
        let ast::Expr::NameRef(n) = bound else {
            return None;
        };
        let t = n.name()?;
        let word = self.text(t.span);
        if name_end(word) != word.len() || word.contains(&b'.') {
            return None;
        }
        let id = self.enum_named(&show_bytes(word).to_ascii_uppercase())?;
        self.stmt.names.push((crate::SymbolKind::Enum(id), t.span));
        Some((id, t.span))
    }

    /// The enum of each dimension of an array; empty for an array declared by numbers only.
    pub(super) fn array_enums_of(&self, array: crate::VarId) -> Vec<Option<EnumId>> {
        self.array_enums.get(&array).cloned().unwrap_or_default()
    }

    /// The array `array` passed for the array parameter `param` (spec `language/enums`, "An array parameter declared
    /// by an enum" and "A plain array parameter does not resize an enum's array"). A parameter that names its
    /// dimensions takes an array of as many, with the same enum where it names one and numbers where it names
    /// `LONG`. A plain parameter takes any array; one declared by an enum is noted for
    /// [`Self::check_enum_array_resizes`], and so is a parameter passed on to it.
    pub(super) fn enum_array_arg(&mut self, array: crate::VarId, param: crate::VarId, span: Span) -> R<()> {
        let want = self.array_enums_of(param);
        let mut have = self.array_enums_of(array);
        if want.is_empty() {
            if have.iter().any(Option::is_some) {
                self.enum_plain_args.push((span, param));
            }
            if let crate::Storage::Param(_) = self.prog.var(array).storage {
                self.param_passes.push((array, param));
            }
            return Ok(());
        }
        let dims = self.prog.var(array).dim_count().unwrap_or(have.len());
        have.resize(dims.max(have.len()), None);
        let shown = show_bytes(self.text(span));
        let name_of = |c: &Self, e: Option<EnumId>| match e {
            Some(e) => format!("the enum `{}`", c.prog.enum_of(e).name),
            None => "numbers (`LONG`)".to_string(),
        };
        if have.len() != want.len() {
            let msg = format!(
                "`{shown}` has {} dimension(s), and the parameter names {}",
                have.len(),
                want.len()
            );
            return Err(self.error(span, msg));
        }
        if let Some(k) = (0..want.len()).find(|&k| want[k] != have[k]) {
            let msg = format!(
                "dimension {} of `{shown}` is indexed by {}, and the parameter's by {}",
                k + 1,
                name_of(self, have[k]),
                name_of(self, want[k])
            );
            return Err(self.error(span, msg));
        }
        Ok(())
    }

    /// After every body is checked: an array declared by an enum, passed to a plain parameter `a()` that a `REDIM` or
    /// an `ERASE` of its procedure resizes, directly or by passing it on to another such parameter, is an error at
    /// the argument that names that line (spec `language/enums`, "A plain array parameter does not resize an enum's
    /// array").
    pub(super) fn check_enum_array_resizes(&mut self) {
        let args = std::mem::take(&mut self.enum_plain_args);
        for (span, param) in args {
            let mut seen = std::collections::HashSet::new();
            let mut todo = vec![param];
            let mut found = None;
            while let Some(p) = todo.pop() {
                if !seen.insert(p) {
                    continue;
                }
                if let Some(&at) = self.param_resizes.get(&p) {
                    found = Some(at);
                    break;
                }
                todo.extend(
                    self.param_passes
                        .iter()
                        .filter(|(from, _)| *from == p)
                        .map(|(_, to)| *to),
                );
            }
            if let Some(at) = found {
                let line = self.line(at);
                let file = self.map.file(at.file).name.clone();
                let shown = show_bytes(self.text(span));
                self.stmt.stmt_error = false;
                self.error(
                    span,
                    format!(
                        "`{shown}` is declared by an enum, and the parameter it is passed to is resized at line {line} \
                         of {file}, which would lose its enum; declare the parameter by the enum, as `a(Side)`"
                    ),
                );
            }
        }
    }

    /// Notes that an array parameter is resized by a `REDIM` or an `ERASE` at `span`
    /// ([`Self::check_enum_array_resizes`]).
    pub(super) fn note_param_resize(&mut self, array: crate::VarId, span: Span) {
        if let crate::Storage::Param(_) = self.prog.var(array).storage
            && self.array_enums_of(array).is_empty()
        {
            self.param_resizes.entry(array).or_insert(span);
        }
    }

    /// The enums an array parameter names between its parentheses, `a(Side)` or `l(Side, LONG)`, in a file with
    /// the extension `ENUM` on (spec `language/enums`, "An array parameter declared by an enum"): one per
    /// dimension, `None` for `LONG`. Empty for any other parameter, whose parentheses say nothing (QB64pe skips
    /// them).
    pub(super) fn param_enums(&mut self, param: ast::Param) -> R<Vec<Option<EnumId>>> {
        let span = param.node().span();
        if !self.file_extensions(span.file).is_on(Feature::Enum) {
            return Ok(Vec::new());
        }
        let tokens: Vec<Tok> = param
            .node()
            .child_tokens()
            .skip_while(|t| t.kind != SyntaxKind::LParen)
            .skip(1)
            .take_while(|t| t.kind != SyntaxKind::RParen)
            .collect();
        let items: Vec<Vec<Tok>> = tokens
            .split(|t| t.kind == SyntaxKind::Comma)
            .map(<[Tok]>::to_vec)
            .collect();
        let word = |c: &Self, item: &[Tok]| match item {
            [t] if t.kind == SyntaxKind::Ident => Some(show_bytes(c.text(t.span)).to_ascii_uppercase()),
            _ => None,
        };
        let any_enum = items
            .iter()
            .any(|i| word(self, i).is_some_and(|w| self.enum_named(&w).is_some()));
        let all_long = !items.is_empty() && items.iter().all(|i| word(self, i).as_deref() == Some("LONG"));
        if all_long {
            let name = param.name().map_or(String::new(), |t| show_bytes(self.text(t.span)));
            return Err(self.error(
                span,
                format!("a parameter that names no enum is written `{name}()`: it takes an array of any dimensions"),
            ));
        }
        if !any_enum {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for item in &items {
            match word(self, item) {
                Some(w) if w == "LONG" => out.push(None),
                Some(w) => match self.enum_named(&w) {
                    Some(id) => {
                        self.stmt.names.push((crate::SymbolKind::Enum(id), item[0].span));
                        out.push(Some(id));
                    }
                    None => {
                        return Err(self.error(
                            item[0].span,
                            format!("`{w}` is no enum: each dimension of the parameter is an enum or `LONG`"),
                        ));
                    }
                },
                None => {
                    let at = item.first().map_or(span, |t| t.span);
                    return Err(self.error(at, "each dimension of the parameter is an enum or `LONG`"));
                }
            }
        }
        Ok(out)
    }

    /// A call that is a lookup in an enum's members (design D8 of `extensions-switch-enum`): `Hue(n)` and
    /// `Hue(name$)` in any file, and `ENUMNAME$(c)` and `ENUMVALID(Hue, n)` (or their underscore spelling) in a
    /// file with the extension on. `None` for any other call.
    pub(super) fn enum_call(
        &mut self,
        node: ast::CallExpr,
        t: Tok,
        name: &str,
        suffix: Option<Ty>,
        span: Span,
    ) -> Option<R<Expr>> {
        if suffix.is_none()
            && let Some(id) = self.enum_named(name)
        {
            self.stmt.names.push((crate::SymbolKind::Enum(id), t.span));
            return Some(self.enum_conversion(node, id, span));
        }
        let under = match self.file_extensions(t.span.file).spelling(Feature::Enum)? {
            Spelling::Plain => "",
            Spelling::Underscore => "_",
        };
        let word = name.strip_prefix(under)?;
        match (word, suffix) {
            ("ENUMNAME", Some(Ty::Str)) => Some(self.enum_name_fn(node, span)),
            ("ENUMVALID", None) => Some(self.enum_valid_fn(node, span)),
            _ => None,
        }
    }

    /// The one argument of a lookup function, or the error that it takes one.
    fn one_enum_arg<'n>(&mut self, node: ast::CallExpr<'n>, what: &str, span: Span) -> R<ast::Expr<'n>> {
        let args = self.present_args(node.arg_list())?;
        match args[..] {
            [a] => Ok(a),
            _ => Err(self.error(span, format!("{what} takes one argument"))),
        }
    }

    /// `Hue(n)` or `Hue(name$)` (spec `language/enums`, "From a number to an enum value" and "A member's name as a
    /// string, and back"): an integer of any type compared exactly, or a string compared letter case ignored. A
    /// constant argument is looked up here, and one that names no member is a compile error.
    fn enum_conversion(&mut self, node: ast::CallExpr, id: EnumId, span: Span) -> R<Expr> {
        let name = self.prog.enum_of(id).name.clone();
        let a = self.one_enum_arg(node, &format!("`{name}(…)`"), span)?;
        let arg = self.expr(a)?;
        let shown = show_bytes(self.text(arg.span));
        let result = |kind| Expr {
            span,
            ty: Ty::I32,
            qb: Ty::Enum(id),
            kind,
        };
        if arg.ty == Ty::Str {
            if let ExprKind::Str(bytes) = &arg.kind {
                let text = show_bytes(bytes);
                return match self.prog.enum_of(id).member(&text) {
                    Some((_, m)) if m.name.len() == text.len() => Ok(result(ExprKind::Int(i64::from(m.value)))),
                    _ => Err(self.error(arg.span, format!("no member of the enum `{name}` is named {shown}"))),
                };
            }
            return Ok(result(ExprKind::EnumLookup {
                id,
                op: crate::EnumOp::FromName,
                arg: Box::new(arg),
            }));
        }
        let (op, arg) = self.enum_number_arg(arg, &|x| format!("{name}({x})"))?;
        if let ExprKind::Int(v) = arg.kind {
            // An unsigned value above `_INTEGER64`'s range is held as a negative one: it is no member's.
            let value = (op == crate::EnumOp::FromNumber || v >= 0).then_some(v);
            return match value.and_then(|v| self.prog.enum_of(id).of_value(v)) {
                Some(m) => Ok(result(ExprKind::Int(i64::from(m.value)))),
                None => Err(self.error(
                    arg.span,
                    format!("no member of the enum `{name}` has the value {shown}"),
                )),
            };
        }
        Ok(result(ExprKind::EnumLookup {
            id,
            op,
            arg: Box::new(arg),
        }))
    }

    /// The number argument of a conversion or of `ENUMVALID`, widened to 64 bits: `_INTEGER64` for a signed integer,
    /// `_UNSIGNED _INTEGER64` for an unsigned one. A float is the error that names `CLNG`, so that no value is
    /// rounded (spec `language/enums`, "A number with a fraction").
    /// `call` writes the call around an argument's text: `Hue(…)` or `ENUMVALID(Hue, …)`.
    fn enum_number_arg(&mut self, arg: Expr, call: &dyn Fn(&str) -> String) -> R<(crate::EnumOp, Expr)> {
        let shown = show_bytes(self.text(arg.span));
        if arg.ty.is_float() {
            let (form, rounded) = (call("…"), call(&format!("CLNG({shown})")));
            return Err(self.error(
                arg.span,
                format!("`{shown}` is no whole number: `{form}` takes an integer, so round it first, as `{rounded}`"),
            ));
        }
        if arg.ty.is_unsigned() {
            Ok((crate::EnumOp::FromUnsigned, self.store(arg, Ty::U64)?))
        } else {
            Ok((crate::EnumOp::FromNumber, self.store(arg, Ty::I64)?))
        }
    }

    /// `ENUMNAME$(c)` (spec `language/enums`, "A member's name as a string, and back").
    fn enum_name_fn(&mut self, node: ast::CallExpr, span: Span) -> R<Expr> {
        let a = self.one_enum_arg(node, "`ENUMNAME$`", span)?;
        let arg = self.expr_or_enum(a)?;
        let Ty::Enum(id) = arg.qb else {
            let shown = show_bytes(self.text(arg.span));
            return Err(self.error(arg.span, format!("`ENUMNAME$` takes a value of an enum, not `{shown}`")));
        };
        Ok(Expr {
            span,
            ty: Ty::Str,
            qb: Ty::Str,
            kind: ExprKind::EnumLookup {
                id,
                op: crate::EnumOp::Name,
                arg: Box::new(Expr { qb: Ty::I32, ..arg }),
            },
        })
    }

    /// `ENUMVALID(Hue, n)` (spec `language/enums`, "Whether a number is a member's value").
    fn enum_valid_fn(&mut self, node: ast::CallExpr, span: Span) -> R<Expr> {
        let args = self.present_args(node.arg_list())?;
        let [first, number] = args[..] else {
            return Err(self.error(span, "`ENUMVALID` takes an enum's name and a number"));
        };
        let named = if let ast::Expr::NameRef(n) = first {
            n.name()
        } else {
            None
        };
        let id = named.and_then(|t| {
            let word = self.text(t.span);
            let id = self.enum_named(&show_bytes(word).to_ascii_uppercase())?;
            self.stmt.names.push((crate::SymbolKind::Enum(id), t.span));
            Some(id)
        });
        let Some(id) = id else {
            let shown = show_bytes(self.text(first.node().span()));
            return Err(self.error(first.node().span(), format!("`{shown}` is no enum's name")));
        };
        let name = self.prog.enum_of(id).name.clone();
        let arg = self.expr(number)?;
        if arg.ty == Ty::Str {
            return Err(self.error(arg.span, "`ENUMVALID` takes a number"));
        }
        let (op, arg) = self.enum_number_arg(arg, &|x| format!("ENUMVALID({name}, {x})"))?;
        let op = if op == crate::EnumOp::FromUnsigned {
            crate::EnumOp::ValidUnsigned
        } else {
            crate::EnumOp::Valid
        };
        Ok(Expr {
            span,
            ty: Ty::I32,
            qb: Ty::I32,
            kind: ExprKind::EnumLookup {
                id,
                op,
                arg: Box::new(arg),
            },
        })
    }

    /// The enum of a name in capitals, without suffix.
    pub(super) fn enum_named(&self, upper: &str) -> Option<EnumId> {
        self.enums_by_name.get(upper).copied()
    }

    /// The value `e` of a [`Use::Enum`] check where a value of the enum `want` is expected, as a plain `LONG` from
    /// here on; an error at it that names both types when it is of another type (spec `language/enums`, "A value of
    /// another type is refused").
    pub(super) fn enum_value(&mut self, e: Expr, want: EnumId) -> R<Expr> {
        let name = self.prog.enum_of(want).name.clone();
        let shown = show_bytes(self.text(e.span));
        if let Ty::Enum(id) = e.qb {
            if id == want {
                return Ok(Expr { qb: Ty::I32, ..e });
            }
            let other = self.prog.enum_of(id).name.clone();
            return Err(self.error(
                e.span,
                format!("`{shown}` is of the enum `{other}`, where a value of the enum `{name}` is expected"),
            ));
        }
        if e.ty.is_numeric() {
            return Err(self.error(
                e.span,
                format!(
                    "`{shown}` is a number, where a value of the enum `{name}` is expected; `{name}({shown})` gives the \
                     member of that value"
                ),
            ));
        }
        Err(self.error(
            e.span,
            format!(
                "`{shown}` is a string, where a value of the enum `{name}` is expected; `{name}({shown})` gives the \
                 member of that name"
            ),
        ))
    }

    /// An index of a dimension the enum `want` declares ([`Self::enum_value`]), with the error that names the
    /// conversion for a number (spec `language/enums`, "A number as the index").
    pub(super) fn enum_index(&mut self, e: Expr, want: EnumId) -> R<Expr> {
        if !matches!(e.qb, Ty::Enum(_)) && e.ty.is_numeric() {
            let name = self.prog.enum_of(want).name.clone();
            let shown = show_bytes(self.text(e.span));
            return Err(self.error(
                e.span,
                format!(
                    "this dimension is declared by the enum `{name}`, so its index is a value of `{name}`, not the \
                     number `{shown}`; `{name}({shown})` gives the member of that value"
                ),
            ));
        }
        if let Ty::Enum(other) = e.qb
            && other != want
        {
            let (name, other) = (
                self.prog.enum_of(want).name.clone(),
                self.prog.enum_of(other).name.clone(),
            );
            let shown = show_bytes(self.text(e.span));
            return Err(self.error(
                e.span,
                format!("`{shown}` is of the enum `{other}`, and this dimension is declared by the enum `{name}`"),
            ));
        }
        self.enum_value(e, want)
    }

    /// The error for an enum's value where no rule takes one (spec `language/enums`, "A value of another type is
    /// refused"): it names the enum, and the functions that give its number and its name.
    pub(super) fn enum_refused(&mut self, e: &Expr) -> super::Failed {
        let Ty::Enum(id) = e.qb else {
            unreachable!("an enum's value");
        };
        let name = self.prog.enum_of(id).name.clone();
        let shown = show_bytes(self.text(e.span));
        self.error(
            e.span,
            format!(
                "`{shown}` is a value of the enum `{name}`, which is no number and no string here; `CLNG({shown})` \
                 gives its number and `ENUMNAME$({shown})` its name"
            ),
        )
    }

    /// [`Self::expr_as`] for a value that may be of an enum: [`Use::Enum`].
    pub(super) fn expr_or_enum(&mut self, node: ast::Expr) -> R<Expr> {
        self.expr_as(node, Use::Enum)
    }

    /// [`Self::expr_as`] for a value that may be of an enum or a reference to a shared record: [`Use::Any`].
    pub(super) fn expr_or_ref(&mut self, node: ast::Expr) -> R<Expr> {
        self.expr_as(node, Use::Any)
    }

    /// An expression of the member `member` of the enum `id`: a `LONG` literal believed of the enum.
    pub(super) fn member_expr(&self, id: EnumId, member: u32, span: Span) -> Expr {
        let value = self.prog.enum_of(id).members[member as usize].value;
        Expr {
            span,
            ty: Ty::I32,
            qb: Ty::Enum(id),
            kind: ExprKind::Int(i64::from(value)),
        }
    }
}
