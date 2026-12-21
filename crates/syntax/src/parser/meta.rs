//! Metacommands and metacommand comments. Every `$…` line is one `MetaStmt`; the preprocessor's lines (`$IF`,
//! `$ELSEIF`, `$ELSE`, `$END IF`, `$LET`, `$ERROR`) are evaluated here, in file order, with the parser's
//! [`PpState`](crate::pp::PpState) (design D8). A branch that is not taken becomes one `InactiveCode` node.
//!
//! An open `$IF` is an entry on the block stack, as in the old compiler (`qb64pe.bas` 3430–3470: `$IF` pushes a
//! control level and `$END IF` pops the top one, measured M6): blocks and `$IF`s must nest properly. A block closer
//! that meets an open `$IF` (`blocks.rs`) and a `$ELSE`/`$ELSEIF`/`$END IF` that meets an open block are errors;
//! procedure headers and `EXIT` look past `$IF` entries.

use super::Parser;
use super::blocks::Block;
use crate::SyntaxKind::*;
use crate::library::{self, Descriptor};
use crate::meta::comment_directives;
use crate::pp::{Directive, directive, meta_line, meta_settings};
use crate::program::{LoadError, UsedLibrary};
use qb64rust_base::show_bytes;

/// A metacommand line as a `MetaStmt`. Returns true when it also took its line end (an inactive branch follows,
/// which it put into an `InactiveCode` node).
pub(crate) fn metacommand(p: &mut Parser) -> bool {
    let span = p.current_span();
    let text = p.nth_text(0);
    let d = directive(text);
    // The two line rules hold for every metacommand (measured, `verification\v26_x13`, `x23`, `x36`, `x40`–`x49`):
    // the old compiler takes a line for a metacommand only when `$` is its first byte after the blanks, and its
    // line reader rejects a `$` further on ("Unexpected character on line"). A line that breaks one is no
    // metacommand: a `$IF` opens no level, and `sema` skips the statement for its error. `$ERROR` after a colon
    // keeps its own error.
    let fault = if p.after_colon() && !matches!(d, Directive::Error(_)) {
        Some("a metacommand must stand at the start of a line")
    } else if p.tab_before() {
        Some("a metacommand must not have a tab before it")
    } else {
        None
    };
    if let Some(msg) = fault {
        p.error(msg);
        p.start_node(MetaStmt);
        p.bump();
        p.finish_node();
        return false;
    }
    p.start_node(MetaStmt);
    p.bump();
    p.finish_node();
    let result = match d {
        Directive::Other => {
            let line = meta_line(text);
            if line == b"$INCLUDEONCE" {
                // Later inclusions of this file are empty (`qb64pe.bas` 3141–3165, measured M7). With a tab or
                // a word after it the line is an error, which `sema` reports (`verification\v26_x59`, `x61`).
                p.inc.once.insert(p.file);
            }
            if library::is_use_library(&line) {
                if p.module_line.is_some() {
                    // OpenSpec change `modules`, design D9: the library's names would be the module's.
                    p.error_at(span, "modules do not support `$USELIBRARY` yet");
                } else {
                    p.use_library(text, span);
                }
            }
            if crate::extensions::is_extensions_line(&line) {
                p.extensions_line(text, span);
            }
            if crate::strings::is_strings_line(&line) {
                p.strings_line(text, span);
            }
            // The metacommands that set a precompiler flag (design D7 of `m2-console-screenhide`).
            for &(feature, value) in meta_settings(&line) {
                p.pp.met(feature, value);
            }
            Ok(())
        }
        Directive::Malformed(msg) if msg.contains("$ELSEIF") => Err(msg.to_string()),
        Directive::If(_) | Directive::Malformed(_) => {
            // The level is opened even when the line has an error (as in the old compiler, which counts it before
            // evaluating), so its `$END IF` gets no error of its own; its code is then compiled.
            let r = match d {
                Directive::If(cond) => {
                    p.flag_condition(&cond, span);
                    p.pp.open_if(&cond)
                }
                Directive::Malformed(msg) => Err(msg.to_string()),
                _ => Ok(()),
            };
            if r.is_err() {
                p.pp.open_broken();
            }
            p.push_block(Block::PpIf, span);
            p.pp_ifs.push((span, false));
            r
        }
        Directive::ElseIf(cond) => {
            p.pp_branch(span);
            p.flag_condition(&cond, span);
            p.pp.else_if(&cond)
        }
        Directive::Else => {
            p.pp_branch(span);
            p.pp.else_()
        }
        Directive::EndIf => {
            let r = p.pp.end_if();
            if r.is_ok() {
                p.pp_end(span);
            }
            r
        }
        Directive::Let(text) => p.pp.let_(&text),
        Directive::Error(text) => Err(format!("`$ERROR`: {}", show_bytes(&text))),
    };
    if let Err(msg) = result {
        p.error_at(span, msg);
    }
    if p.pp.active() {
        return false;
    }
    // The branch is not taken: its lines up to the next `$ELSEIF`, `$ELSE` or `$END IF` of this level.
    if p.at(Newline) {
        p.bump();
    }
    inactive_code(p);
    true
}

