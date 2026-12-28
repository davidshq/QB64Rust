//! Declarations (design D5): `DIM [SHARED] name[(bounds)] [AS type], ...` and `DIM [SHARED] AS type name, ...`,
//! `REDIM [_PRESERVE] [SHARED] ...`, `SHARED ...`, `STATIC ...`, `COMMON [SHARED] ...`, `ERASE name, ...`,
//! `DEFINT`/`DEFLNG`/`DEFSNG`/`DEFDBL`/`DEFSTR` and `_DEFINE` letter ranges. Type names are kept as words; `sema`
//! decides which it supports. Also `CONST name = expr, ...` and `OPTION word` (design D2 of
//! `m2-control-flow-slice`).

use super::Parser;
use super::blocks::array_bounds;
use super::expr::expr;
use crate::SyntaxKind::{self, *};
use crate::pp::Feature;

pub(crate) fn dim_stmt(p: &mut Parser) {
    p.start_node(DimStmt);
    p.bump(); // DIM
    if p.at_word("SHARED") {
        p.bump();
    }
    if p.at_word("_PRESERVE") {
        p.unsupported("`DIM _PRESERVE`");
    } else {
        leading_as_and_items(p);
    }
    p.recover();
    p.finish_node();
}

/// `REDIM [_PRESERVE] [SHARED] items`; `sema` checks the order of the words. `PRESERVE` and `RETAIN` without their
/// underscore are names like any other (measured, `verification\v24_x254`, `x255`: `REDIM preserve(3)` declares
/// an array; the old compiler rejects `$NOPREFIX`).
pub(crate) fn redim_stmt(p: &mut Parser) {
    p.start_node(RedimStmt);
    p.bump(); // REDIM
    for _ in 0..2 {
        if ["_PRESERVE", "_RETAIN", "SHARED"].iter().any(|w| p.at_word(w)) {
            p.bump();
        }
    }
    p.redim_items = true;
    leading_as_and_items(p);
    p.redim_items = false;
    p.recover();
    p.finish_node();
}

/// `COMMON [SHARED] [/name/] items`.
pub(crate) fn common_stmt(p: &mut Parser) {
    p.start_node(CommonStmt);
    p.bump(); // COMMON
    if p.at_word("SHARED") {
        p.bump();
    }
    if p.at(Slash) {
        p.bump();
        if p.at(Ident) {
            p.bump();
        }
        p.expect(Slash, "`/` after the block name");
    }
    if !p.stmt_error {
        leading_as_and_items(p);
    }
    p.recover();
    p.finish_node();
}

/// `[AS type] item, ...`: with the type first, items take no `AS` of their own.
fn leading_as_and_items(p: &mut Parser) {
    // `DIM SHARED SHARED`: the first item is not named by a word that may stand before it. `REDIM` takes its words
    // itself.
    if !p.redim_items && ["SHARED", "_PRESERVE", "_RETAIN"].iter().any(|w| p.at_word(w)) {
        let word = qb64rust_base::show_bytes(p.nth_text(0));
        p.error(if word.starts_with('_') {
            format!("names starting with `_` are reserved: `{word}`")
        } else {
            format!("name already in use: `{word}`")
        });
        return;
    }
    if p.at_word("AS") && !as_clause_with(p, true) {
        return;
    }
    items(p);
}

/// `ERASE name, ...`; a name may be followed by `()`. A member array (`a(0).b`, `a . b`) is an expression, a
/// `FieldExpr`.
pub(crate) fn erase_stmt(p: &mut Parser) {
    p.start_node(EraseStmt);
    p.bump(); // ERASE
    loop {
        if !p.at(Ident) {
            p.syntax_error("expected an array name");
            break;
        }
        let plain = match p.nth(1) {
            Some(LParen) => p.nth(2) == Some(RParen) && p.nth(3) != Some(Dot),
            Some(Dot) => false,
            _ => true,
        };
        if !plain {
            if !expr(p) {
                break;
            }
        } else {
            p.start_node(NameRef);
            p.bump();
            p.finish_node();
            if p.at(LParen) {
                p.bump();
                p.bump();
            }
        }
        if p.at(Comma) {
            p.bump();
        } else {
            break;
        }
    }
    p.recover();
    p.finish_node();
}

/// The `DEFxxx` words, upper case.
pub(crate) const DEF_TYPE_WORDS: [&str; 5] = ["DEFINT", "DEFLNG", "DEFSNG", "DEFDBL", "DEFSTR"];

