//! Procedures (design D1): `SUB`/`FUNCTION` blocks, their headers, `END SUB`/`END FUNCTION`, `EXIT` and `DECLARE`,
//! including `DECLARE LIBRARY` blocks.
//!
//! A `ProcDef` holds the `ProcHeader`, the body statements (parsed by the statement loop of `blocks.rs`, as the
//! main module) and the closing `ProcEnd`. Recovery, so that one mistake never swallows the rest of the file:
//! - a `SUB`/`FUNCTION` inside a procedure is an error at the inner header, and that header ends the outer block
//!   (and every block open in it);
//! - a missing `END SUB` is an error at the header; the block ends at the end of the file;
//! - `END FUNCTION` closing a SUB (or the reverse) is an error at that statement, which still ends the block;
//! - `END SUB` outside a procedure is an error at that statement (a stray closer, `blocks.rs`).
//!
//! Everything after a procedure's `END SUB` belongs to the main module again.

use super::Parser;
use super::blocks::{Block, Closer, Stop};
use super::decl::as_clause;
use crate::SyntaxKind::*;

/// Parses a procedure at `SUB` or `FUNCTION`. Returns true when a nested header ended it; that header's error is
/// then already reported.
pub(crate) fn proc_def(p: &mut Parser) -> bool {
    p.start_node(ProcDef);
    let header_span = p.current_span().cover(p.next_span(1));
    let word = if p.at_word("SUB") { "SUB" } else { "FUNCTION" };
    proc_header(p, false, false);
    p.header_end();
    p.push_block(Block::Proc, header_span);
    p.set_top(|o| o.function = word == "FUNCTION");
    let nested = loop {
        match p.body() {
            // An included file's procedure may end in the including file (design D8 of
            // `m4-statements-metacommands`), or one ended in an included file.
            Stop::Eof if p.included && p.line_if == 0 => {
                p.unclosed(Stop::Eof);
                break false;
            }
            Stop::Eof => {
                p.block_error(header_span, format!("`{word}` without `END {word}`"));
                break false;
            }
            Stop::Elsewhere => break false,
            Stop::ProcHeader => {
                p.error(format!(
                    "a SUB or FUNCTION cannot be defined inside another; expected `END {word}` before it"
                ));
                break true;
            }
            Stop::Closer(Closer::EndProc) => {
                proc_end(p, word);
                p.header_end();
                break false;
            }
            // Cannot happen: only `END SUB`/`END FUNCTION` closes a procedure, and nothing is open around one. If it
            // did, take a token so that the loop always ends.
            Stop::Closer(_) | Stop::Outer | Stop::LineEnd | Stop::InnerNext => p.bump(),
        }
    };
    p.pop_block();
    p.finish_node();
    nested
}

/// `END SUB` or `END FUNCTION`, closing a block opened by `word`.
pub(super) fn proc_end(p: &mut Parser, word: &str) {
    p.start_node(ProcEnd);
    let span = p.current_span().cover(p.next_span(1));
    p.bump(); // END
    if !p.at_word(word) {
        let other = if word == "SUB" { "FUNCTION" } else { "SUB" };
        p.error_at(
            span,
            format!("`END {other}` cannot close a {word}; expected `END {word}`"),
        );
    }
    p.bump(); // SUB or FUNCTION
    p.finish_node();
}