/// A metacommand comment (`'$INCLUDE:'x.bi'`) as a statement of its own; `sema` reads its other directives. An
/// `$INCLUDE` in it includes the file right after it (a comment ends its line, so that is after the line, as in
/// the old compiler).
pub(crate) fn meta_comment(p: &mut Parser) {
    let span = p.current_span();
    let include = comment_directives(p.nth_text(0)).ok().and_then(|d| d.include);
    p.start_node(MetaCommentStmt);
    p.bump();
    p.finish_node();
    if let Some(name) = include {
        if p.module_line.is_some() {
            // OpenSpec change `modules`, design D9: whether the included names are the module's hidden ones is
            // not decided yet. The file is not read.
            p.error_at(span, "modules do not support `$INCLUDE` yet");
        } else {
            p.include(&name, span);
        }
    }
}

/// How deep files may include each other (the old compiler's limit, "Too many indwelling INCLUDE files", M7).
const MAX_INCLUDE_DEPTH: u32 = 100;

/// The tokens of an inactive branch, up to (not including) the `$ELSEIF`, `$ELSE` or `$END IF` that ends it, or
/// the end of the file. Other lines are not looked at, but the old compiler's prepass checks the preprocessor lines
/// of nested `$IF`s there too (`qb64pe.bas` 1836–1892, before its skip test; measured: `$IF` without `THEN`, a
/// duplicate operator and a second `$ELSE` are errors in an inactive branch): their conditions are evaluated for
/// errors only, and every `$IF` line opens a level, also one without `THEN`. `$LET` and `$ERROR` there are skipped,
/// as in the old compiler. A metacommand after a colon or a tab is no metacommand for the prepass either: it is
/// skipped text, which ends no branch and is no error (measured, `verification\v26_x50`, `x57`).
fn inactive_code(p: &mut Parser) {
    p.start_node(InactiveCode);
    // Per nested `$IF`: whether it had its `$ELSE`.
    let mut nested: Vec<bool> = Vec::new();
    while let Some(k) = p.current() {
        if k == Metacommand && !p.after_colon() && !p.tab_before() {
            let span = p.current_span();
            let d = directive(p.nth_text(0));
            let error = match (&d, nested.last_mut()) {
                (Directive::EndIf | Directive::Else | Directive::ElseIf(_), None) => break,
                // Malformed `$ELSEIF` of this level: `metacommand` reports it.
                (Directive::Malformed(msg), None) if msg.contains("$ELSEIF") => break,
                (Directive::EndIf, Some(_)) => {
                    nested.pop();
                    None
                }
                (Directive::Else, Some(has_else)) => {
                    let again = std::mem::replace(has_else, true);
                    again.then(|| "this `$IF` already has an `$ELSE`".to_string())
                }
                (Directive::ElseIf(cond), Some(has_else)) => {
                    if *has_else {
                        Some("`$ELSEIF` cannot follow `$ELSE`".to_string())
                    } else {
                        nested_condition_error(p, cond)
                    }
                }
                (Directive::Malformed(msg), Some(_)) if msg.contains("$ELSEIF") => Some(msg.to_string()),
                (Directive::If(cond), _) => {
                    nested.push(false);
                    nested_condition_error(p, cond)
                }
                (Directive::Malformed(msg), _) => {
                    nested.push(false);
                    Some(msg.to_string())
                }
                // Design D2 of `utf8-strings`: refused in either branch, so that a program is refused alike on
                // every platform (`$IF WIN` takes its branch only on Windows).
                (Directive::Other, _) if crate::strings::is_strings_line(&meta_line(p.nth_text(0))) => {
                    Some(STRINGS_IN_IF.to_string())
                }
                (Directive::Let(_) | Directive::Error(_) | Directive::Other, _) => None,
            };
            if let Some(msg) = error {
                // Each preprocessor line is a statement of its own: one error per line, not per branch.
                p.stmt_error = false;
                p.error_at(span, msg);
            }
        }
        p.bump();
    }
    p.eat_trivia();
    p.finish_node();
}

