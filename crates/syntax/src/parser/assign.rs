//! `[LET] target = expression`. The target is a name, or an index, member access or item (`a(1)`, `a(1).b`,
//! `names[0]`).

use super::Parser;
use super::expr::{args_height, expr, fields};
use crate::SyntaxKind::*;

pub(crate) fn assign_stmt(p: &mut Parser) {
    p.start_node(AssignStmt);
    if p.at_word("LET") {
        p.bump();
    }
    if p.at(Ident) && p.at_assign_op(1) {
        p.start_node(NameRef);
        p.bump();
        p.finish_node();
        assign_op(p);
        expr(p);
    } else if p.at(Ident) && p.nth(1) == Some(LParen) {
        if indexed_target(p) && assign_op(p) {
            expr(p);
        }
    } else if p.at(Ident) && matches!(p.nth(1), Some(Dot | LBracket)) {
        if dotted_target(p) && assign_op(p) {
            expr(p);
        }
    } else {
        p.syntax_error("expected `<name> = <expression>`");
    }
    p.recover();
    p.finish_node();
}

/// `target, target, ... = expression`, where `RETURNVALUE` is on (design 6 of `return-value`), at the first target's
/// name. Each target is a name, an element, a member or an item, as an assignment's.
pub(crate) fn multi_assign_stmt(p: &mut Parser) {
    p.start_node(MultiAssignStmt);
    let mut ok = true;
    loop {
        if !multi_target(p) {
            ok = false;
            break;
        }
        if !p.at(Comma) {
            break;
        }
        p.bump();
    }
    if ok && p.expect(Eq, "`=`") {
        expr(p);
    }
    p.recover();
    p.finish_node();
}

/// One target of a [`multi_assign_stmt`]. Returns false after an error.
fn multi_target(p: &mut Parser) -> bool {
    if !p.at(Ident) {
        p.syntax_error("expected a variable to take a result");
        return false;
    }
    match p.nth(1) {
        Some(LParen) => indexed_target(p),
        Some(Dot | LBracket) => dotted_target(p),
        _ => {
            p.start_node(NameRef);
            p.bump();
            p.finish_node();
            true
        }
    }
}

/// The `=` of an assignment, or where `OPASSIGN` is on the `+=`, `-=` or `*=` of a compound one (design 3 of
/// `compound-assign`): both tokens stay in the statement. Returns false after an error.
fn assign_op(p: &mut Parser) -> bool {
    if p.op_eq_at(0) {
        p.bump();
        p.bump();
        return true;
    }
    p.expect(Eq, "`=`")
}

/// `grid[0].Add 5`, `rows(1).Insert 0, 5`: an operation through an item or an element, as an `OpStmt` (design D6 of
/// `lists-and-maps`). `dot` is the token index of the dot before the operation's name
/// ([`Parser::op_stmt_dot`](super::Parser)); the arguments are expressions separated by commas.
pub(crate) fn op_stmt(p: &mut Parser, dot: usize) {
    p.start_node(OpStmt);
    p.op_dot = Some(dot);
    let ok = if p.nth(1) == Some(LParen) {
        indexed_target(p)
    } else {
        dotted_target(p)
    };
    p.op_dot = None;
    let call_parens = p.extensions.is_on(qb64rust_base::extensions::Feature::CallParens);
    if ok && call_parens && p.at(LParen) && p.skip_parens(0).is_some_and(|after| p.ends_at(after)) {
        // `grid[0].Add(5)` where `CALLPARENS` is on: the parentheses are the statement's (design 5 of
        // `call-parens`).
        super::expr::arg_list(p);
    } else if ok && !p.at_stmt_end() {
        p.start_node(ArgList);
        while expr(p) && p.at(Comma) {
            p.bump();
        }
        p.finish_node();
    }
    p.recover();
    p.finish_node();
}

/// `name(args)` and any member accesses after it, as a `CallExpr` or `FieldExpr`. Returns false after an error.
fn indexed_target(p: &mut Parser) -> bool {
    p.eat_trivia();
    let cp = p.builder.checkpoint();
    // The target is an expression node in the place of a top-level expression; its depth counts as one.
    p.expr_nesting += 1;
    p.start_node(CallExpr);
    p.start_node(NameRef);
    p.bump();
    p.finish_node();
    let args = args_height(p, false);
    p.finish_node();
    let ok = args.is_some_and(|h| fields(p, cp, h + 1).is_some());
    p.expr_nesting -= 1;
    ok
}

/// `name . member ...` (blanks around the dot, `lexer.rs`) or `name[key] ...`, as a `FieldExpr` or an `ItemExpr`.
/// Returns false after an error.
fn dotted_target(p: &mut Parser) -> bool {
    p.eat_trivia();
    let cp = p.builder.checkpoint();
    p.expr_nesting += 1;
    p.start_node(NameRef);
    p.bump();
    p.finish_node();
    let ok = fields(p, cp, 1).is_some();
    p.expr_nesting -= 1;
    ok
}