/// `SUB name [(params)]` or `FUNCTION name[suffix] [(params)]`, at `SUB` or `FUNCTION`. Inside `DECLARE LIBRARY`
/// (`library`) the name may be followed by `ALIAS "c_name"` or `ALIAS c_name`, and parameters may be `BYVAL`. In a
/// `DECLARE SUB` or `FUNCTION` outside a library (`declare`) a `CDECL` and an `ALIAS name` are taken and mean nothing.
pub(super) fn proc_header(p: &mut Parser, library: bool, declare: bool) {
    p.start_node(ProcHeader);
    p.bump(); // SUB or FUNCTION
    if !p.at(Ident) {
        p.syntax_error("expected a procedure name");
        p.finish_node();
        return;
    }
    if !super::decl::declared_name(p) {
        p.bump();
    }
    if declare && p.at_word("CDECL") {
        // QuickBASIC's `DECLARE SUB name CDECL [ALIAS "x"] (...)`. Measured: the old compiler skips a `DECLARE` line
        // outside a library, so it builds, and `CDECL` means nothing (`verification\v82_s4c`; `qb64pe.bas`
        // 4443-5320).
        p.bump();
    }
    if library && p.at_word("ALIAS") {
        p.bump();
        if p.at(StringLit) || p.at(Ident) {
            p.bump();
        } else {
            p.syntax_error("expected a name after `ALIAS`");
        }
    } else if declare && p.at_word("ALIAS") {
        // Measured: the old compiler accepts it, quoted, bare or empty, and ignores it with the line; the alias names
        // nothing (design D11 of `m4-statements-metacommands`; `verification\v37_x08`, `v57_a01`–`a04`).
        p.bump();
        if p.at(StringLit) || p.at(Ident) {
            p.bump();
        }
    }
    if p.at(LParen) {
        // `BYREF` before a parameter of a SUB or FUNCTION where `PARAMS` is on (design 4 of `parameter-passing`); a
        // `DECLARE` line may copy it from the header.
        let byref = !library && p.extensions.is_on(qb64rust_base::extensions::Feature::Params);
        param_list_of(p, library, declare && !library, byref);
    }
    if p.at_word("STATIC") && !library {
        p.bump();
    } else if p.at_word("STATIC") {
        // Measured: "STATIC cannot be used in a library declaration" (`verification\v37_x12`).
        p.error("`STATIC` cannot stand after a declaration in `DECLARE LIBRARY`");
    } else if p.at_word("RETURNS") && !library && returns_on(p) {
        result_list(p);
    } else if p.at_word("AS") && declare && !library {
        // Measured: the old compiler skips a `DECLARE` outside a library, so `DECLARE FUNCTION f (x AS LONG) AS
        // LONG` builds, and its type is not checked against the FUNCTION's (`verification\v79_a1`). QB64_GJ_LIB's
        // `IMGADJ.BI` declares its FUNCTIONs this way.
        as_clause(p);
    } else if p.at_word("AS") && !library && returns_on(p) {
        // `FUNCTION Mix (a AS Hue) AS Hue` where `ENUM`, `COLLECTIONS` or `RETURNVALUE` is on: read, so that `sema`
        // can name the form to write, `RETURNS Hue` (design 4 of `return-value`).
        as_clause(p);
    } else if p.at_word("AS") {
        p.error("a FUNCTION's type is given by a suffix on its name, not by `AS`");
    }
    p.finish_node();
}

/// Whether a FUNCTION header may end in `RETURNS`: `ENUM`, `COLLECTIONS` or `RETURNVALUE` is on (design 4 of
/// `return-value`; `ENUM` by the user's ruling of 2026-12-14). Elsewhere `RETURNS` is a plain name.
fn returns_on(p: &Parser) -> bool {
    use qb64rust_base::extensions::Feature;
    p.extensions.is_on(Feature::Enum)
        || p.extensions.is_on(Feature::Collections)
        || p.extensions.is_on(Feature::ReturnValue)
}

/// `RETURNS type`, or where `RETURNVALUE` is on `RETURNS (name AS type, ...)` with two or more results, at
/// `RETURNS` (design 6 of `return-value`). One result is an `AsClause` whose first word is `RETURNS`, so its type
/// is read as an `AS` clause's.
fn result_list(p: &mut Parser) {
    p.start_node(ResultList);
    if p.nth(1) != Some(LParen) {
        as_clause(p);
        p.finish_node();
        return;
    }
    if !p.extensions.is_on(qb64rust_base::extensions::Feature::ReturnValue) {
        let span = p.current_span().cover(p.next_span(1));
        p.error_at(span, "several results after `RETURNS` need the extension `RETURNVALUE`");
        p.finish_node();
        return;
    }
    let span = p.current_span();
    p.bump(); // RETURNS
    p.bump(); // (
    let mut count = 0;
    loop {
        if !p.at(Ident) {
            p.syntax_error("expected a result's name");
            break;
        }
        if !p.nth_is_word(1, "AS") {
            p.error("each result needs a name and a type: `RETURNS (name AS type, name AS type)`");
            break;
        }
        if !param(p, false, false) {
            break;
        }
        count += 1;
        if !p.at(Comma) {
            break;
        }
        p.bump();
    }
    if p.expect(RParen, "`,` or `)`") && count == 1 {
        p.error_at(
            span,
            "one result is written `RETURNS type`; a list in parentheses holds two or more",
        );
    }
    p.finish_node();
}