/// The error of a `$STRINGS` line between `$IF` and `$END IF`, in the branch taken or not.
const STRINGS_IN_IF: &str = "a `$STRINGS` line cannot stand between `$IF` and `$END IF`: the program's strings are \
                             chosen before the precompiler runs";

/// The error of a nested `$IF`/`$ELSEIF` condition in an inactive branch, if any (its value does not matter).
fn nested_condition_error(p: &Parser, cond: &[u8]) -> Option<String> {
    p.pp.eval(cond).err()
}

impl Parser<'_, '_> {
    /// Includes the file `name` (as written) at the include statement at `span` (design D9): loaded through the
    /// loader (which resolves the path), parsed at once as a tree of its own with the preprocessor state as it is
    /// here, which it then hands back. A file that held `$INCLUDEONCE` is not included again. The blocks open here
    /// go on in it, and those it leaves open go on here (design D8 of `m4-statements-metacommands`, `blocks.rs`).
    fn include(&mut self, name: &[u8], span: qb64rust_base::Span) {
        let shown = show_bytes(name);
        if self.inc.depth >= MAX_INCLUDE_DEPTH {
            let here = self.inc.map.file(self.file).name.clone();
            let msg = format!("`$INCLUDE` nested more than {MAX_INCLUDE_DEPTH} files deep (in `{here}`)");
            self.error_at(span, msg);
            return;
        }
        let file = match self.inc.loader.load(self.inc.map, self.file, name) {
            Ok(f) => f,
            Err(LoadError::NotFound) => {
                self.error_at(span, format!("included file `{shown}` not found"));
                return;
            }
            Err(LoadError::Unreadable(e)) => {
                self.error_at(span, format!("cannot read the included file `{shown}`: {e}"));
                return;
            }
        };
        if self.inc.once.contains(&file) {
            return;
        }
        let id = self.inc.next_tree();
        self.inc.includes.insert((self.tree, span.start), id);
        let bytes = self.inc.map.file(file).bytes.clone();
        let depth = self.pp.depth();
        let saved = self.pp.start_tracking();
        let pp = std::mem::take(&mut self.pp);
        // The open blocks go on in the included file, as the old compiler reads included text (design D8 of
        // `m4-statements-metacommands`); inside a single-line `IF` none does.
        let handed: Vec<_> = if self.blocks.iter().any(|o| o.is_line_if()) {
            Vec::new()
        } else {
            self.blocks
                .iter()
                .filter(|o| !o.is_pp_if())
                .map(|o| o.outside())
                .collect()
        };
        self.inc.depth += 1;
        let (tree, pp, open) = super::parse_tree_with(id, file, &bytes, pp, self.inc, true, handed.clone());
        self.inc.depth -= 1;
        self.pp = pp;
        let low = self.pp.stop_tracking(saved);
        self.inc.trees[id.0 as usize] = Some(tree);
        // Those it did not close stay as they were (a prefix of what was handed in); the rest of what is open at
        // its end it opened, and is open here after the ones it closed.
        let still = handed.iter().zip(&open).take_while(|(a, b)| a.key() == b.key()).count();
        self.closed_elsewhere = handed.len() - still;
        self.left_open = open[still..].to_vec();
        for (mine, theirs) in self.blocks.iter_mut().filter(|o| !o.is_pp_if()).zip(&open[..still]) {
            mine.take_state(theirs);
        }
        self.pp_ifs_closed_elsewhere(depth.saturating_sub(low));
    }