/// `DEFINT a-z, x` (and the other `DEFxxx`), or `_DEFINE a-z, x AS type`: letter ranges, each a `LetterRange`.
pub(crate) fn def_type_stmt(p: &mut Parser) {
    p.start_node(DefTypeStmt);
    let define = p.at_word("_DEFINE") || p.at_word("DEFINE");
    p.bump(); // DEFINT ... or _DEFINE
    if define && p.at_word("AS") {
        // No letters: "_DEFINE: Expected ... AS ..." (design D2 of `m4-statements-metacommands`; measured,
        // `verification\v24_x11`, `v57_e07`).
        p.error("`_DEFINE` needs letters before `AS`");
        p.recover();
        p.finish_node();
        return;
    }
    let mut ok = true;
    let mut range;
    loop {
        range = p.nth(1) == Some(Minus);
        if !letter_range(p) {
            ok = false;
            break;
        }
        if p.at(Comma) {
            p.bump();
        } else {
            break;
        }
    }
    if ok && !define && p.at_word("AS") {
        // A `DEFxxx` takes no type: "_DEFINE: Expected - or ," after a letter, "_DEFINE: Expected ," after a range
        // (design D2; measured, `verification\v24_x19`, `v57_e05`, `e06`).
        let msg = if range {
            "expected `,` after the range, not `AS`: only `_DEFINE` takes a type"
        } else {
            "expected `-` or `,` after the letter, not `AS`: only `_DEFINE` takes a type"
        };
        p.error(msg);
    }
    if ok && define {
        if p.at_word("AS") {
            as_clause(p);
        } else {
            p.syntax_error("expected `AS` and a type after the letters");
        }
    }
    p.recover();
    p.finish_node();
}

/// `a` or `a-z`. A letter is one of A to Z or the underscore, which stands for the names that start with one
/// (measured: `DEFINT _, a` and `y-_` are accepted, `verification\v24_x20`, `x21`).
fn letter_range(p: &mut Parser) -> bool {
    let letter = |p: &Parser, n: usize| {
        p.nth(n) == Some(Ident) && {
            let t = p.nth_text(n);
            t.len() == 1 && (t[0].is_ascii_alphabetic() || t[0] == b'_')
        }
    };
    if !letter(p, 0) {
        p.syntax_error("expected a letter or a range of letters (`a-z`)");
        return false;
    }
    p.start_node(LetterRange);
    p.bump();
    let mut ok = true;
    if p.at(Minus) {
        p.bump();
        if letter(p, 0) {
            p.bump();
        } else {
            p.syntax_error("expected a letter after `-`");
            ok = false;
        }
    }
    p.finish_node();
    ok
}

/// `SHARED` or `STATIC` and a list of `DimItem`s (`kind` is `SharedStmt` or `StaticStmt`).
pub(crate) fn list_stmt(p: &mut Parser, kind: SyntaxKind) {
    p.start_node(kind);
    p.bump(); // SHARED or STATIC
    leading_as_and_items(p);
    p.recover();
    p.finish_node();
}

fn items(p: &mut Parser) {
    loop {
        if !dim_item(p) {
            break;
        }
        if p.at(Comma) {
            p.bump();
        } else {
            break;
        }
    }
}

/// `name[(bounds)] [AS type]`; the bounds as in a `TYPE` field (design D2 of `m2-arrays-and-types`). In a `REDIM`
/// the name may be a member array: `name(index).member[(index)]….member(bounds)`, each part's parentheses an
/// `ArrayBounds` (`DimItem::member_path` tells them apart).
pub(super) fn dim_item(p: &mut Parser) -> bool {
    if !p.at(Ident) {
        p.syntax_error("expected a variable name");
        return false;
    }
    p.start_node(DimItem);
    if p.redim_items || !declared_name(p) {
        p.bump();
    }
    let mut ok = !p.at(LParen) || array_bounds(p);
    while ok && p.redim_items && p.at(Dot) {
        p.bump();
        ok = p.expect(Ident, "a member name after `.`") && (!p.at(LParen) || array_bounds(p));
    }
    let ok = ok && (!p.at_word("AS") || as_clause(p));
    // `= value` where `DIMINIT` is on (design 6 of `declare-with-value`). It is read after every item, so that
    // `sema` refuses it in `STATIC`, `REDIM`, `COMMON` and `SHARED` with a message of its own. Not in
    // `_ARRAYCOPY`, which reads its sides as items too: there `=` stays a syntax error.
    let value = p.at(Eq) && !p.array_copy && p.extensions.is_on(qb64rust_base::extensions::Feature::DimInit);
    let ok = ok && (!value || dim_value(p));
    p.finish_node();
    ok
}

