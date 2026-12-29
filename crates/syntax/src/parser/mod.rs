//! Recursive-descent parser over the token stream (design D4). Statement families have their own modules,
//! dispatched by the first token (FreeBASIC lesson L1).
//!
//! Recovery: at most one error per statement. After an error the rest of the statement (up to a line end, or a
//! `:` outside parentheses) goes into an `Error` node and parsing continues with the next statement. Procedures
//! and the other blocks share one statement loop and one stack of open blocks (`blocks.rs`); their recovery is
//! described there.

mod assign;
mod blocks;
mod call;
mod data;
mod decl;
mod errors;
mod expr;
mod flow;
mod io;
pub(crate) mod keywords;
mod meta;
mod module;
mod print;
mod proc;
mod template;

use crate::SyntaxKind::{self, *};
use crate::lexer::{Token, tokenize};
use crate::pp::PpState;
use crate::program::{Includer, Tree};
use crate::tree::{TreeBuilder, TreeId};
use qb64rust_base::{Diagnostic, Diagnostics, FileId, Span};

/// Parses one file on its own into tree `id`, with no included files (unit tests).
#[cfg(test)]
pub(crate) fn parse_tree(id: TreeId, file: FileId, bytes: &[u8]) -> Tree {
    let mut map = qb64rust_base::SourceMap::new();
    let mut loader = crate::NoLoader;
    let mut libraries = Vec::new();
    let mut inc = Includer::new(&mut map, &mut loader, &mut libraries);
    parse_tree_with(id, file, bytes, PpState::default(), &mut inc, false, Vec::new()).0
}

/// Parses one file into tree `id`, starting from preprocessor state `pp`; gives back the state the file leaves
/// (a `$LET` in an included file reaches the including one). Files it includes are parsed through `inc` as they
/// come (`meta.rs`); `included` says that this file is itself an included one.
pub(crate) fn parse_tree_with(
    id: TreeId,
    file: FileId,
    bytes: &[u8],
    pp: PpState,
    inc: &mut Includer<'_>,
    included: bool,
    outside: Vec<blocks::Open>,
) -> (Tree, PpState, Vec<blocks::Open>) {
    let tokens = tokenize(bytes);
    let project = inc.map.project_encoding(file);
    let (encoding, encoding_diags) = crate::encoding::scan(file, bytes, &tokens, project);
    let mut offsets = Vec::with_capacity(tokens.len() + 1);
    let mut o = 0u32;
    for t in &tokens {
        offsets.push(o);
        o += t.len;
    }
    offsets.push(o);
    let significant = (0..tokens.len()).filter(|&i| !tokens[i].kind.is_trivia()).collect();
    let mut p = Parser {
        file,
        bytes,
        tokens,
        offsets,
        significant,
        next_significant: 0,
        pos: 0,
        builder: TreeBuilder::default(),
        diags: Diagnostics::new(),
        stmt_error: false,
        carry_error: false,
        quiet: false,
        quiet_failed: false,
        last_kind: None,
        blocks: outside,
        closed_elsewhere: 0,
        left_open: Vec::new(),
        keep_open: false,
        line_if: 0,
        pending_next: None,
        after_line_number: usize::MAX,
        in_const: false,
        expr_nesting: 0,
        pp,
        pp_ifs: Vec::new(),
        redim_items: false,
        array_copy: false,
        op_dot: None,
        extensions: inc.map.project_extensions(file),
        took_statement: false,
        strings_line: None,
        first_statement: false,
        past_head: false,
        module_line: None,
        allow_feature_word: false,
        type_ends_at_in: false,
        inc,
        tree: id,
        included,
    };
    for d in encoding_diags {
        p.diags.push(d);
    }
    if let Some(form) = crate::binary::BinaryForm::of(bytes) {
        p.diags.push(Diagnostic::error(Span::new(file, 0, 0), form.message()));
    }
    p.source_file();
    // The blocks still open at the end: those the including file handed in and this file did not close, then
    // those opened here or in a file included here, which the including file may close (design D8 of
    // `m4-statements-metacommands`).
    let open = p.blocks.into_iter().filter(|o| !o.is_pp_if()).collect();
    let tree = Tree {
        id,
        file,
        green: p.builder.finish(),
        diagnostics: p.diags,
        encoding,
        extensions: p.extensions,
    };
    (tree, p.pp, open)
}