    /// A `$EXTENSIONS` line (design D3 of `extensions-switch-enum`): its items applied to the file's set, or its
    /// error at the line. Below the file's first statement it is an error and changes nothing (spec
    /// `compiler/extensions`, "Where the line stands").
    fn extensions_line(&mut self, text: &[u8], span: qb64rust_base::Span) {
        if self.took_statement {
            self.error_at(
                span,
                "a `$EXTENSIONS` line must stand before the file's first statement",
            );
            return;
        }
        match crate::extensions::read_line(text.trim_ascii(), self.extensions) {
            Ok(set) => self.extensions = set,
            Err(msg) => self.error_at(span, msg),
        }
    }

    /// A `$STRINGS` line (spec `language/unicode-strings`, "The $STRINGS line"; design D2 of `utf8-strings`): where
    /// it stands and what it names. The program's value was read before the parse ([`crate::strings::strings_line`]),
    /// which passes over the lines this refuses. A line outside the main file is `sema`'s error.
    fn strings_line(&mut self, text: &[u8], span: qb64rust_base::Span) {
        if self.took_statement {
            self.error_at(span, "a `$STRINGS` line must stand before the file's first statement");
            return;
        }
        if !self.pp_ifs.is_empty() {
            self.error_at(span, STRINGS_IN_IF);
            return;
        }
        match crate::strings::read_line(text.trim_ascii()) {
            Ok(strings) => match self.strings_line {
                None => self.strings_line = Some((strings, span)),
                Some((first, at)) if first != strings => {
                    let line = 1 + self.bytes[..at.start as usize].iter().filter(|&&b| b == b'\n').count();
                    self.error_at(
                        span,
                        format!("this `$STRINGS` line names another encoding than the one on line {line}"),
                    );
                }
                Some(_) => {}
            },
            Err(msg) => self.error_at(span, msg),
        }
    }

    /// `$USELIBRARY:'author/library'` (design D7 of `m4-builtins-remaining`; `qb64pe.bas` 1915–1976; measured,
    /// `verification\v58_u00`–`u26`): the name between the line's first two `'`, the descriptor under the compiler
    /// root and the files its three keys name, each of which must exist, else the old compiler's error at the line
    /// ("Expected $USELIBRARY:'author/library'", "Library descriptor for '…' not found", "Library source for '…'
    /// not found (<key>)"). A library not registered yet by this name from this file and line is added to the list
    /// the rounds share, and the program is parsed again with its files in it ([`crate::pp::Round::again`]); the
    /// same line in a later round adds nothing and reads nothing (its files are in the map already).
    fn use_library(&mut self, text: &[u8], span: qb64rust_base::Span) {
        let Some(name) = library::library_name(text).filter(|n| !n.is_empty()) else {
            self.error_at(
                span,
                "`$USELIBRARY` needs a library name in quotes: `$USELIBRARY:'author/library'`",
            );
            return;
        };
        let line = qb64rust_base::to_u32(
            self.bytes[..span.start as usize]
                .iter()
                .filter(|&&b| b == b'\n')
                .count(),
        ) + 1;
        let needy = (self.file, line);
        if self.inc.libraries.iter().any(|l| l.name == name && l.needy == needy) {
            return;
        }
        let shown = show_bytes(&name);
        let desc = match self.inc.loader.library(&name) {
            Ok(text) => Descriptor::parse(&text),
            Err(LoadError::NotFound) => {
                let place = if self.inc.loader.searches_dependencies() {
                    "in the project's dependencies or under the compiler root"
                } else {
                    "under the compiler root"
                };
                let mut msg =
                    format!("no descriptor of the library `{shown}` {place} (`libraries/descriptors/{shown}.ini`)");
                // A dependency that cannot be searched may be the one that holds it (design D5 of
                // `project-dependencies`).
                for why in self.inc.loader.unfetched() {
                    msg.push_str("; ");
                    msg.push_str(&why);
                }
                self.error_at(span, msg);
                return;
            }
            Err(LoadError::Unreadable(e)) => {
                self.error_at(
                    span,
                    format!("cannot read the descriptor of the library `{shown}`: {e}"),
                );
                return;
            }
        };
        let mut files = [None, None, None];
        for (k, (key, file)) in desc.files().into_iter().enumerate() {
            let Some(file) = file else {
                continue;
            };
            let path = library::file_path(&name, file);
            match self.inc.loader.load_root(self.inc.map, &path) {
                Ok(id) => files[k] = Some(id),
                Err(LoadError::NotFound) => {
                    let msg = format!(
                        "the file `{}` of the library `{shown}` is not under the compiler root (`{key}` of its \
                         descriptor)",
                        show_bytes(file)
                    );
                    self.error_at(span, msg);
                    return;
                }
                Err(LoadError::Unreadable(e)) => {
                    let msg = format!(
                        "cannot read the file `{}` of the library `{shown}`: {e}",
                        show_bytes(file)
                    );
                    self.error_at(span, msg);
                    return;
                }
            }
        }
        self.inc.libraries.push(UsedLibrary {
            name,
            needy,
            top: files[0],
            after_main: files[1],
            bottom: files[2],
        });
        self.inc.libraries_added = true;
    }