/// `(param, ...)`, at `(`.
pub(super) fn param_list(p: &mut Parser, library: bool) {
    param_list_of(p, library, false, false);
}

/// [`param_list`]; in a `DECLARE SUB` or `FUNCTION` outside a library (`declare`), which the old compiler skips,
/// an `AS type` after a stray comma is the clause of the parameter before it (`idx, AS LONG` in the Libraries
/// Pack's `QB64pe-Json`; measured, `verification\v70_e1`), and a parameter may be `BYVAL`, as in QuickBASIC
/// (`verification\v82_s4d`). With `byref`, a parameter may be `BYREF` (design 4 of `parameter-passing`).
fn param_list_of(p: &mut Parser, library: bool, declare: bool, byref: bool) {
    p.start_node(ParamList);
    p.bump(); // (
    if !p.at(RParen) {
        loop {
            if !param(p, library || declare, byref) {
                break;
            }
            if p.at(Comma) {
                p.bump();
                if declare && p.at_word("AS") && !as_clause(p) {
                    break;
                }
                if declare && p.at(RParen) {
                    break;
                }
            } else {
                break;
            }
        }
    }
    p.expect(RParen, "`,` or `)`");
    p.finish_node();
}

/// `[BYVAL|BYREF] name[suffix][()] [AS type]` (`BYVAL` only with `byval`, `BYREF` only with `byref`). An array
/// parameter's parentheses hold anything (`a(,)`, `a(1)`, `a(n + 1)`, `a(1 TO 5)`), none of which says anything: the
/// old compiler skips every word up to the `)` (`qb64pe.bas` 2882–2904; measured, `verification/v24_x156`, `x157`,
/// `x303`). Only a second `(` and the word `AS` are errors there (`x304`, `x305`). Returns false after an error.
fn param(p: &mut Parser, byval: bool, byref: bool) -> bool {
    if !p.at(Ident) {
        p.syntax_error("expected a parameter name");
        return false;
    }
    p.start_node(Param);
    if p.nth(1) == Some(Ident) && ((byval && p.at_word("BYVAL")) || (byref && p.at_word("BYREF"))) {
        p.bump();
    }
    p.bump();
    let mut ok = true;
    if p.at(LParen) {
        p.bump();
        while !(p.at(RParen) || p.at(LParen) || p.at_word("AS") || p.at_stmt_end()) {
            p.bump();
        }
        if p.at(LParen) || p.at_word("AS") {
            // Measured: "Syntax error - too many opening brackets", "Syntax error - check your brackets".
            p.error("an array parameter's parentheses cannot hold `(` or `AS`");
            p.finish_node();
            return false;
        }
        ok = p.expect(RParen, "`)` after an array parameter");
    }
    if ok && p.at_word("AS") {
        ok = as_clause(p);
    }
    p.finish_node();
    ok
}

/// `EXIT SUB|FUNCTION|FOR|DO|WHILE|SELECT|CASE|DEF`; other `EXIT` forms are not supported yet. A loop or `SELECT`
/// exit needs that block open in the current procedure (measured M4: `EXIT FOR` outside one is an error, also
/// from inside other blocks it is fine).
pub(crate) fn exit_stmt(p: &mut Parser) {
    let span = p.current_span().cover(p.next_span(1));
    if p.nth_is_word(1, "SUB") || p.nth_is_word(1, "FUNCTION") {
        p.start_node(ExitStmt);
        p.bump();
        p.bump();
        p.finish_node();
        return;
    }
    let target = [
        ("FOR", Block::For, "FOR"),
        ("DO", Block::Do, "DO"),
        ("WHILE", Block::While, "WHILE"),
        ("SELECT", Block::Select, "SELECT CASE"),
        ("CASE", Block::Select, "SELECT CASE"),
        ("DEF", Block::DefFn, "DEF FN"),
    ]
    .into_iter()
    .find(|(w, _, _)| p.nth_is_word(1, w));
    match target {
        Some((word, block, opener)) => {
            p.start_node(ExitStmt);
            if !p.inside(block) {
                p.error_at(span, format!("`EXIT {word}` without `{opener}`"));
            }
            p.bump();
            p.bump();
            p.recover();
            p.finish_node();
        }
        None => {
            let text = format!("EXIT {}", qb64rust_base::show_bytes(p.nth_text(1)).to_ascii_uppercase());
            p.unsupported_at(span, format!("`{}`", text.trim_end()));
            p.recover();
        }
    }
}