pub(crate) struct Parser<'a, 'h> {
    file: FileId,
    bytes: &'a [u8],
    tokens: Vec<Token>,
    offsets: Vec<u32>,
    /// Indices of the tokens that are not trivia, in order.
    significant: Vec<usize>,
    /// Index into `significant` of the first such token at or after `pos`.
    next_significant: usize,
    pos: usize,
    builder: TreeBuilder,
    diags: Diagnostics,
    /// An error was already reported for the current statement.
    stmt_error: bool,
    /// The next statement the loop looks at already has its error (a closer reported by an inner block, a nested
    /// `SUB` header), so `stmt_error` is not reset for it.
    carry_error: bool,
    /// Errors are not reported but only noted in `quiet_failed` (arguments of a call without `CALL`).
    quiet: bool,
    quiet_failed: bool,
    /// Kind of the last non-trivia token added to the tree.
    last_kind: Option<SyntaxKind>,
    /// The open blocks, innermost last (`blocks.rs`); those opened outside this file first.
    blocks: Vec<blocks::Open>,
    /// How many blocks open here the file just included closed (design D8 of `m4-statements-metacommands`): the
    /// statement loop ends them before the next statement.
    closed_elsewhere: usize,
    /// The blocks the file just included left open, outer first: open here after those it closed.
    left_open: Vec<blocks::Open>,
    /// The block whose function ends now stays open, for the including file ([`Self::pop_block`]).
    keep_open: bool,
    /// How many single-line `IF`s are open: inside one, the line end and `ELSE` end every statement.
    line_if: u32,
    /// `NEXT j, i` closed an inner `FOR` and still has this many `FOR` blocks to close (and its span).
    pending_next: Option<(u32, Span)>,
    /// Token index just after the last line number: a label may stand there (`10 lab: PRINT`).
    after_line_number: usize,
    /// Inside a `CONST` value, where the old compiler's evaluator also knows the operator `ROOT` (`studies\02` §7).
    in_const: bool,
    /// Expression nodes open around the one being parsed (`expr.rs`, [`Self::within_expr_depth`]). While an
    /// expression is built, its own place counts too: a node built there at height `h` reaches depth
    /// `expr_nesting + h - 1`. The statement is not counted, so a top-level expression's root has depth 1.
    expr_nesting: u32,
    /// The preprocessor's names and open `$IF` levels (`meta.rs`).
    pp: PpState,
    /// Per `$IF` opened in this file and still open: its span, and whether a block closer already crossed it
    /// (its entry then left the block stack, and its `$END IF` needs no error of its own).
    pp_ifs: Vec<(Span, bool)>,
    /// The items being parsed are a `REDIM`'s: a member array may stand there (`decl.rs`).
    redim_items: bool,
    /// The statement being parsed is an `_ARRAYCOPY`, where `TO` is part of the statement: a `TO` the parser does
    /// not expect is a plain syntax error there, which the old compiler reports too (design D2 of `m3-arraycopy`).
    array_copy: bool,
    /// The token index of the dot before the operation's name of an `OpStmt` being parsed (`assign.rs`): no
    /// parentheses after that name are taken as its index, so `grid[0].Insert (0), 5` has two arguments.
    op_dot: Option<usize>,
    /// The language extensions on in this file: the project's default, then the file's `$EXTENSIONS` lines
    /// (design D3 of `extensions-switch-enum`).
    extensions: qb64rust_base::extensions::Extensions,
    /// The file has had a statement: a `$EXTENSIONS` line may no longer stand. Blank lines, comments and
    /// metacommand lines do not count.
    took_statement: bool,
    /// The file's first good `$STRINGS` line: what it names, and where (design D2 of `utf8-strings`).
    strings_line: Option<(qb64rust_base::StringEncoding, Span)>,
    /// The statement being parsed is the file's first (`MODULE` must be).
    first_statement: bool,
    /// The file has had a statement other than `MODULE`, `EXPORT` and `IMPORT`: its head is over, and
    /// `EXPORT` and `IMPORT` may no longer stand (design D2 of `modules`).
    past_head: bool,
    /// The line of the file's `MODULE` statement, once it has one.
    module_line: Option<usize>,
    /// The next feature word bumped is the form's own (an `ENUM` block's opener or closer, the word of a
    /// `MODULE`, `EXPORT` or `IMPORT` statement), not a reserved name ([`Self::check_feature_word`]).
    allow_feature_word: bool,
    /// The type being read is that of a `FOR EACH` line's variable, whose words stop at `IN`.
    type_ends_at_in: bool,
    /// Loads and parses included files (`meta.rs`).
    inc: &'a mut Includer<'h>,
    /// This file's tree.
    tree: TreeId,
    /// This file is an included one: a block left open at its end may close in the including file (design D8 of
    /// `m4-statements-metacommands`).
    included: bool,
}