    /// The included file closed `closed` open `$IF`s (its `$END IF` found none of them in its own file): the
    /// innermost ones of this file, as far as this file has them (the rest belong to a file including this one,
    /// which sees the same when this file is done). Marked like a `$IF` an included file leaves open (design D4):
    /// a `$IF` and its `$END IF` in two files are not supported yet.
    fn pp_ifs_closed_elsewhere(&mut self, closed: usize) {
        for _ in 0..closed {
            let Some((span, crossed)) = self.pp_ifs.pop() else {
                return;
            };
            self.block_unsupported(span, "a `$IF` closed in another file");
            if !crossed {
                self.remove_last_pp_if();
            }
        }
    }

    /// Before the condition of the `$IF` or `$ELSEIF` at `span` is evaluated: when it names a precompiler flag
    /// that has another value here than at the first line of the round, the old compiler's two passes read the
    /// line differently (design D7 of `m2-console-screenhide`; measured, `verification\v26_x27`, `x34`). The line
    /// is noted; the branch is chosen by the value here, as the first pass chooses it. In a round that is not the
    /// last the note is thrown away with the tree; in the last one `sema` marks the line "not supported yet".
    fn flag_condition(&mut self, cond: &[u8], span: qb64rust_base::Span) {
        if self.pp.flag_condition(cond) {
            self.inc.passes_disagree.insert((self.tree, span.start));
        }
    }

    /// The current token follows a `:` on its line (the lexer starts a metacommand there too).
    fn after_colon(&self) -> bool {
        self.last_kind == Some(Colon)
    }

    /// A tab stands among the blanks right before the current token. The old compiler's `LTRIM$` takes spaces
    /// only, so a metacommand there is not the first thing on its line.
    fn tab_before(&self) -> bool {
        let start = self.current_span().start as usize;
        self.bytes[..start]
            .iter()
            .rev()
            .take_while(|&&b| b == b' ' || b == b'\t')
            .any(|&b| b == b'\t')
    }

    /// `$ELSE` or `$ELSEIF`: the `$IF` must be the innermost open entry.
    fn pp_branch(&mut self, span: qb64rust_base::Span) {
        if self.pp_ifs.last().is_some_and(|&(_, crossed)| !crossed) && !self.top_is_pp_if() {
            self.pp_crossing(span);
        }
    }

    /// `$END IF` (its `$IF` exists): pops the `$IF` entry, which must be the innermost one.
    fn pp_end(&mut self, span: qb64rust_base::Span) {
        let Some((_, crossed)) = self.pp_ifs.pop() else {
            // The `$IF` is in another file (an include): nothing of it is on this file's stack.
            return;
        };
        if crossed {
            return;
        }
        if !self.top_is_pp_if() {
            self.pp_crossing(span);
        }
        self.remove_last_pp_if();
    }

    /// A `$ELSE`/`$ELSEIF`/`$END IF` while a block opened after the `$IF` is still open.
    fn pp_crossing(&mut self, span: qb64rust_base::Span) {
        let words = match directive(self.text_of(span)) {
            Directive::EndIf => "$END IF",
            Directive::Else => "$ELSE",
            _ => "$ELSEIF",
        };
        let msg = match self.innermost_block() {
            Some((opener, closer, line)) => {
                format!("`{words}` while the `{opener}` on line {line} is still open; expected `{closer}` first")
            }
            None => format!("`{words}` does not match the open blocks"),
        };
        self.error_at(span, msg);
    }
}
