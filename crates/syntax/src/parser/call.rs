//! `CALL name[(args)]` and `name [args]` (design D1). With `CALL`, the parentheses enclose the argument list.
//! Without it, the arguments follow the name without parentheses, so `bump (n)` has one parenthesized argument
//! (passed by value, D4).
//!
//! A statement that starts with a name is also how built-in statements look (`CLS`, `LOCATE , 5`, `COLOR 4, 1`),
//! and many of those have argument forms that are not expression lists. Only `sema` knows the built-in table, so
//! without `CALL` the arguments are parsed quietly: if they do not parse, the rest of the statement goes into an
//! `Error` node inside the `ArgList` and no diagnostic is reported here; `sema` reports the statement.

use super::Parser;
use super::expr::{arg_list, at_byref, expr};
use crate::SyntaxKind::*;

pub(crate) fn call_stmt(p: &mut Parser) {
    if p.at_word("CALL") && p.nth(1) == Some(Ident) && p.template_call() {
        return;
    }
    p.start_node(CallStmt);
    let explicit = p.at_word("CALL");
    if explicit {
        p.bump();
    }
    if !p.at(Ident) {
        p.syntax_error("expected a SUB name after `CALL`");
        p.recover();
        p.finish_node();
        return;
    }
    if explicit && (p.at_word("FIELD") || p.at_word("LSET") || p.at_word("RSET")) {
        // Measured: "Expected CALL sub-name [(...)]" for `CALL FIELD(#1, 4 AS a)`, "Expected LSET/RSET
        // stringvariable=string" for `CALL LSET(a, "x")` (`verification\v30_x123`, `x155`).
        p.error("`CALL` cannot be followed by `FIELD`, `LSET` or `RSET`");
        p.recover();
        p.finish_node();
        return;
    }
    // After `CALL`, a built-in statement with a template keeps the template's forms between the parentheses
    // (measured, `verification\v26_x74`: `CALL _MOUSECURSOR(1, (2, 3))`, `CALL _MOUSEHIDE(_HIDE)`), which are not
    // an expression list: `template_call` above read such a statement, or reported it. What comes here after
    // `CALL` is a SUB's name or a statement with a template of one argument, which is an expression list
    // (`CALL _DEST(h)`).
    // `CALL _MEMPUT(…)` and its kin are the old compiler's error whatever the arguments, which may be its forms
    // with `AS type` (design D2 of `m4-statements-metacommands`; measured, `verification\v32_x89`–`x92`): they are
    // read quietly, and `sema` reports the statement.
    let mem = explicit && ["_MEMGET", "_MEMPUT", "_MEMFILL"].iter().any(|w| p.at_word(w));
    // Where `CALLPARENS` is on, `Show(3, 4)` is a call whose parentheses enclose the argument list, as after
    // `CALL` (design 5 of `call-parens`). A built-in statement's name keeps its forms; a SUB may take a built-in
    // function's name (`abs(-2.5)`, `tests\corpus\slice\s24_proc_names`).
    let paren_call = !explicit
        && p.extensions.is_on(qb64rust_base::extensions::Feature::CallParens)
        && qb64rust_builtins::find_any(p.nth_text(0)).all(|b| b.kind == qb64rust_builtins::Kind::Function);
    super::expr::note_url_name(p);
    p.start_node(NameRef);
    // `a . b 3`, `CALL a . b(3)`: the SUB `a.b` (measured, `verification\v47_x18`, `v55_x61`).
    if !super::decl::declared_name(p) {
        p.bump();
    }
    p.finish_node();
    if mem && p.at(LParen) {
        p.quiet = true;
        p.quiet_failed = false;
        arg_list(p);
        p.quiet = false;
        if p.quiet_failed || !p.at_stmt_end() {
            p.rest_into_error_node();
        }
    } else if explicit {
        if p.at(LParen) {
            arg_list(p);
        }
    } else if paren_call && p.at(LParen) && p.skip_parens(0).is_some_and(|after| p.ends_at(after)) {
        // `Bump (n) + 1` and `Show (3), 4` do not come here: their first parenthesis closes before the end, so
        // they stay calls of the old form, which `sema` refuses with the form to write.
        arg_list(p);
    } else if !p.at_stmt_end() {
        quiet_args(p);
    }
    p.recover();
    p.finish_node();
}

/// Arguments without parentheses: expressions separated by commas, up to the end of the statement. Where `PARAMS`
/// is on an argument may be `BYREF <expr>` (design 4 of `parameter-passing`).
fn quiet_args(p: &mut Parser) {
    p.start_node(ArgList);
    p.quiet = true;
    p.quiet_failed = false;
    loop {
        let ok = if at_byref(p) {
            p.start_node(ByRefArg);
            p.bump(); // BYREF
            let ok = expr(p);
            p.finish_node();
            ok
        } else {
            expr(p)
        };
        if !ok {
            break;
        }
        if p.at(Comma) {
            p.bump();
        } else {
            break;
        }
    }
    // Also when nothing is left (`LOCATE 5,`): the `Error` node, empty then, is what tells `sema`.
    if p.quiet_failed || !p.at_stmt_end() {
        p.rest_into_error_node();
    }
    p.quiet = false;
    p.finish_node();
}
