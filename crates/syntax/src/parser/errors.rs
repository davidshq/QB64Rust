//! Labels and error handling (design D1 of `m2-procedures-and-errors`): `name:`, `ON ERROR GOTO`, `RESUME` and
//! `ERROR`. BASIC PDS 7.1's `ON LOCAL ERROR` is read only to be rejected with a clear error.
//!
//! A label is a name without suffix followed by `:` at the start of a statement, when the name is not a reserved
//! word (the old compiler's `validlabel`). The old compiler also refuses built-in names (`CLS:` is a call of `CLS`)
//! and may read a SUB name as a call. The parser knows the two built-in statements it parses itself (`END`,
//! `SYSTEM`); it cannot see the other built-ins or the procedures, so `sema` rejects those labels.

use super::expr::{arg_list, expr};
use super::{Parser, keywords, name_part};
use crate::SyntaxKind::*;

impl Parser<'_, '_> {
    /// At `name:` that can be a label.
    pub(super) fn at_label(&self) -> bool {
        if !self.at(Ident) || self.nth(1) != Some(Colon) {
            return false;
        }
        let text = self.nth_text(0);
        name_part(text) == text
            && !keywords::is_keyword_in(text, self.extensions)
            && !self.at_word("END")
            && !self.at_word("SYSTEM")
            && !self.at_try_word("TRY")
            && !self.at_try_word("CATCH")
            && !self.at_try_word("FINALLY")
    }
}

/// `name:` at a label.
pub(crate) fn label_def(p: &mut Parser) {
    p.start_node(LabelDef);
    p.bump(); // name
    p.bump(); // :
    p.finish_node();
}

/// The words read as events after `ON`. The old compiler has three events, `TIMER`, `KEY` and `STRIG`; `PEN`,
/// `COM` and `UEVENT` are read here too so that `sema` rejects them as events (measured, `verification\
/// v42_x17`–`x19`). The switches (`TIMER ON`, `KEY(1) OFF`) are built-in statements read by their template.
/// `PLAY`, an event of QuickBASIC, is none to the old compiler: `ON PLAY(5) GOSUB 10` is `ON <number> GOSUB` with
/// the function, and `PLAY ON` is an error (measured, `verification/v29_x61`–`x64`).
pub(crate) const EVENT_WORDS: [&str; 6] = ["TIMER", "KEY", "STRIG", "PEN", "COM", "UEVENT"];

/// `ON ERROR GOTO …`, `ON <event>[(args)] GOSUB label` (or a SUB's name: `ON TIMER(1) handler`), or
/// `ON expr GOTO|GOSUB target, ...`.
pub(crate) fn on_stmt(p: &mut Parser) {
    if p.nth_is_word(1, "ERROR") {
        on_error(p);
    } else if p.nth_is_word(1, "LOCAL") && p.nth_is_word(2, "ERROR") {
        on_local_error(p);
    } else if EVENT_WORDS.iter().any(|w| p.nth_is_word(1, w)) && !p.nth_is_word(1, "KEY") || on_key_event(p) {
        on_event(p);
    } else {
        on_jump(p);
    }
}

/// `ON KEY(n) …` is an event; `ON KEY` alone or `ON key …` (a variable `key` is not allowed: `KEY` is reserved)
/// cannot be anything else, so `KEY` followed by `(` is the event form.
fn on_key_event(p: &Parser) -> bool {
    p.nth_is_word(1, "KEY") && p.nth(2) == Some(LParen)
}

fn on_event(p: &mut Parser) {
    p.start_node(OnEventStmt);
    p.bump(); // ON
    p.bump(); // TIMER, KEY, ...
    if let Some(n) = gosub_inside_parens(p) {
        // `ON STRIG(1 GOSUB h`: the old compiler's "Expected )" (design D2 of `m4-statements-metacommands`;
        // measured, `verification\v47_x08`, `v57_e01`, `e02`).
        for _ in 0..n {
            p.bump();
        }
        p.error("expected `)` before `GOSUB`");
        p.rest_into_error_node();
        p.finish_node();
        return;
    }
    if p.at(LParen) && !arg_list(p) {
        p.recover();
        p.finish_node();
        return;
    }
    let gosub = p.at_word("GOSUB");
    if gosub {
        p.bump();
    }
    if p.at(Ident) || p.at(Number) {
        p.bump();
        // A SUB's argument: `ON TIMER(1) handler 5`.
        if !gosub && !p.at_stmt_end() {
            expr(p);
        }
    } else {
        p.syntax_error("expected `GOSUB` and a label, or a SUB's name");
    }
    p.recover();
    p.finish_node();
}