/// `= expression` at `=`, as a `DimValue`. False after an error.
fn dim_value(p: &mut Parser) -> bool {
    p.start_node(DimValue);
    p.bump(); // =
    let ok = expr(p);
    p.finish_node();
    ok
}

/// At a name, a name written with blanks around its dots (`a . b`, `a . b . c$`) as a `SpacedName`: the old
/// compiler drops the blanks as it reads the line (measured, `verification\v47_x17`, `x18`, `v55_x59`–`x65`; design
/// D7 of `m4-names-implicit-arrays`). False, with nothing read, for a name without such a dot after it.
pub(super) fn declared_name(p: &mut Parser) -> bool {
    if !(p.at(Ident) && p.nth(1) == Some(Dot) && p.nth(2) == Some(Ident)) {
        return false;
    }
    p.start_node(SpacedName);
    p.bump();
    while p.at(Dot) && p.nth(1) == Some(Ident) {
        p.bump();
        p.bump();
    }
    p.finish_node();
    true
}

/// `CONST name[suffix] = expr {, name[suffix] = expr}`; each item a `ConstItem`.
pub(crate) fn const_stmt(p: &mut Parser) {
    p.start_node(ConstStmt);
    p.bump(); // CONST
    p.in_const = true;
    loop {
        if !const_item(p) {
            break;
        }
        if p.at(Comma) {
            p.bump();
        } else {
            break;
        }
    }
    p.recover();
    p.in_const = false;
    p.finish_node();
}

fn const_item(p: &mut Parser) -> bool {
    if !p.at(Ident) {
        p.syntax_error("expected a constant name");
        return false;
    }
    p.start_node(ConstItem);
    p.bump();
    // `CONST n AS LONG = 3` where `DIMINIT` is on (Q20 of the specification): the constant's type, which `sema`
    // reads as it reads a suffix.
    if p.at_word("AS") && p.extensions.is_on(qb64rust_base::extensions::Feature::DimInit) && !as_clause(p) {
        p.finish_node();
        return false;
    }
    let ok = p.expect(Eq, "`=`") && expr(p);
    p.finish_node();
    ok
}

/// `OPTION` and one word: `BASE n`, `_EXPLICIT` or `_EXPLICITARRAY`. The spellings without the underscore are
/// kept too: they are valid only after `$NOPREFIX`, which `sema` knows about, not the parser.
pub(crate) fn option_stmt(p: &mut Parser) {
    p.start_node(OptionStmt);
    p.bump(); // OPTION
    if p.at_word("BASE") {
        p.bump();
        // Measured (`verification\v24_x69`, `x84`, `x85`): the old compiler reads only the word after `BASE` and
        // ignores what follows it on the statement (`OPTION BASE 0 + 1` is base 0, `OPTION BASE 1 x` base 1).
        // The ignored tokens stay in the statement's node: it has no error.
        if p.expect(Number, "`0` or `1` after `OPTION BASE`") {
            while !p.at_stmt_end() {
                p.bump();
            }
        }
    } else if ["_EXPLICIT", "_EXPLICITARRAY", "EXPLICIT", "EXPLICITARRAY"]
        .iter()
        .any(|w| p.at_word(w))
    {
        // The two options set a precompiler flag (design D7 of `m2-console-screenhide`).
        let feature = if p.at_word("_EXPLICIT") {
            Some(Feature::Explicit)
        } else if p.at_word("_EXPLICITARRAY") {
            Some(Feature::ExplicitArray)
        } else {
            None
        };
        p.bump();
        if let Some(feature) = feature
            && p.at_stmt_end()
        {
            p.pp.met(feature, 1);
        }
    } else {
        p.error("expected `BASE`, `_EXPLICIT` or `_EXPLICITARRAY` after `OPTION`");
    }
    p.recover();
    p.finish_node();
}

/// Whether a list or map type starts at the current token: `LIST OF` or `MAP OF`, in a file with `COLLECTIONS` on
/// (design D2 of `lists-and-maps`). No word is reserved: `LIST` and `MAP` are words only here, after `AS`.
pub(super) fn at_coll_type(p: &Parser) -> bool {
    p.extensions.is_on(qb64rust_base::extensions::Feature::Collections)
        && (p.at_word("LIST") || p.at_word("MAP"))
        && p.nth(1) == Some(Ident)
        && p.nth_text(1).eq_ignore_ascii_case(b"OF")
}