impl<'a> Parser<'a, '_> {
    // ---- token access (trivia skipped) ----

    /// Token index of the n-th non-trivia token ahead. Constant time, so that the look-ahead scans over a whole
    /// statement (`parens_then_eq`, `block_if_ahead`) stay linear in its length.
    fn nth_index(&self, n: usize) -> Option<usize> {
        self.significant.get(self.next_significant + n).copied()
    }

    /// Kind of the n-th non-trivia token ahead; `None` at the end of the file.
    fn nth(&self, n: usize) -> Option<SyntaxKind> {
        self.nth_index(n).map(|i| self.tokens[i].kind)
    }

    fn current(&self) -> Option<SyntaxKind> {
        self.nth(0)
    }

    fn at(&self, kind: SyntaxKind) -> bool {
        self.current() == Some(kind)
    }

    fn nth_text(&self, n: usize) -> &'a [u8] {
        match self.nth_index(n) {
            Some(i) => &self.bytes[self.offsets[i] as usize..self.offsets[i + 1] as usize],
            None => b"",
        }
    }

    /// Where `OPASSIGN` is on, the n-th token ahead is `+`, `-` or `*` and the token right after it, with no blank
    /// between, is `=`: the operator of a compound assignment (design 3 of `compound-assign`).
    fn op_eq_at(&self, n: usize) -> bool {
        self.extensions.is_on(qb64rust_base::extensions::Feature::OpAssign)
            && matches!(self.nth(n), Some(Plus | Minus | Star))
            && self.nth(n + 1) == Some(Eq)
            && self.nth_index(n + 1) == self.nth_index(n).map(|i| i + 1)
    }

    /// The n-th token ahead starts an assignment's operator: `=`, or a compound one ([`Self::op_eq_at`]).
    fn at_assign_op(&self, n: usize) -> bool {
        self.nth(n) == Some(Eq) || self.op_eq_at(n)
    }

    /// The current token is an identifier spelled `word` (ASCII case ignored).
    fn at_word(&self, word: &str) -> bool {
        self.at(Ident) && self.nth_text(0).eq_ignore_ascii_case(word.as_bytes())
    }

    /// The word `ENUM` as this file spells it (`ENUM` or `_ENUM`); `None` where the extension is off (design D4
    /// of `extensions-switch-enum`).
    fn enum_word(&self) -> Option<&'static str> {
        use qb64rust_base::extensions::{Feature, Spelling};
        match self.extensions.spelling(Feature::Enum)? {
            Spelling::Plain => Some("ENUM"),
            Spelling::Underscore => Some("_ENUM"),
        }
    }

    /// The current token is the word `ENUM` in this file's spelling, with the extension on.
    fn at_enum_word(&self) -> bool {
        self.enum_word().is_some_and(|w| self.at_word(w))
    }

    /// `word` (`MODULE`, `EXPORT` or `IMPORT`) as this file spells it, for messages: with `_` before it under the
    /// underscore spelling.
    fn module_word(&self, word: &str) -> String {
        use qb64rust_base::extensions::{Feature, Spelling};
        match self.extensions.spelling(Feature::Modules) {
            Some(Spelling::Underscore) => format!("_{word}"),
            _ => word.to_string(),
        }
    }

    /// The current token is `word` (`MODULE`, `EXPORT` or `IMPORT`) in this file's spelling, with the extension
    /// `MODULES` on.
    fn at_module_word(&self, word: &str) -> bool {
        self.extensions.is_on(qb64rust_base::extensions::Feature::Modules) && self.at_word(&self.module_word(word))
    }

    /// `word` (`REF`, `NEW` or `NOTHING`) as this file spells it: with `_` before it under the underscore spelling
    /// of `REFTYPES`.
    fn ref_word(&self, word: &str) -> String {
        use qb64rust_base::extensions::{Feature, Spelling};
        match self.extensions.spelling(Feature::RefTypes) {
            Some(Spelling::Underscore) => format!("_{word}"),
            _ => word.to_string(),
        }
    }

    /// The n-th token ahead is `word` (`REF`, `NEW` or `NOTHING`) in this file's spelling, with `REFTYPES` on.
    fn nth_is_ref_word(&self, n: usize, word: &str) -> bool {
        self.extensions.is_on(qb64rust_base::extensions::Feature::RefTypes) && self.nth_is_word(n, &self.ref_word(word))
    }

    /// The n-th token ahead is `word` (`TRY`, `CATCH` or `FINALLY`) in this file's spelling, with `TRYCATCH` on.
    fn nth_is_try_word(&self, n: usize, word: &str) -> bool {
        use qb64rust_base::extensions::{Feature, Spelling};
        match self.extensions.spelling(Feature::TryCatch) {
            Some(Spelling::Plain) => self.nth_is_word(n, word),
            Some(Spelling::Underscore) => self.nth_is_word(n, &format!("_{word}")),
            None => false,
        }
    }

    fn at_try_word(&self, word: &str) -> bool {
        self.nth_is_try_word(0, word)
    }

    /// The current token is one of the three words of `MODULES` in this file's spelling.
    fn at_any_module_word(&self) -> bool {
        ["MODULE", "EXPORT", "IMPORT"].iter().any(|w| self.at_module_word(w))
    }

    fn current_span(&self) -> Span {
        match self.nth_index(0) {
            Some(i) => Span::new(self.file, self.offsets[i], self.offsets[i + 1]),
            None => {
                let end = *self.offsets.last().unwrap();
                Span::new(self.file, end, end)
            }
        }
    }

    /// At a line end, a `:`, a metacommand comment or the end of the file; inside a single-line `IF` also at `ELSE`.
    fn at_stmt_end(&self) -> bool {
        self.ends_at(0)
    }

    /// The n-th non-trivia token ahead ends a statement (see [`Self::at_stmt_end`]).
    fn ends_at(&self, n: usize) -> bool {
        ends_stmt(self.nth(n)) || (self.line_if > 0 && self.nth_is_word(n, "ELSE"))
    }

    // ---- tree building ----

    fn eat_trivia(&mut self) {
        while self.pos < self.tokens.len() && self.tokens[self.pos].kind.is_trivia() {
            let t = self.tokens[self.pos];
            self.builder.token(t.kind, t.len);
            self.pos += 1;
        }
    }

    /// Adds pending trivia and the current token to the open node.
    fn bump(&mut self) {
        self.eat_trivia();
        if self.pos < self.tokens.len() {
            let t = self.tokens[self.pos];
            if t.kind == Ident && self.extensions != qb64rust_base::extensions::Extensions::OFF {
                self.check_feature_word();
            }
            self.builder.token(t.kind, t.len);
            self.last_kind = Some(t.kind);
            self.pos += 1;
            self.next_significant += 1;
        }
    }

    /// In a file with a feature that adds words on, the current token, a name, must not be one of its words in the
    /// file's spelling, with any suffix, as a whole name or as a part between dots. For `ENUM`: `ENUM`, `ENUMNAME`
    /// and `ENUMVALID` (design D4 of `extensions-switch-enum`; spec `language/enums`, "The words of the feature
    /// are reserved where it is on"). For `MODULES`: `MODULE`, `EXPORT` and `IMPORT` (design D2 of `modules`).
    /// The form itself may hold them: an `ENUM` block's opener and closer and the word of a `MODULE`, `EXPORT` or
    /// `IMPORT` statement ([`Self::allow_feature_word`]), and `ENUMNAME$(` and `ENUMVALID(` as calls.
    fn check_feature_word(&mut self) {
        use qb64rust_base::extensions::{Feature, Spelling};
        let text = self.nth_text(0);
        let whole = !text.contains(&b'.');
        let shown = qb64rust_base::show_bytes(text);
        if let Some(spelling) = self.extensions.spelling(Feature::Enum) {
            let under = spelling == Spelling::Underscore;
            if let Some(found) = reserved_part(text, &["ENUM", "ENUMNAME", "ENUMVALID"], under) {
                let call = whole && found != "ENUM" && self.nth(1) == Some(LParen);
                if call || (whole && found == "ENUM" && std::mem::take(&mut self.allow_feature_word)) {
                    return;
                }
                let message = if under {
                    format!("`{shown}` is a reserved word in this file, since `$EXTENSIONS:_ENUM` turns `ENUM` on")
                } else {
                    format!(
                        "`{shown}` is a reserved word in this file, since the extension `ENUM` is on; to keep the \
                         name, write `$EXTENSIONS:_ENUM`"
                    )
                };
                self.error(message);
                return;
            }
        }
        if let Some(spelling) = self.extensions.spelling(Feature::Modules) {
            let under = spelling == Spelling::Underscore;
            if reserved_part(text, &["MODULE", "EXPORT", "IMPORT"], under).is_some() {
                if whole && std::mem::take(&mut self.allow_feature_word) {
                    return;
                }
                let message = if under {
                    format!("`{shown}` is a reserved word in this file, since `$EXTENSIONS:_MODULES` turns modules on")
                } else {
                    format!(
                        "`{shown}` is a reserved word in this file, since the extension `MODULES` is on; to keep the \
                         name, write `$EXTENSIONS:_MODULES`"
                    )
                };
                self.error(message);
                return;
            }
        }
        if let Some(spelling) = self.extensions.spelling(Feature::RefTypes) {
            let under = spelling == Spelling::Underscore;
            if reserved_part(text, &["REF", "NEW", "NOTHING"], under).is_some() {
                if whole && std::mem::take(&mut self.allow_feature_word) {
                    return;
                }
                let message = if under {
                    format!(
                        "`{shown}` is a reserved word in this file, since `$EXTENSIONS:_REFTYPES` turns shared \
                         records on"
                    )
                } else {
                    format!(
                        "`{shown}` is a reserved word in this file, since the extension `REFTYPES` is on; to keep \
                         the name, write `$EXTENSIONS:_REFTYPES`"
                    )
                };
                self.error(message);
                return;
            }
        }
        if let Some(spelling) = self.extensions.spelling(Feature::TryCatch) {
            let under = spelling == Spelling::Underscore;
            if reserved_part(text, &["TRY", "CATCH", "FINALLY"], under).is_some() {
                if whole && std::mem::take(&mut self.allow_feature_word) {
                    return;
                }
                let message = if under {
                    format!(
                        "`{shown}` is a reserved word in this file, since `$EXTENSIONS:_TRYCATCH` turns `TRY` \
                         blocks on"
                    )
                } else {
                    format!(
                        "`{shown}` is a reserved word in this file, since the extension `TRYCATCH` is on; to keep \
                         the name, write `$EXTENSIONS:_TRYCATCH`"
                    )
                };
                self.error(message);
            }
        }
    }

    fn start_node(&mut self, kind: SyntaxKind) {
        self.eat_trivia();
        self.builder.start_node(kind);
    }

    fn finish_node(&mut self) {
        self.builder.finish_node();
    }

    // ---- errors ----

    /// Reports a diagnostic unless the statement already has one.
    fn report(&mut self, d: Diagnostic) {
        if self.quiet {
            self.quiet_failed = true;
        } else if !self.stmt_error {
            self.stmt_error = true;
            self.diags.push(d);
        }
    }

    /// Reports an error at `span` unless the statement already has one.
    fn error_at(&mut self, span: Span, message: impl Into<String>) {
        self.report(Diagnostic::error(span, message));
    }

    fn error(&mut self, message: impl Into<String>) {
        let span = self.current_span();
        self.error_at(span, message);
    }

    /// A generic syntax error at the current token ("expected ..."). When that token is a BASIC word or operator
    /// the parser does not handle there yet, the error is marked "not supported yet" and names the token (design
    /// D3 of `m2-upstream-tests`; a heuristic, its misses show up in `tests\known_false_errors.list`). Specific
    /// errors the old compiler also reports use [`Self::error`].
    fn syntax_error(&mut self, message: impl Into<String>) {
        let span = self.current_span();
        let message = message.into();
        // `NOT` starts an operand, so one the parser stops at is misplaced (`15 NOT 7`), not a missing feature. QB64pe
        // gives such a line to the C++ compiler, which rejects it (`verification\v101_x1`-`x3`).
        if self.at_word("NOT") {
            return self.error_at(span, format!("`NOT` cannot stand here ({message})"));
        }
        match self.unhandled_token() {
            Some(what) => self.unsupported_at(span, format!("{what} ({message})")),
            None => match self.missing_underscore() {
                Some(word) => self.error_at(span, format!("{message}; did you mean `{word}`?")),
                None => self.error_at(span, message),
            },
        }
    }

    /// The reserved word the current token would be with a `_` before it (`AndAlso` gives `_ANDALSO`). Other
    /// dialects, such as QBJS, write these words without the underscore.
    fn missing_underscore(&self) -> Option<&'static str> {
        if !self.at(Ident) {
            return None;
        }
        let text = self.nth_text(0);
        keywords::keywords()
            .iter()
            .copied()
            .find(|k| k.as_bytes()[0] == b'_' && k.as_bytes()[1..].eq_ignore_ascii_case(text))
    }

    /// Whether the current token is a keyword that is no operator, so that it can only start a statement or stand in
    /// one: `PRINT`, `TO`.
    fn at_statement_word(&self) -> bool {
        self.at(Ident) && !self.at_word("NOT") && self.unhandled_token().is_some_and(|what| what.starts_with("word"))
    }

    /// `operator `MOD``, `word `TO``, `` `#` ``... when the current token is a known BASIC word or operator.
    fn unhandled_token(&self) -> Option<String> {
        let op = |s: &str| Some(format!("operator `{s}`"));
        match self.current()? {
            Backslash => op("\\"),
            Caret => op("^"),
            Eq => op("="),
            Ne => op("<>"),
            Lt => op("<"),
            Gt => op(">"),
            Le => op("<="),
            Ge => op(">="),
            Hash => Some("`#`".to_string()),
            Semicolon => Some("`;`".to_string()),
            Ident => {
                let text = self.nth_text(0);
                let word = qb64rust_base::show_bytes(text).to_ascii_uppercase();
                if ["MOD", "AND", "OR", "XOR", "EQV", "IMP"].contains(&word.as_str())
                    || (self.in_const && word == "ROOT")
                {
                    op(&word)
                } else if word == "ELSE" || (self.array_copy && word == "TO") {
                    // Outside a single-line `IF`, an `ELSE` within a statement is an error for the old compiler
                    // too ("Invalid Syntax for ELSE", `qb64pe.bas` 6594-6624).
                    None
                } else if keywords::is_keyword_in(text, self.extensions) {
                    Some(format!("word `{word}`"))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// An error at a span of the tree `tree`, which may be a finished tree of an included file (a block it left
    /// open that nothing closed): the error goes with that tree's own diagnostics.
    fn error_in(&mut self, tree: crate::tree::TreeId, span: Span, message: impl Into<String>) {
        match self.inc.trees.get_mut(tree.0 as usize).and_then(Option::as_mut) {
            Some(t) if tree != self.tree => t.diagnostics.push(Diagnostic::error(span, message)),
            _ => self.block_error(span, message),
        }
    }

    /// Reports a construct the parser does not handle yet, marked "not supported yet"; `message` names it.
    fn unsupported_at(&mut self, span: Span, message: impl Into<String>) {
        self.report(Diagnostic::unsupported(span, message));
    }

    fn unsupported(&mut self, message: impl Into<String>) {
        let span = self.current_span();
        self.unsupported_at(span, message);
    }

    /// Whether an expression node `extra` levels below the open expression nodes stays within
    /// [`expr::MAX_EXPR_DEPTH`]; if not, reports it, marked "not supported yet". The report is made even while
    /// errors are quiet (arguments of a call without `CALL`): reading the statement another way would not help.
    fn within_expr_depth(&mut self, extra: u32) -> bool {
        if self.expr_nesting + extra <= expr::MAX_EXPR_DEPTH {
            return true;
        }
        let quiet = std::mem::replace(&mut self.quiet, false);
        self.unsupported(format!(
            "an expression nested more than {} levels deep",
            expr::MAX_EXPR_DEPTH
        ));
        self.quiet = quiet;
        self.quiet_failed |= quiet;
        false
    }

    /// Puts the rest of the statement into an `Error` node. Tokens left over without an error reported yet (e.g.
    /// `x = 5 6`) are an error themselves.
    fn recover(&mut self) {
        if self.at_stmt_end() {
            return;
        }
        self.syntax_error("expected the end of the statement");
        self.rest_into_error_node();
    }

    /// Puts the rest of the statement into an `Error` node, without a diagnostic.
    fn rest_into_error_node(&mut self) {
        self.start_node(Error);
        let mut depth = 0i32;
        // Interpolated strings open here: a `:` or `ELSE` in one is no end of the statement, as in a plain string
        // before the change (design 7 of `string-interpolation`). The line end closes them all.
        let mut interp = 0u32;
        while let Some(k) = self.current() {
            match k {
                Newline | MetaComment => break,
                Colon if depth <= 0 && interp == 0 => break,
                Ident if depth <= 0 && interp == 0 && self.line_if > 0 && self.at_word("ELSE") => break,
                LParen => depth += 1,
                RParen => depth -= 1,
                InterpStart => interp += 1,
                InterpEnd => interp = interp.saturating_sub(1),
                _ => {}
            }
            self.bump();
        }
        self.finish_node();
    }

    fn expect(&mut self, kind: SyntaxKind, what: &str) -> bool {
        if self.at(kind) {
            self.bump();
            true
        } else {
            self.syntax_error(format!("expected {what}"));
            false
        }
    }

    // ---- file and statements ----

    fn source_file(&mut self) {
        self.builder.start_node(SourceFile);
        loop {
            match self.body() {
                // A procedure ended by a nested header leaves that header's error in place, so the header reports
                // no second one. One inside a block opened outside this file is `sema`'s error.
                blocks::Stop::ProcHeader => {
                    self.took_statement = true;
                    self.past_head = true;
                    self.carry_error = proc::proc_def(self);
                }
                blocks::Stop::Eof => break,
                // Cannot happen: with no block of this file open, every closer is a stray one or one of a block
                // opened outside it (both handled by `body`). If it did, take a token so that the loop always ends.
                blocks::Stop::Closer(_)
                | blocks::Stop::Outer
                | blocks::Stop::LineEnd
                | blocks::Stop::InnerNext
                | blocks::Stop::Elsewhere => self.bump(),
            }
        }
        if !self.included {
            // Blocks an included file left open and nothing closed: the old compiler's "FOR without NEXT" and its
            // kin, at the block's header in its own file.
            for open in std::mem::take(&mut self.blocks) {
                if !open.is_pp_if() {
                    let (opener, closer, _) = open.names();
                    self.error_in(open.key().0, open.header(), format!("`{opener}` without `{closer}`"));
                }
            }
        }
        // `$IF`s of this file still open: the old compiler's "$IF without $END IF". In an included file the
        // `$END IF` may follow in the including one: marked, and the level stays open for it.
        for (span, _) in std::mem::take(&mut self.pp_ifs) {
            if self.included {
                self.block_unsupported(span, "a `$IF` closed in another file");
            } else {
                self.block_error(span, "`$IF` without `$END IF`");
                let _ = self.pp.end_if();
            }
        }
        self.eat_trivia();
        self.finish_node();
    }

    /// At `SUB` or `FUNCTION` (the start of a procedure; only called at the start of a statement).
    fn at_proc_start(&self) -> bool {
        self.at_word("SUB") || self.at_word("FUNCTION")
    }

    /// One statement and the line end or `:` after it. A multi-line block takes care of its own end.
    fn statement_and_separator(&mut self) {
        let start = self.next_significant;
        self.line_prefix();
        // A line number or a label counts as a statement for the place of a `$EXTENSIONS` line, and ends the head
        // of the file where `EXPORT` and `IMPORT` stand.
        let prefix = self.next_significant != start;
        self.first_statement = !self.took_statement && !prefix;
        if prefix
            || !matches!(
                self.current(),
                None | Some(Newline) | Some(Colon) | Some(Metacommand) | Some(MetaComment)
            )
        {
            self.took_statement = true;
            if prefix || !self.at_any_module_word() {
                self.past_head = true;
            }
        }
        if self.statement() {
            return;
        }
        if !self.at_stmt_end() {
            self.syntax_error("expected the end of the statement");
            self.recover();
        }
        self.separator();
    }

    /// The `:` or line end after a statement. Inside a single-line `IF` the line end is left for the statement
    /// that holds the `IF`.
    fn separator(&mut self) {
        if self.at(Colon) || (self.at(Newline) && self.line_if == 0) {
            self.bump();
        }
    }

    /// The end of a block header or closer: anything left over is an error; then the separator.
    fn header_end(&mut self) {
        self.recover();
        self.separator();
    }

    /// One statement. Returns true for a multi-line block, which has consumed its separator already.
    fn statement(&mut self) -> bool {
        match self.current() {
            None | Some(Newline) | Some(Colon) => {}
            Some(Metacommand) => return meta::metacommand(self),
            Some(MetaComment) => meta::meta_comment(self),
            Some(Question) => print::print_stmt(self),
            Some(Ident) => return self.word_statement(),
            Some(Number) => {
                // A line number at the start of a line is taken by `line_prefix`; anywhere else (after a label or
                // a `:`) the old compiler rejects it too (measured M3).
                self.error("a line number must stand first on its line");
                self.recover();
            }
            Some(_) => {
                self.syntax_error("expected a statement");
                self.recover();
            }
        }
        false
    }

    /// A statement that starts with a word. Returns true for a multi-line block (see [`Self::statement`]).
    fn word_statement(&mut self) -> bool {
        if let Some(c) = self.closer_here() {
            // Only reached where the statement loop does not look for closers (a single-line `IF`).
            self.stray_closer(c);
            return false;
        }
        let ref_type = self.nth_is_ref_word(0, "REF") && self.nth_is_word(1, "TYPE");
        let try_block = self.at_try_word("TRY") && !self.at_assign_op(1);
        let opens_block = ["IF", "FOR", "DO", "WHILE", "SELECT", "TYPE", "DEF", "DECLARE"]
            .iter()
            .any(|w| self.at_word(w))
            || self.at_enum_word()
            || ref_type
            || try_block;
        if opens_block && self.blocks.len() >= blocks::MAX_DEPTH {
            // Each open block is a few frames of recursion; this keeps a pathological file from overflowing the
            // stack.
            self.unsupported(format!("blocks nested more than {} deep", blocks::MAX_DEPTH));
            self.recover();
            return false;
        }
        if self.at_word("IF") {
            return blocks::if_stmt(self);
        } else if self.at_enum_word() && self.nth(1) == Some(Ident) {
            blocks::enum_block(self);
            return true;
        } else if self.at_word("FOR")
            && (self.enum_word().is_some() || self.extensions.is_on(qb64rust_base::extensions::Feature::Collections))
            && self.nth_is_word(1, "EACH")
            && self.nth(2) == Some(Ident)
            && (self.nth_is_word(3, "IN") || self.nth_is_word(3, "AS"))
        {
            // `FOR EACH c IN Hue` (design D5 of `extensions-switch-enum`), and with `COLLECTIONS` on `FOR EACH n IN
            // names` (design D9 of `lists-and-maps`). `FOR each = 1 TO 3` is still a `FOR`.
            blocks::for_each_block(self);
            return true;
        } else if self.at_word("FOR") {
            blocks::for_block(self);
            return true;
        } else if self.at_word("DO") {
            blocks::do_block(self);
            return true;
        } else if self.at_word("WHILE") {
            blocks::while_block(self);
            return true;
        } else if self.at_word("SELECT") {
            blocks::select_block(self);
            return true;
        } else if self.at_word("TYPE") || ref_type {
            blocks::type_block(self);
            return true;
        } else if try_block {
            blocks::try_block(self);
            return true;
        } else if self.at_word("DEF") {
            return blocks::def_stmt(self);
        } else if self.at_word("DECLARE") {
            return proc::declare_stmt(self);
        } else if self.at_assign_op(1) {
            // `import = 2` where the word is reserved: an assignment, whose name is the error.
        } else if self.at_module_word("MODULE") {
            module::module_stmt(self);
            return false;
        } else if self.at_module_word("EXPORT") {
            module::export_stmt(self);
            return false;
        } else if self.at_module_word("IMPORT") {
            module::import_stmt(self);
            return false;
        }
        self.simple_word_statement();
        false
    }

    fn simple_word_statement(&mut self) {
        if self.multi_assign_ahead() {
            assign::multi_assign_stmt(self)
        } else if self.at_assign_op(1)
            && !keywords::is_keyword_in(name_part(self.nth_text(0)), self.extensions)
            && !self.at_word("END")
            && !self.at_word("SYSTEM")
            && !self.assignment_template()
        {
            // A word that is not reserved and `=`: an assignment, also when the word names a statement this
            // function dispatches on (`close = 3` inside `FUNCTION close`, measured `v19_proc_names`). `END` and
            // `SYSTEM` stay statements there ("Expected variable/value before '='", measured likewise).
            assign::assign_stmt(self)
        } else if self.at_word("PRINT") {
            print::print_stmt(self)
        } else if self.at_word("LPRINT") {
            print::lprint_stmt(self)
        } else if self.at_word("WRITE") {
            io::write_stmt(self)
        } else if self.at_word("INPUT") {
            io::input_stmt(self)
        } else if self.at_word("LINE") && self.nth_is_word(1, "INPUT") {
            io::line_input_stmt(self)
        } else if self.at_word("CLOSE") {
            io::close_stmt(self)
        } else if self.at_word("FIELD") {
            io::field_stmt(self)
        } else if self.at_word("LSET") || self.at_word("RSET") {
            io::set_stmt(self)
        } else if self.at_word("SWAP") {
            io::swap_stmt(self)
        } else if self.at_word("_MEMPUT") || self.at_word("_MEMFILL") {
            io::mem_stmt(self)
        } else if self.at_word("_ARRAYCOPY") {
            io::array_copy_stmt(self)
        } else if self.at_word("DIM") {
            decl::dim_stmt(self)
        } else if self.at_word("REDIM") {
            decl::redim_stmt(self)
        } else if self.at_word("COMMON") {
            decl::common_stmt(self)
        } else if self.at_word("ERASE") {
            decl::erase_stmt(self)
        } else if decl::DEF_TYPE_WORDS.iter().any(|w| self.at_word(w))
            || ((self.at_word("_DEFINE") || self.at_word("DEFINE")) && self.nth(1) == Some(Ident))
        {
            decl::def_type_stmt(self)
        } else if self.at_word("CONST") {
            decl::const_stmt(self)
        } else if self.at_word("OPTION") && self.nth(1) == Some(Ident) {
            // `OPTION` is not a reserved word; followed by anything but a word it is a name.
            decl::option_stmt(self)
        } else if self.at_word("SHARED") {
            decl::list_stmt(self, SharedStmt)
        } else if self.at_word("STATIC") {
            decl::list_stmt(self, StaticStmt)
        } else if self.at_word("LET") {
            assign::assign_stmt(self)
        } else if self.at_word("END") {
            self.end_stmt(EndStmt)
        } else if self.at_word("SYSTEM") {
            self.end_stmt(SystemStmt)
        } else if self.at_word("STOP") {
            self.word_and_operand(StopStmt)
        } else if self.at_word("RUN") {
            self.word_and_operand(RunStmt)
        } else if self.at_word("CALL") {
            call::call_stmt(self)
        } else if self.at_word("EXIT") {
            proc::exit_stmt(self)
        } else if self.at_word("_CONTINUE") {
            proc::continue_stmt(self)
        } else if self.at_word("ON") {
            errors::on_stmt(self)
        } else if self.at_word("RESUME") {
            errors::resume_stmt(self)
        } else if self.at_word("ERROR") {
            errors::error_stmt(self)
        } else if self.at_word("GOTO") {
            flow::jump_stmt(self, GotoStmt)
        } else if self.at_word("GOSUB") {
            flow::jump_stmt(self, GosubStmt)
        } else if self.at_word("RETURN") {
            flow::jump_stmt(self, ReturnStmt)
        } else if self.at_word("DATA") {
            data::data_stmt(self)
        } else if self.at_word("READ") {
            data::read_stmt(self)
        } else if self.at_word("RESTORE") {
            data::restore_stmt(self)
        } else if self.template_statement() {
            // A built-in statement read by its template (`template.rs`).
        } else if let Some(dot) = self.op_stmt_dot() {
            assign::op_stmt(self, dot)
        } else if self.at_assign_op(1)
            || (matches!(self.nth(1), Some(LParen | Dot | LBracket))
                && self.parens_then_eq()
                && !self.comma_outside_parens())
        {
            if self.at_proc_start() {
                // Only in a single-line `IF` or after a label: elsewhere the word starts a procedure.
                let word = qb64rust_base::show_bytes(self.nth_text(0));
                self.error(format!("name already in use: `{word}`"));
                self.recover();
                return;
            }
            assign::assign_stmt(self)
        } else if keywords::is_keyword_in(name_part(self.nth_text(0)), self.extensions)
            && name_part(self.nth_text(0)) == self.nth_text(0)
        {
            // A keyword the parser has no rule for. Written with a type suffix (`PRINT$ "a"`) it is read as a call
            // below, and `sema` judges the word.
            self.not_supported_statement()
        } else {
            // A SUB call without `CALL`, or a built-in statement (`CLS`); `sema` tells them apart.
            call::call_stmt(self)
        }
    }

    /// Where `RETURNVALUE` is on, the statement takes several results: it begins with a name that is no reserved
    /// word and no built-in statement's, followed by a comma (where `CALLPARENS` is on, after its indexes, items and
    /// members), and has an `=` outside parentheses (design 6 of `return-value`). A call of a SUB cannot begin so,
    /// since its first argument is never left out, and where `CALLPARENS` is on its parentheses end the statement.
    fn multi_assign_ahead(&self) -> bool {
        use qb64rust_base::extensions::Feature;
        if !(self.extensions.is_on(Feature::ReturnValue) && self.at(Ident)) {
            return false;
        }
        let text = self.nth_text(0);
        if keywords::is_keyword_in(name_part(text), self.extensions)
            || !qb64rust_builtins::statement_templates(text).is_empty()
        {
            return false;
        }
        // The first target is a name, and where `CALLPARENS` is on also an element, an item or a member of one,
        // `a(1), x = F` (Q22 of the specification). Without `CALLPARENS`, `Show (1), x = 5` is a call.
        let mut n = 1;
        if self.extensions.is_on(Feature::CallParens) {
            loop {
                match self.nth(n) {
                    Some(LParen | LBracket) => match self.skip_parens(n) {
                        Some(after) => n = after,
                        None => return false,
                    },
                    Some(Dot) if self.nth(n + 1) == Some(Ident) => n += 2,
                    _ => break,
                }
            }
        }
        if self.nth(n) != Some(Comma) {
            return false;
        }
        let mut depth = 0i32;
        n += 1;
        while !self.ends_at(n) {
            match self.nth(n) {
                Some(LParen | LBracket) => depth += 1,
                Some(RParen | RBracket) => depth -= 1,
                Some(Eq) if depth == 0 => return true,
                _ => {}
            }
            n += 1;
        }
        false
    }

    /// The statement's word names a built-in statement written as an assignment (`TIME$ = t$`, `_CLIPBOARD$ =
    /// s$`: templates starting with `=`).
    fn assignment_template(&self) -> bool {
        qb64rust_builtins::statement_templates(self.nth_text(0))
            .iter()
            .any(|(_, items)| matches!(items.first(), Some(qb64rust_builtins::template::Item::Punct(b'='))))
    }

    /// The token after the name is `(` or `[`, and after its matching `)` or `]` and any member accesses (`.b`,
    /// `.b(2)`) and items (`[0]`) comes `=` (`a(1) = 2`, `a(1).b = 2`, `names[0] = x`).
    fn parens_then_eq(&self) -> bool {
        let mut n = 1;
        loop {
            while matches!(self.nth(n), Some(LParen | LBracket)) {
                match self.skip_parens(n) {
                    Some(after) => n = after,
                    None => return false,
                }
            }
            if self.at_assign_op(n) {
                return true;
            }
            match self.nth(n) {
                Some(Dot) if self.nth(n + 1) == Some(Ident) => n += 2,
                _ => return false,
            }
        }
    }

    /// With `COLLECTIONS` on, the statement is `name(…)` or `name[…]`, then any `[…]`, `(…)` and `.name`, and ends
    /// in `.name` with no `=` after it (`grid[0].Add 5`, `rows(1).Add 5`): an operation through an item or an
    /// element (design D6 of `lists-and-maps`). Gives the token index of the last dot. With the feature off only
    /// `name[` starts one, so that the bracket gets the error that names the extension (`expr.rs`, `brackets_off`).
    fn op_stmt_dot(&self) -> Option<usize> {
        let on = self.extensions.is_on(qb64rust_base::extensions::Feature::Collections);
        if !(self.nth(1) == Some(LBracket) || (on && self.nth(1) == Some(LParen))) {
            return None;
        }
        let mut n = 1;
        let mut dot = None;
        loop {
            match self.nth(n) {
                Some(LParen | LBracket) => {
                    let after = self.skip_parens(n)?;
                    // After a name, parentheses or brackets that the statement does not go on from are the
                    // operation's first argument (`grid[0].Insert (0), 5`, `grid.Add [1, 2]`); `a(1).b(2) = 3` and
                    // `t(1).m[0].Add 5` go on.
                    if dot.is_some()
                        && !matches!(self.nth(after), Some(Dot | LParen | LBracket))
                        && !self.at_assign_op(after)
                    {
                        break;
                    }
                    n = after;
                    dot = None;
                }
                Some(Dot) if self.nth(n + 1) == Some(Ident) => {
                    dot = self.nth_index(n);
                    n += 2;
                }
                _ => break,
            }
        }
        // `a(1).b = 2` is an assignment.
        dot.filter(|_| !self.at_assign_op(n))
    }

    /// The statement has a `,` outside parentheses. Then `s (5 / 2) = 2, 0` is a SUB call with a comparison as
    /// its first argument, not an assignment, which has no such comma. The scan stops at `ELSE` inside a
    /// single-line `IF` (`IF c THEN a(1) = 2 ELSE s 1, 2`).
    fn comma_outside_parens(&self) -> bool {
        let mut depth = 0i32;
        let mut n = 0;
        while !self.ends_at(n) {
            match self.nth(n) {
                Some(LParen | LBracket) => depth += 1,
                Some(RParen | RBracket) => depth -= 1,
                Some(Comma) if depth == 0 => return true,
                _ => {}
            }
            n += 1;
        }
        false
    }

    /// At the `(` or `[` at `n`: the index just after its matching `)` or `]`, or `None` if the statement ends first.
    fn skip_parens(&self, mut n: usize) -> Option<usize> {
        let mut depth = 0i32;
        loop {
            match self.nth(n) {
                Some(LParen | LBracket) => depth += 1,
                Some(RParen | RBracket) => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(n + 1);
                    }
                }
                None | Some(Newline) | Some(MetaComment) => return None,
                _ => {}
            }
            n += 1;
        }
    }

    /// The n-th non-trivia token ahead is an identifier spelled `word` (ASCII case ignored).
    fn nth_is_word(&self, n: usize, word: &str) -> bool {
        self.nth(n) == Some(Ident) && self.nth_text(n).eq_ignore_ascii_case(word.as_bytes())
    }

    /// `END` or `END code` (block closers such as `END IF` are taken by the statement loop), and `SYSTEM` or `SYSTEM
    /// code` (`kind` is `EndStmt` or `SystemStmt`): the exit code is an expression.
    fn end_stmt(&mut self, kind: SyntaxKind) {
        self.start_node(kind);
        self.bump(); // END or SYSTEM
        if !self.at_stmt_end() {
            expr::expr(self);
        }
        self.recover();
        self.finish_node();
    }

    /// `STOP`, or `RUN [line number|label|file name]`: a statement word with at most one operand (`kind` is
    /// `StopStmt` or `RunStmt`).
    fn word_and_operand(&mut self, kind: SyntaxKind) {
        self.start_node(kind);
        self.bump();
        if !self.at_stmt_end() {
            // `RUN label` is a name alone, which `sema` reads as a label unless it is a string.
            expr::expr(self);
        }
        self.recover();
        self.finish_node();
    }

    fn next_span(&self, n: usize) -> Span {
        match self.nth_index(n) {
            Some(i) => Span::new(self.file, self.offsets[i], self.offsets[i + 1]),
            None => self.current_span(),
        }
    }

    /// A language word the parser does not handle yet (`FOR`, `IF`, `GOTO`...).
    fn not_supported_statement(&mut self) {
        let word = qb64rust_base::show_bytes(self.nth_text(0));
        if ["PEN", "COM", "UEVENT"].iter().any(|w| self.at_word(w)) {
            // QuickBASIC's event switches (`PEN ON`, `COM(1) OFF`), which the old compiler does not have: "Syntax
            // error" (measured, `verification\v42_x20`–`x22`).
            let word = word.to_ascii_uppercase();
            let span = self.current_span();
            self.error_at(span, format!("`{word}` is not an event QB64pe traps, and no statement"));
            self.rest_into_error_node();
            return;
        }
        if self.at_word("LIST") && keywords::is_keyword_in(b"LIST", self.extensions) {
            // One of the old compiler's stubs: "Command not implemented" (design D4 of `m4-statements-metacommands`;
            // measured, `verification\v57_s04`).
            let span = self.current_span();
            self.error_at(span, "`LIST` is not implemented in QB64pe");
            self.rest_into_error_node();
            return;
        }
        let mut entries = qb64rust_builtins::find_any(name_part(self.nth_text(0))).peekable();
        if entries.peek().is_some() && entries.all(|b| b.kind == qb64rust_builtins::Kind::Function) {
            // A built-in function that is a keyword here, used as a statement (`LEN("a")`, `LEN "a"`): "Syntax
            // error" (measured, `verification\v20_x06_function_as_statement`, `v55_x29`).
            let span = self.current_span();
            self.error_at(span, format!("`{word}` is a function, not a statement"));
            self.rest_into_error_node();
            return;
        }
        self.unsupported(format!("statement `{word}`"));
        self.recover();
    }
}

/// Whether a token of kind `k` (`None`: the end of the file) ends a statement.
pub(crate) fn ends_stmt(k: Option<SyntaxKind>) -> bool {
    matches!(k, None | Some(Newline | Colon | MetaComment))
}

/// The word of `words` (without `_`) that the name `text` is, whole or as a part between dots, with any type suffix;
/// with `under`, the part must be the word with `_` before it.
fn reserved_part(text: &[u8], words: &[&'static str], under: bool) -> Option<&'static str> {
    text.split(|&b| b == b'.').find_map(|part| {
        let name = part.strip_suffix(b"$").unwrap_or(part);
        let name: &[u8] = match name.iter().rposition(|b| !b"%&!#~`".contains(b)) {
            Some(end) => &name[..=end],
            None => name,
        };
        let name = if under { name.strip_prefix(b"_")? } else { name };
        words.iter().copied().find(|w| w.as_bytes().eq_ignore_ascii_case(name))
    })
}

/// A name without its type suffix (`a$` -> `a`).
pub(crate) fn name_part(text: &[u8]) -> &[u8] {
    let end = text
        .iter()
        .position(|&b| !(b.is_ascii_alphanumeric() || b == b'_' || b == b'.'))
        .unwrap_or(text.len());
    &text[..end]
}