/// `_CONTINUE` alone on its statement (design D1 of `m4-devices-continue-paths`): an error unless a `FOR`, `DO` or
/// `WHILE` loop of the current body is open, whatever other blocks lie between (`qb64pe.bas` 9734–9756, measured
/// `verification\v47_x01`, `x02`). Anything after it is an error (`_CONTINUE 1`: the old compiler takes the word
/// only as a whole statement and reports "Command not implemented", `v47_x03`).
pub(crate) fn continue_stmt(p: &mut Parser) {
    let span = p.current_span();
    p.start_node(ContinueStmt);
    if !p.ends_at(1) {
        p.error_at(span.cover(p.next_span(1)), "`_CONTINUE` stands alone on its statement");
    } else if !p.inside_loop() {
        p.error_at(span, "`_CONTINUE` outside a `DO`, `FOR` or `WHILE` loop");
    }
    p.bump();
    p.recover();
    p.finish_node();
}

/// `DECLARE SUB|FUNCTION <header>`, or a `DECLARE … LIBRARY` block; other `DECLARE` forms are not supported yet.
/// Returns true for the block (see `Parser::statement`).
pub(crate) fn declare_stmt(p: &mut Parser) -> bool {
    if p.nth_is_word(1, "SUB") || p.nth_is_word(1, "FUNCTION") {
        p.start_node(DeclareStmt);
        p.bump(); // DECLARE
        proc_header(p, false, true);
        p.recover();
        p.finish_node();
        false
    } else if p.nth_is_word(1, "LIBRARY")
        || (["CUSTOMTYPE", "DYNAMIC", "STATIC"].iter().any(|w| p.nth_is_word(1, w)) && p.nth_is_word(2, "LIBRARY"))
    {
        declare_library_block(p);
        true
    } else {
        let span = p.current_span().cover(p.next_span(1));
        let text = format!(
            "DECLARE {}",
            qb64rust_base::show_bytes(p.nth_text(1)).to_ascii_uppercase()
        );
        p.unsupported_at(span, format!("`{}`", text.trim_end()));
        p.recover();
        false
    }
}

/// `DECLARE [CUSTOMTYPE|DYNAMIC|STATIC] LIBRARY ["name", ...]`, then procedure headers up to `END DECLARE`. Only
/// headers, comments and metacommands may stand inside (measured M4: a statement there is an error). After such
/// a statement, or at the end of the file, the block ends with an error and the rest is parsed as usual.
fn declare_library_block(p: &mut Parser) {
    p.start_node(DeclareLibraryBlock);
    let header_span = p.current_span().cover(p.next_span(1));
    p.start_node(DeclareLibraryHeader);
    p.bump(); // DECLARE
    if !p.at_word("LIBRARY") {
        p.bump(); // CUSTOMTYPE, DYNAMIC or STATIC
    }
    p.bump(); // LIBRARY
    if p.at(StringLit) {
        loop {
            p.bump();
            if p.at(StringLit) {
                // Measured: "Expected ," (`verification\v37_x07`).
                p.error("expected `,` between two library names");
                break;
            }
            if !(p.at(Comma) && p.nth(1) == Some(StringLit)) {
                break;
            }
            p.bump();
        }
    } else if !p.at_stmt_end() {
        // Measured: "Expected LIBRARY "..."" (`verification\v37_x05`).
        p.error("a library name stands in quotes: `DECLARE LIBRARY \"name\"`");
    }
    p.finish_node();
    p.header_end();
    loop {
        p.stmt_error = false;
        if p.current().is_none() {
            p.block_error(header_span, "`DECLARE LIBRARY` without `END DECLARE`");
            break;
        }
        if p.skip_blank_or_meta() {
            continue;
        }
        if p.closer_here() == Some(Closer::EndDeclare) {
            p.block_end();
            break;
        }
        if p.at_proc_start() {
            proc_header(p, true, false);
            p.header_end();
            continue;
        }
        p.error("expected a SUB or FUNCTION declaration or `END DECLARE`");
        p.carry_error = true;
        break;
    }
    p.finish_node();
}