/// `LIST OF part` or `MAP OF part TO part`, at `LIST` or `MAP` ([`at_coll_type`]), as a `CollType`. Returns false
/// after an error.
pub(super) fn coll_type(p: &mut Parser) -> bool {
    coll_type_in(p, false)
}

/// [`coll_type`]; `in_key` inside a map's key type, where every part's words stop at `TO` (`MAP OF LIST OF LONG TO
/// STRING`).
fn coll_type_in(p: &mut Parser, in_key: bool) -> bool {
    p.start_node(CollType);
    let map = p.at_word("MAP");
    p.bump(); // LIST or MAP
    p.bump(); // OF
    let mut ok = coll_part(p, map || in_key, "OF");
    if ok && map {
        if p.at_word("TO") {
            p.bump();
            ok = coll_part(p, in_key, "TO");
        } else {
            p.syntax_error("expected `TO` and the values' type: a map is written `MAP OF keytype TO type`");
            ok = false;
        }
    }
    p.finish_node();
    ok
}

/// A key's or an item's type in a `CollType`, after the word `after`, as a `CollPart`: a nested `CollType`, or type
/// words and an optional `* size`. In a key (`key`), the words stop at `TO`, also in a type nested there.
fn coll_part(p: &mut Parser, key: bool, after: &str) -> bool {
    p.start_node(CollPart);
    let mut ok = true;
    if at_coll_type(p) {
        ok = coll_type_in(p, key);
    } else if !at_type_word(p) || (key && p.at_word("TO")) {
        p.syntax_error(format!("expected a type after `{after}`"));
        ok = false;
    } else {
        while at_type_word(p) && !(key && p.at_word("TO")) && !p.at_stmt_end() {
            p.bump();
        }
        if p.at(Star) {
            p.bump();
            if p.at(Number) || p.at(Ident) {
                p.bump();
            } else {
                p.syntax_error("expected a size after `*`");
                ok = false;
            }
        }
    }
    p.finish_node();
    ok
}

/// `AS <type words> [* size]` at `AS`; the size is a number or a constant's name (`AS STRING * 8`). Returns false
/// after an error.
pub(super) fn as_clause(p: &mut Parser) -> bool {
    as_clause_with(p, false)
}

/// Whether a word of a type may stand here: a name, but not the `IN` of a `FOR EACH` line.
fn at_type_word(p: &Parser) -> bool {
    p.at(Ident) && !(p.type_ends_at_in && p.at_word("IN"))
}

/// Takes one word of a type after `AS`, at an `Ident`; returns whether it was `OR`. Where `REFTYPES` is on,
/// `NOTHING` right after `OR` is a word of the type (`AS Army OR NOTHING`, design D4 of `ref-type`), not a
/// reserved word used as a name; `sema` reads the words.
pub(super) fn bump_type_word(p: &mut Parser, after_or: bool) -> bool {
    if after_or && p.nth_is_ref_word(0, "NOTHING") {
        p.allow_feature_word = true;
    }
    let or = p.at_word("OR");
    p.bump();
    or
}

/// [`as_clause`]; before the names (`leading`: `DIM AS LONG a, b`) the type is one word, or two after
/// `_UNSIGNED`, and the names follow.
fn as_clause_with(p: &mut Parser, leading: bool) -> bool {
    p.start_node(AsClause);
    p.bump();
    if at_coll_type(p) {
        let ok = if leading {
            p.error("a list or map type stands after the name: `DIM names AS LIST OF type`");
            false
        } else {
            coll_type(p)
        };
        p.finish_node();
        return ok;
    }
    let mut ok = true;
    if !at_type_word(p) {
        p.syntax_error("expected a type name after `AS`");
        ok = false;
    } else if leading {
        if (p.at_word("_UNSIGNED") || p.at_word("UNSIGNED")) && p.nth(1) == Some(Ident) {
            p.bump();
        }
        p.bump();
    }
    // The words stop at the `ELSE` of a single-line `IF` (`IF x THEN REDIM a(0) AS LONG ELSE y = 2`).
    let mut after_or = false;
    while !leading && at_type_word(p) && !p.at_stmt_end() {
        after_or = bump_type_word(p, after_or);
    }
    if ok && p.at(Star) {
        p.bump();
        if p.at(Number) || p.at(Ident) {
            p.bump();
        } else {
            p.syntax_error("expected a size after `*`");
            ok = false;
        }
    }
    p.finish_node();
    ok
}