/// At the `(` of an event's argument: how many tokens ahead a `GOSUB` stands inside the parentheses, before its
/// `)`, on the same line; `None` when there is none.
fn gosub_inside_parens(p: &Parser) -> Option<usize> {
    if !p.at(LParen) {
        return None;
    }
    let mut depth = 0;
    let mut n = 0;
    loop {
        match p.nth(n) {
            None | Some(Newline | Colon | MetaComment) => return None,
            Some(LParen) => depth += 1,
            Some(RParen) => {
                depth -= 1;
                if depth == 0 {
                    return None;
                }
            }
            Some(Ident) if depth == 1 && p.nth_is_word(n, "GOSUB") => return Some(n),
            Some(_) => {}
        }
        n += 1;
    }
}

/// `ON expr GOTO|GOSUB target, ...`; a target is a label or a line number, and may be left out.
fn on_jump(p: &mut Parser) {
    p.start_node(OnJumpStmt);
    p.bump(); // ON
    if expr(p) {
        if p.at_word("GOTO") || p.at_word("GOSUB") {
            p.bump();
            loop {
                if p.at(Ident) || p.at(Number) {
                    p.bump();
                }
                if p.at(Comma) {
                    p.bump();
                } else {
                    break;
                }
            }
        } else {
            p.syntax_error("expected `GOTO` or `GOSUB`");
        }
    }
    p.recover();
    p.finish_node();
}

/// `ON ERROR GOTO label`, `ON ERROR GOTO 0`, and QB64's `ON ERROR GOTO _NEWHANDLER label` / `_LASTHANDLER`.
fn on_error(p: &mut Parser) {
    for (n, lead, word) in [(1, "ON", "ERROR"), (2, "ON ERROR", "GOTO")] {
        if p.nth_is_word(n, word) {
            continue;
        }
        if p.ends_at(n) {
            let span = p.current_span().cover(p.next_span(n - 1));
            p.error_at(span, format!("expected `{word}` after `{lead}`"));
        } else {
            let span = p.current_span().cover(p.next_span(n));
            let next = qb64rust_base::show_bytes(&p.nth_text(n).to_ascii_uppercase());
            p.unsupported_at(span, format!("`{lead} {next}`"));
        }
        p.recover();
        return;
    }
    p.start_node(OnErrorStmt);
    p.bump(); // ON
    p.bump(); // ERROR
    p.bump(); // GOTO
    // `_LASTHANDLER label` and `_NEWHANDLER 0` too, so that the checker gives their errors.
    if (p.at_word("_NEWHANDLER") || p.at_word("_LASTHANDLER")) && matches!(p.nth(1), Some(Ident | Number)) {
        p.bump();
    }
    if p.at(Ident) || p.at(Number) {
        p.bump();
    } else {
        p.syntax_error("expected a label or `0` after `ON ERROR GOTO`");
    }
    p.recover();
    p.finish_node();
}

/// `ON LOCAL ERROR …`, a form of BASIC PDS 7.1 that QB64pe does not have. QB64pe rejects it as "Name already in
/// use (ERROR)", in a SUB and in the main module (measured, `verification\v17_d_err_on_local_error_sub`,
/// `_main`). It is a plain error, not "not supported yet", and it says what a port does instead. The
/// `ON ERROR GOTO 0` is part of that: a handler set in a SUB stays active after the SUB returns, where `ON LOCAL
/// ERROR` ends with its SUB (measured, `verification\v17_d_on_error_sub_stays`).
fn on_local_error(p: &mut Parser) {
    let span = p.current_span().cover(p.next_span(2));
    p.error_at(
        span,
        "`ON LOCAL ERROR` is BASIC PDS 7.1's, and QB64 does not have it: use `ON ERROR GOTO` with the handler in \
         the main module, and `ON ERROR GOTO 0` before the SUB ends",
    );
    p.recover();
}

/// `RESUME`, `RESUME 0`, `RESUME NEXT` or `RESUME label`.
pub(crate) fn resume_stmt(p: &mut Parser) {
    p.start_node(ResumeStmt);
    p.bump(); // RESUME
    if p.at(Ident) || p.at(Number) {
        p.bump();
    }
    p.recover();
    p.finish_node();
}

/// `ERROR n`, and `ERROR n, message$` where `TRYCATCH` is on (OpenSpec change `try-catch`, design D8).
pub(crate) fn error_stmt(p: &mut Parser) {
    p.start_node(ErrorStmt);
    p.bump(); // ERROR
    expr(p);
    if p.at(Comma) && p.extensions.is_on(qb64rust_base::extensions::Feature::TryCatch) {
        p.bump();
        expr(p);
    }
    p.recover();
    p.finish_node();
}
