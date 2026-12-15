//! Line numbers and plain control transfer (design D3, D5): `10 PRINT`, `GOTO`, `GOSUB`, `RETURN`. The `ON …`
//! forms other than `ON ERROR` come with task 7.3.
//!
//! A line number is a `Number` at the start of a line (measured M3): decimals, suffixes and numbers above 32 bits
//! are accepted, and a label may follow it (`10 lab: PRINT`). A number anywhere else where a statement starts
//! (after a label or a `:`) is a syntax error in the old compiler, and here.

use super::Parser;
use crate::SyntaxKind::{self, *};

impl Parser<'_, '_> {
    /// At the start of a line (only a line end, or nothing, before it).
    fn at_line_start(&self) -> bool {
        matches!(self.last_kind, None | Some(Newline))
    }

    /// A line number, if the line starts with one. Taken before looking for a `SUB`/`FUNCTION` header, which may
    /// follow it (`verification\v16_m3_sub_header`, `v16_m3_nested_sub`).
    pub(super) fn line_number(&mut self) {
        if self.at(Number) && self.at_line_start() {
            self.start_node(LineNumber);
            self.bump();
            self.finish_node();
            self.after_line_number = self.pos;
        }
    }

    /// What may stand before a statement at the start of a line: a line number, then a label. After a `:` a name
    /// and a colon are a call (`PRINT "a": s: PRINT "b"` calls `s`; with a label `lab` it is a syntax error in the
    /// old compiler, `verification\v16_m3_label_after_colon`, `v16_m3_call_after_colon`).
    pub(super) fn line_prefix(&mut self) {
        self.line_number();
        let at_start = self.at_line_start() || self.after_line_number == self.pos;
        if at_start && self.at_label() {
            super::errors::label_def(self);
        }
    }
}

/// `GOTO`, `GOSUB` or `RETURN` (`kind` says which) and its target, at the word. `RETURN` may stand alone.
pub(crate) fn jump_stmt(p: &mut Parser, kind: SyntaxKind) {
    if kind == ReturnStmt
        && p.extensions.is_on(qb64rust_base::extensions::Feature::ReturnValue)
        && p.proc_body().is_some()
    {
        proc_return_stmt(p);
        return;
    }
    p.start_node(kind);
    p.bump(); // GOTO, GOSUB or RETURN
    // In a one-line IF, `ELSE` ends the statement, so a bare `RETURN` must not take it as its label
    // (`IF a THEN RETURN ELSE PRINT`, which the old compiler builds).
    let bare_return = kind == ReturnStmt && p.at_stmt_end();
    if !bare_return {
        if p.at(Ident) || p.at(Number) {
            p.bump();
        } else {
            p.syntax_error("expected a label or line number");
        }
    }
    p.recover();
    p.finish_node();
}

/// `RETURN [value, ...]` in a SUB or FUNCTION of a file with `RETURNVALUE` on, at the word (design 6 of
/// `return-value`): a `ProcReturnStmt` with zero or more expressions separated by commas. In a one-line `IF` the
/// last one ends before `ELSE`. Whether the count fits the procedure is `sema`'s to say.
fn proc_return_stmt(p: &mut Parser) {
    p.start_node(ProcReturnStmt);
    p.bump(); // RETURN
    if !p.at_stmt_end() {
        while super::expr::expr(p) && p.at(Comma) {
            p.bump();
        }
    }
    p.recover();
    p.finish_node();
}
