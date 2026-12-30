//! Parse snapshots for each statement form of the slice, precedence, and recovery (task 3.2).

use qb64rust_base::edition::Edition;
use qb64rust_base::{Platform, SourceMap};
use qb64rust_syntax::tree::print;
use qb64rust_syntax::{NoLoader, ParsedProgram, dump_tree, parse_settled, parse_settled_strict};

fn parse_one(src: &[u8]) -> ParsedProgram {
    let mut map = SourceMap::new();
    let file = map.add("t.bas", src.to_vec());
    parse_settled(&mut map, file, &mut NoLoader)
}

fn tree(src: &str) -> String {
    let mut map = SourceMap::new();
    let file = map.add("t.bas", src.as_bytes().to_vec());
    let program = parse_settled(&mut map, file, &mut NoLoader);
    let p = program.main();
    assert_eq!(print(&p.green, src.as_bytes()), src.as_bytes(), "round trip");
    let mut out = dump_tree(p.root(), src.as_bytes());
    for d in p.diagnostics.list() {
        out.push_str(&d.render(&map));
        out.push('\n');
    }
    out
}

#[test]
fn metacommand_and_comments() {
    insta::assert_snapshot!(tree("$CONSOLE:ONLY\n' c\nREM r\nEND\n"));
}

#[test]
fn system_with_and_without_exit_code() {
    insta::assert_snapshot!(tree("SYSTEM\nsystem: END\nSYSTEM 3\n"));
}

#[test]
fn print_forms() {
    insta::assert_snapshot!(tree("PRINT \"a\"; x; -3, 1.5;\n? \"[\" \"a\"1; x \"b\" \"]\"\nPRINT\n"));
}

/// `PRINT` and `LPRINT` take a `NOT` after an item with no separator (`DIVERGENCES-QB64PE.md` D-119). `PRINT #`, the
/// values after `USING`, other operators' places and other statements do not.
#[test]
fn print_not_without_separator() {
    let errors = |src: &str| parse_one(src.as_bytes()).main().diagnostics.list().len();
    for src in [
        "PRINT 15 NOT 7\n",
        "? x NOT 7 NOT 3;\n",
        "LPRINT (15) not 7\n",
        "PRINT 1 NOT 2 USING \"#\"; 3\n",
        "IF 1 THEN PRINT 15 NOT 7 ELSE PRINT 1\n",
    ] {
        assert_eq!(errors(src), 0, "{src}");
    }
    for src in [
        "PRINT #1, 15 NOT 7\n",
        "PRINT USING \"#\"; 15 NOT 7\n",
        "PRINT ABS(15 NOT 7)\n",
        "PRINT (15 NOT 7)\n",
        "WRITE 15 NOT 7\n",
        "x = 15 NOT 7\n",
        "PRINT 15 7\n",
    ] {
        assert_ne!(errors(src), 0, "{src}");
    }
}

#[test]
fn dim_forms() {
    insta::assert_snapshot!(tree("DIM a AS LONG, b$, c AS _INTEGER64\n"));
}

/// Array bounds in `DIM`, `DIM SHARED`, `STATIC` and `SHARED` (design D2 of `m2-arrays-and-types`).
#[test]
fn dim_array_forms() {
    insta::assert_snapshot!(tree(
        "DIM a(5) AS LONG, b(1 TO 3, -2 TO n), c$(2)\nDIM SHARED d(0)\nSTATIC e(4) AS t\nSHARED f() AS LONG, g\n"
    ));
}

/// A DOS end-of-file byte (0x1A) ending a line is whitespace, as the old compiler's line reader drops it
/// (`qb64pe.bas` 28060); one inside a line is still an error.
#[test]
fn eof_byte_at_line_end() {
    for src in [&b"PRINT 1\n\x1a"[..], b"PRINT 1\x1a\nPRINT 2\n", b"PRINT 1\r\n\x1a\r\n"] {
        let p = parse_one(src);
        assert!(p.main().diagnostics.list().is_empty(), "{src:?}");
        assert_eq!(print(&p.main().green, src), src);
    }
    assert!(!parse_one(b"PRINT \x1a 1\n").main().diagnostics.list().is_empty());
}

#[test]
fn dim_bounds_accessor() {
    use qb64rust_syntax::ast::{DimStmt, SourceFile};
    let src = b"DIM a(5) AS LONG, b(1 TO 3, 2), c\n";
    let program = parse_one(src);
    let root = SourceFile::cast(program.main().root()).unwrap();
    let dim = root.statements().find_map(DimStmt::cast).unwrap();
    let shapes: Vec<Vec<(bool, bool)>> = dim
        .items()
        .map(|i| {
            i.bounds()
                .map(|b| b.ranges().iter().map(|(l, u)| (l.is_some(), u.is_some())).collect())
                .unwrap_or_default()
        })
        .collect();
    assert_eq!(shapes, [vec![(false, true)], vec![(true, true), (false, true)], vec![]]);
    assert!(dim.items().all(|i| i.name().is_some()));
    assert!(dim.items().next().unwrap().as_clause().is_some());
}

#[test]
fn assignments() {
    insta::assert_snapshot!(tree("x = 1: LET y% = x + 2\n"));
}

#[test]
fn call_with_optional_argument() {
    insta::assert_snapshot!(tree("PRINT INSTR(3, s$, \"l\"); INSTR(s$, \"l\")\n"));
}

#[test]
fn precedence() {
    insta::assert_snapshot!(tree(
        "x = -2 ^ 2 + 2 ^ -3 * 4 - a MOD b \\ c * d\ny = NOT a = b AND c OR d\n"
    ));
}

/// Only the edition `next` has a `+` before an operand (OpenSpec change `next-numbers`).
#[test]
fn prefix_plus() {
    let errors = |edition: Edition, src: &str| {
        let mut map = SourceMap::new();
        let file = map.add("t.bas", src.as_bytes().to_vec());
        let strict = edition.defaults().strict();
        let p = parse_settled_strict(Platform::Windows, strict, &mut map, file, &mut NoLoader);
        assert_eq!(print(&p.main().green, src.as_bytes()), src.as_bytes(), "round trip");
        p.main().diagnostics.list().len()
    };
    for src in ["PRINT +5\n", "x = +n\n", "x = 2 * +n\n", "PRINT 2 ^ +2; +(2 + 3); +d\n"] {
        assert_eq!(errors(Edition::Next, src), 0, "{src}");
        assert_ne!(errors(Edition::Qb64pe, src), 0, "{src}");
    }
    // A `+` after another sign is read in both.
    for edition in [Edition::Next, Edition::Qb64pe] {
        assert_eq!(errors(edition, "PRINT -+3; 5 - +3\n"), 0);
    }
}

#[test]
fn two_errors_reported() {
    // Errors on lines 2 and 5, one each; the statements around them parse.
    insta::assert_snapshot!(tree("x = 1\nREDIM c(3): PRINT i\nPRINT x\nPRINT x;\nPRINT (2\nEND\n"));
}

#[test]
fn const_forms() {
    insta::assert_snapshot!(tree(
        "CONST a = 1\nCONST b% = 2.5, c$ = \"x\" + \"y\", d# = -a ^ 2\nIF 1 THEN CONST e = 4\nSUB s\n  CONST f& = a * 2\nEND SUB\n"
    ));
}

#[test]
fn const_errors() {
    // One error per statement; the statements after each parse. `ROOT` is an operator only in a `CONST` value
    // (marked "not supported yet" there), elsewhere a plain syntax error.
    insta::assert_snapshot!(tree(
        "CONST\nCONST a\nCONST a = 1,\nCONST 5 = 1\nCONST a = 1 2\nCONST r = 20 ROOT 3\nCONST q = (8 ROOT 3) + 1\nx = 20 ROOT 3\nPRINT a\n"
    ));
}

#[test]
fn const_operator_operands() {
    // In a `CONST`, an operator word where a value is expected is an error, also after `NOT`; `1 OR` at the end
    // of the line is the plain error; outside a `CONST` `OR` is the old compiler's error too ("Expected
    // variable/value before 'OR'", design D2 of `m4-statements-metacommands`).
    insta::assert_snapshot!(tree(
        "CONST c = OR\nCONST d = NOT OR\nCONST e = 1 OR\nCONST f = AND 1\nCONST g = MOD\nx = OR\nPRINT x\n"
    ));
}

#[test]
fn option_forms() {
    insta::assert_snapshot!(tree(
        "OPTION BASE 1\nOPTION _EXPLICIT: DIM x\nOPTION _EXPLICITARRAY\nOPTION EXPLICIT\nSUB s\n  OPTION _EXPLICIT\nEND SUB\n"
    ));
}

#[test]
fn option_errors() {
    // `option` alone or before `=` is a name (not a reserved word).
    insta::assert_snapshot!(tree(
        "OPTION BASE\nOPTION FOO\nOPTION _EXPLICIT 1\noption = 3\nOPTION\n"
    ));
}

#[test]
fn sub_and_function_definitions() {
    insta::assert_snapshot!(tree(
        "SUB s (a AS LONG, b$, c)\n  PRINT a\nEND SUB\nFUNCTION f& (x AS _UNSIGNED LONG)\n  f& = x\nEND FUNCTION\nSUB t\nEND SUB\nPRINT f&(1)\n"
    ));
}

#[test]
fn calls() {
    insta::assert_snapshot!(tree("CALL s(n, 2)\nCALL t\ns n, \"x\"\ns (n)\nt\nbump n + 1: t\n"));
}

/// Without `CALL`, arguments that are not an expression list are kept in an `Error` node with no diagnostic (`t ,
/// 5`: a built-in statement without a template, or a SUB); with `CALL` they are an error. In parentheses an
/// argument may be left out (`CALL s(1,)`); `sema` reports that. Built-in statements with a template (`LOCATE , 5`,
/// `COLOR 4,`) are read by it (task 7.5).
#[test]
fn call_arguments_the_parser_cannot_read() {
    insta::assert_snapshot!(tree("LOCATE , 5\nCOLOR 4,\ns (1, 2)\nCALL s(1,)\nCALL s(1 2)\nt , 5\n"));
}

/// Member access after an index or a member (`.` is a `Dot` token there), with blanks around the dot; a dotted
/// name (`a.b`) stays one name.
#[test]
fn member_access() {
    insta::assert_snapshot!(tree("PRINT a(1).b.c(2), a(2) .b, a(2). b, a.b\na(i).x(j).y = q(1).r\n"));
}

/// A declared name with blanks around its dots is one `SpacedName` (design D7 of `m4-names-implicit-arrays`): in
/// `DIM`, `DIM SHARED` and a list, with bounds and a suffix, a SUB and a FUNCTION with `STATIC`, and a call
/// statement with and without `CALL`. `REDIM` keeps its member path.
#[test]
fn declared_names_with_blanks_around_dots() {
    insta::assert_snapshot!(tree(
        "DIM a . b AS LONG, c . d . e(3), f . g$\nDIM SHARED h . i\nREDIM j(1) . k(2)\na . b 3\nCALL a . b(3)\nSUB a . b (n) STATIC\nEND SUB\nFUNCTION f . g$\nEND FUNCTION\n"
    ));
}

#[test]
fn exit_declare_shared_static() {
    insta::assert_snapshot!(tree(
        "DECLARE SUB s (a AS LONG)\nDECLARE FUNCTION f$ ()\nDIM SHARED g AS LONG, h$\nSUB s (a AS LONG)\n  SHARED k AS LONG, m\n  STATIC c AS LONG\n  EXIT SUB\nEND SUB\n"
    ));
}

/// `DATA` holds one `DataText` token; `READ` targets are expressions; `RESTORE` takes a label or a number. Text
/// after a closing quote is an error, as in the old compiler.
#[test]
fn data_read_restore() {
    insta::assert_snapshot!(tree(
        "DATA 1, \"a, b\": READ x, a$(2), t(1).f\nRESTORE\nRESTORE lab\nRESTORE 100\nDATA\nDATA \"a\" b, 2\n"
    ));
}

/// Declarations (design D5, task 7.2): `DEFxxx` and `_DEFINE` letter ranges, `DIM AS type` lists, fixed-length
/// strings, `REDIM` with `_PRESERVE`/`SHARED` and a member array, `COMMON` with a block name, `ERASE` of a plain
/// array and a member array (also with blanks around the dot), `STATIC AS`, array parameters and `STATIC` after a
/// header, a type name as an argument.
#[test]
fn declarations() {
    insta::assert_snapshot!(tree(
        "DEFINT A-Z, i\n_DEFINE m AS _UNSIGNED LONG\nDIM AS LONG a, b(3)\nDIM s AS STRING * 8\nREDIM SHARED _PRESERVE r(1 TO 2)\nREDIM w(0).v(3)\nCOMMON SHARED /blk/ c()\nERASE r, w(0).v, a . s\nSTATIC AS LONG st\nSUB p (x(), y( ,) AS LONG) STATIC\nEND SUB\nv = VAL(\"1\", _UNSIGNED _INTEGER64)\n"
    ));
}

/// The forms of `m3-mem` (task 4.1): a type argument with `* n` after `STRING` or `_BIT` (`_MEMGET(m, o, STRING *
/// 4)`, `_MK$(_BIT * 4, x)`), a user type's name there being an expression; `_MEMPUT` and `_MEMFILL` with and
/// without `AS type`; the `_MEMGET` statement as a call.
#[test]
fn mem_forms() {
    insta::assert_snapshot!(tree(
        "s = _MEMGET(m, o, STRING * 4)\nx = _MEMGET(m, o, _UNSIGNED _BYTE)\nu = _MEMGET(m, o, t)\ns = _MK$(_BIT * 4, x)\n_MEMPUT m, o, 7 AS LONG\n_MEMPUT m, o, k\n_MEMFILL m, o, 8, \"ab\"\n_MEMGET m, o, k\n"
    ));
}

/// The preprocessor (design D8): every `$…` line is a `MetaStmt`; a branch not taken is one `InactiveCode` node
/// (here holding a nested `$IF`, an unclosed `FOR` and garbage), up to the `$ELSE` of its level; a `$IF` inside a
/// `FOR` body; the `$IF` and block entries nest.
#[test]
fn preprocessor() {
    insta::assert_snapshot!(tree(
        "$IF LINUX THEN\n$IF WIN THEN\nFOR i = 1 TO\n$END IF\n(((\n$ELSE\nPRINT 1\n$END IF\nFOR i = 1 TO 2\n  $IF WIN THEN\n  PRINT i\n  $END IF\nNEXT\n$LET A = 1\n"
    ));
}

/// Line numbers (measured M3): at the start of a line, also alone, before `:`, a comment, a label, glued to the
/// statement, with a decimal point or a suffix, and before `END SUB`. After a label or a `:` a number is an error.
/// `GOTO`/`GOSUB`/`RETURN` take a label or a number. Before a `SUB` header a number is allowed, and inside a `SUB`
/// such a header is still the nested-procedure error (`verification\v16_m3_sub_header`, `v16_m3_nested_sub`).
#[test]
fn line_numbers_and_jumps() {
    insta::assert_snapshot!(tree(
        "10 PRINT 1\n20 :\n30\n  40 ' c\n50 lab: GOTO 10\n60PRINT 2\n10.5 GOSUB lab\n70& RETURN\nRETURN 30\nSUB s\n80 END SUB\nlab2: 90 PRINT\nPRINT: 100\nGOTO\n110 SUB u\n120 SUB v\nEND SUB\n"
    ));
}

/// In a one-line `IF`, a bare `RETURN` ends at `ELSE` instead of taking it as its label; `RETURN lab ELSE` keeps
/// its label (`verification\v17_d_return_before_else`).
#[test]
fn return_before_else() {
    insta::assert_snapshot!(tree(
        "IF a THEN RETURN ELSE PRINT 1\nIF a THEN RETURN lab ELSE PRINT 2\n"
    ));
}

/// An array element assignment is not a call: `a(1) = 2` is an `AssignStmt` (`sema` says arrays are not
/// supported). With a `,` outside parentheses it is a call: `s (5 / 2) = 2, 0` is a `CallStmt`.
#[test]
fn array_assignment_is_not_a_call() {
    insta::assert_snapshot!(tree("a(1) = 2\ns (5 / 2) = 2, 0\n"));
}

#[test]
fn recovery_nested_sub() {
    insta::assert_snapshot!(tree("SUB a\n  PRINT 1\nSUB b\n  PRINT 2\nEND SUB\nPRINT 3\n"));
}

#[test]
fn recovery_missing_end_sub() {
    insta::assert_snapshot!(tree("PRINT 0\nSUB a\n  PRINT 1\n"));
}

#[test]
fn recovery_stray_end_sub() {
    insta::assert_snapshot!(tree("PRINT 0\nEND SUB\nPRINT 1\n"));
}

/// `END FUNCTION` closes a SUB with no error, as in QB64pe (`verification\v100_a1`); the edition `next` refuses it in
/// the checker.
#[test]
fn recovery_wrong_end_kind() {
    insta::assert_snapshot!(tree("SUB a\n  PRINT 1\nEND FUNCTION\nPRINT 2\n"));
}

/// A file that ends inside a SUB with no line end after the last statement.
#[test]
fn file_ends_inside_a_sub() {
    insta::assert_snapshot!(tree("SUB a\nPRINT 1"));
}

/// A header with an error still parses its body; `FUNCTION f AS LONG` is rejected (the old compiler does too).
#[test]
fn header_errors() {
    insta::assert_snapshot!(tree(
        "FUNCTION f (a) AS LONG\nf = 1\nEND FUNCTION\nSUB\nEND SUB\nSUB s (BYVAL x)\nEND SUB\n"
    ));
}

/// A `DECLARE` outside a library takes a FUNCTION's type after `AS`, which the old compiler skips with the line
/// (`verification\v79_a1`); inside `DECLARE LIBRARY` it is still an error.
#[test]
fn declare_function_as_type() {
    let ok = parse_one(b"DECLARE FUNCTION f (x AS LONG) AS LONG\nDECLARE FUNCTION g AS _UNSIGNED _INTEGER64\n");
    assert!(
        ok.main().diagnostics.list().is_empty(),
        "{:?}",
        ok.main().diagnostics.list()
    );
    let bad = parse_one(b"DECLARE LIBRARY\nFUNCTION h (BYVAL x AS LONG) AS LONG\nEND DECLARE\n");
    let errors: Vec<_> = bad
        .main()
        .diagnostics
        .list()
        .iter()
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(
        errors,
        ["a FUNCTION's type is given by a suffix on its name, not by `AS`"]
    );
}

/// QuickBASIC's `CDECL` after the name of a `DECLARE` outside a library, alone or before `ALIAS`: the old compiler
/// skips the line (`verification\v82_s4c`). In a definition it is still an error.
#[test]
fn declare_cdecl() {
    let ok = parse_one(
        b"DECLARE SUB s CDECL (x AS INTEGER)\nDECLARE FUNCTION f% cdecl ALIAS \"_f\" (x AS INTEGER)\nDECLARE SUB t CDECL\n",
    );
    assert!(
        ok.main().diagnostics.list().is_empty(),
        "{:?}",
        ok.main().diagnostics.list()
    );
    let bad = parse_one(b"SUB s CDECL (x AS INTEGER)\nEND SUB\n");
    assert!(!bad.main().diagnostics.list().is_empty());
}

/// `BYVAL` before a parameter of a `DECLARE` outside a library, as in QuickBASIC: the old compiler skips the line
/// (`verification\v82_s4d`). On a `SUB` line it is still an error.
#[test]
fn declare_byval() {
    let ok = parse_one(
        b"DECLARE SUB s (BYVAL x AS INTEGER, y)\nDECLARE FUNCTION f% CDECL ALIAS \"_f\" (BYVAL x AS INTEGER)\n",
    );
    assert!(
        ok.main().diagnostics.list().is_empty(),
        "{:?}",
        ok.main().diagnostics.list()
    );
    let bad = parse_one(b"SUB s (BYVAL x AS INTEGER)\nEND SUB\n");
    assert!(!bad.main().diagnostics.list().is_empty());
}

#[test]
fn labels() {
    // A label on its own line, before a statement; after a `:` a name and a colon are a call (`b.c`, measured
    // `verification\v16_m3_call_after_colon`); `a$:` and keywords are not labels; `END:` and `SYSTEM:` are the
    // statements.
    insta::assert_snapshot!(tree(
        "handler:\nback: PRINT 1\na: b.c: PRINT 2\nx$: PRINT 3\nEND: SYSTEM:\n"
    ));
}

#[test]
fn error_handling_statements() {
    insta::assert_snapshot!(tree(
        "ON ERROR GOTO h\nON ERROR GOTO 0\nRESUME\nRESUME 0\nRESUME NEXT\nRESUME back\nERROR 5\nERROR k + 1\n"
    ));
}

#[test]
fn error_handling_statement_errors() {
    insta::assert_snapshot!(tree(
        "ON ERROR GOTO\nON ERROR RESUME NEXT\nON TIMER(1) GOSUB t\nRESUME NEXT x\nERROR\nON ERROR GOTO h 1\nON\nON ERROR\n"
    ));
}

#[test]
fn unsupported_statement_message() {
    let p = parse_one(b"PRINT 1\n\nBASE 1\n");
    let diags = p.diagnostics();
    let d = &diags.list()[0];
    assert_eq!(d.message, "statement `BASE`");
    assert!(d.unsupported);
    assert_eq!(d.span.start, 9);
}

/// A `TO` the parser does not expect in an `_ARRAYCOPY` is a plain syntax error, not "not supported yet" (design D2
/// of `m3-arraycopy`; `verification\v41_x02`, `x04`, `x35`, which the old compiler rejects); elsewhere it keeps its
/// mark.
#[test]
fn array_copy_unexpected_to() {
    for (src, message) in [
        (
            "_ARRAYCOPY a() TO b() TO c()\n",
            "one `TO` stands between the source and the destination of `_ARRAYCOPY`",
        ),
        ("_ARRAYCOPY a( TO b()\n", "expected an expression"),
        ("_ARRAYCOPY m(1 TO 2 TO 3, 1 TO 2) TO n(0, 0)\n", "expected `,` or `)`"),
    ] {
        let p = parse_one(src.as_bytes());
        let diags = p.diagnostics();
        assert_eq!(diags.list().len(), 1, "{src}");
        let d = &diags.list()[0];
        assert_eq!(d.message, message);
        assert!(!d.unsupported, "{src}");
    }
    let p = parse_one(b"PRINT 1 TO 2\n");
    assert!(p.diagnostics().list()[0].unsupported);
}

/// Event handlers, switches and `KEY`'s own forms (design D1 of `m3-events`): a SUB handler's argument; the
/// switches read by their template; `KEY ON|OFF|LIST` and `KEY n, text$` as a `KeyStmt`, `KEY(0) ON` not.
#[test]
fn event_forms() {
    insta::assert_snapshot!(tree(
        "ON TIMER(1) s 5\nON KEY(2) GOSUB h\nTIMER(t) FREE\nTIMER ON\nKEY(0) ON\nKEY ON\nKEY LIST\nKEY 15, x$\n"
    ));
}

/// `KEY ON` with more after it is a syntax error (`verification\v42_x25`: "Expected KEY ON only"); a switch form
/// outside the template is the template's error (`x15`, `x16`). None is "not supported yet".
#[test]
fn event_form_errors() {
    for (src, message) in [
        ("KEY ON 1\n", "expected the end of the statement after `KEY ON`"),
        ("KEY LIST 2\n", "expected the end of the statement after `KEY LIST`"),
        ("KEY 1 2, x$\n", "expected `,` and the key's text"),
    ] {
        let p = parse_one(src.as_bytes());
        let diags = p.diagnostics();
        assert_eq!(diags.list().len(), 1, "{src}");
        let d = &diags.list()[0];
        assert_eq!(d.message, message, "{src}");
        assert!(!d.unsupported, "{src}");
    }
    for src in ["KEY(1) FREE\n", "TIMER(1, 2) ON\n"] {
        let p = parse_one(src.as_bytes());
        let diags = p.diagnostics();
        assert_eq!(diags.list().len(), 1, "{src}");
        assert!(!diags.list()[0].unsupported, "{src}");
    }
}

/// A word in the way that is a reserved word without its underscore gets a hint (QBJS writes `AndAlso` for
/// `_ANDALSO`). Any other name in the way gets none.
#[test]
fn missing_underscore_hint() {
    for (src, message) in [
        (
            "IF a AndAlso b THEN PRINT 1\n",
            "expected `THEN` or `GOTO`; did you mean `_ANDALSO`?",
        ),
        (
            "IF a OrElse b THEN\nEND IF\n",
            "expected `THEN` or `GOTO`; did you mean `_ORELSE`?",
        ),
        (
            "c = a ANDALSO b\n",
            "expected the end of the statement; did you mean `_ANDALSO`?",
        ),
        ("IF a foo b THEN PRINT 1\n", "expected `THEN` or `GOTO`"),
    ] {
        let p = parse_one(src.as_bytes());
        let diags = p.diagnostics();
        assert_eq!(diags.list().len(), 1, "{src}");
        assert_eq!(diags.list()[0].message, message, "{src}");
    }
}

/// An `IF` without its `THEN` is the program's mistake, never a feature that is missing here.
#[test]
fn missing_then() {
    for (src, word, at) in [
        ("IF x PRINT 3\n", "IF", 5),
        ("IF x = 1 GOSUB 10\n", "IF", 9),
        ("IF x\n", "IF", 4),
        ("IF x THEN\nELSEIF y PRINT 3\nEND IF\n", "ELSEIF", 19),
    ] {
        let p = parse_one(src.as_bytes());
        let diags = p.diagnostics();
        assert_eq!(diags.list().len(), 1, "{src}");
        let d = &diags.list()[0];
        assert_eq!(
            d.message,
            format!("`THEN` is missing after the condition of this `{word}`")
        );
        assert!(!d.unsupported, "{src}");
        assert_eq!(d.span.start as usize, at, "{src}");
    }
    let p = parse_one(b"IF x GOTO 10\n10 PRINT\n");
    assert!(p.diagnostics().list().is_empty());
}

/// The expression depth limit counts tree levels the same way for every kind of node: an expression exactly 1,000
/// levels deep parses, one a level deeper is one "not supported yet" error. Runs on a large stack, as the compiler
/// does (`driver::with_stack`); a test thread's 2 MiB would not hold the parser at this depth in a debug build.
#[test]
fn expression_depth_limit() {
    // (name, statement at 1,000 levels, the same at 1,001 levels).
    let cases = [
        // A left-associative chain: one `BinExpr` per operator over the first literal.
        (
            "chain",
            format!("x = 1{}", " + 1".repeat(999)),
            format!("x = 1{}", " + 1".repeat(1000)),
        ),
        (
            "parens",
            format!("x = {}1{}", "(".repeat(999), ")".repeat(999)),
            format!("x = {}1{}", "(".repeat(1000), ")".repeat(1000)),
        ),
        (
            "negations",
            format!("x = {}1", "NOT ".repeat(999)),
            format!("x = {}1", "NOT ".repeat(1000)),
        ),
        // Each call is two levels (`CallExpr`, `ArgList`); `(1)` adds two more.
        (
            "calls",
            format!("x = {}(1){}", "f(".repeat(499), ")".repeat(499)),
            format!("x = {}((1)){}", "f(".repeat(499), ")".repeat(499)),
        ),
        // `a(1)` is three levels (`CallExpr`, `ArgList`, `Literal`); each member one more.
        (
            "members",
            format!("x = a(1){}", ".b".repeat(997)),
            format!("x = a(1){}", ".b".repeat(998)),
        ),
        (
            "target",
            format!("a(1){} = 1", ".b".repeat(997)),
            format!("a(1){} = 1", ".b".repeat(998)),
        ),
    ];
    let run = move || {
        for (name, fits, too_deep) in cases {
            let p = parse_one(format!("{fits}\n").as_bytes());
            assert!(p.diagnostics().list().is_empty(), "{name}: 1,000 levels must parse");
            let p = parse_one(format!("{too_deep}\n").as_bytes());
            let diags = p.diagnostics();
            assert_eq!(diags.list().len(), 1, "{name}: 1,001 levels");
            let d = &diags.list()[0];
            assert_eq!(d.message, "an expression nested more than 1000 levels deep", "{name}");
            assert!(d.unsupported, "{name}");
        }
    };
    let thread = std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(run)
        .unwrap();
    if let Err(e) = thread.join() {
        std::panic::resume_unwind(e);
    }
}

/// Errors at a BASIC word or operator the parser does not handle there are marked; a genuine syntax error is not.
#[test]
fn marked_parse_errors() {
    insta::assert_snapshot!(tree("x = a MOD b\nREDIM a(5)\nPRINT #1, x\nx = 5 TO 6\nx = 5 6\n"));
}

/// Multi-line `IF` (design D4 of `m2-parser-breadth`): `ELSEIF … THEN` and `ELSE` with a statement on the same
/// line, `ENDIF`, `ELSE IF` as an `ELSE` holding a new block, a `'` comment after `THEN`.
#[test]
fn if_blocks() {
    insta::assert_snapshot!(tree(
        "IF a THEN ' c\n  x = 1\nELSEIF b THEN y = 2\nELSE z = 3: w = 4\nEND IF\nIF a THEN\nELSE IF b THEN\n  x = 1\n  END IF\nENDIF\n"
    ));
}

/// Single-line `IF`: each `ELSE` belongs to the innermost `IF`, `THEN 10 ELSE 20`, `IF c GOTO`, `THEN :`, a whole
/// `FOR` block on the line, `THEN REM` (a single-line `IF`), empty branches, the comma scan stopping at `ELSE`, and
/// statements after a jump and `:` staying in the branch (`THEN 10: PRINT 5`, `GOTO 30: PRINT 6`).
#[test]
fn single_line_if() {
    insta::assert_snapshot!(tree(
        "IF a THEN IF b THEN x ELSE y ELSE z\nIF a THEN 10 ELSE 20\nIF a GOTO 30 ELSE PRINT 1\nIF a THEN 10: PRINT 5\nIF a GOTO 30: PRINT 6\nIF a THEN : FOR i = 1 TO 2: PRINT i: NEXT: PRINT 2\nIF a THEN REM c\nIF a THEN ELSE PRINT 3\nIF a THEN PRINT 4 ELSE\nIF a THEN q(1) = 2 ELSE s 1, 2\n"
    ));
}

/// `FOR`/`NEXT` (`STEP`, `NEXT j, i` closing two blocks), `DO` with a condition at either end, `WHILE`/`WEND`, and
/// the `EXIT` forms inside them.
#[test]
fn loops() {
    insta::assert_snapshot!(tree(
        "FOR i = 1 TO 9 STEP 2\n  FOR j% = i TO 1 STEP -1\n    EXIT FOR\nNEXT j%, i\nDO WHILE a: EXIT DO: LOOP\nDO\nLOOP UNTIL b\nWHILE c\n  IF c THEN EXIT WHILE\nWEND\n"
    ));
}

/// `_CONTINUE` (design D1 of `m4-devices-continue-paths`): in each loop kind, through a single-line `IF` and a
/// `SELECT`, in lower case; an error outside a loop and in a SUB whose only loop is around its call
/// (`verification\v47_x01`, `x02`); with an argument, an error (`v47_x03`).
#[test]
fn continue_forms() {
    insta::assert_snapshot!(tree(
        "FOR i = 1 TO 3: IF i = 2 THEN _CONTINUE\nNEXT\nDO\n  SELECT CASE n\n    CASE 1: _CONTINUE\n  END SELECT\nLOOP UNTIL n\nWHILE c: _continue: WEND\n_CONTINUE\nFOR i = 1 TO 2: _CONTINUE 1: NEXT\nSUB s\n  _CONTINUE\nEND SUB\n"
    ));
}

/// Spec `compiler/pipeline`, "Statement not compiled yet": a `DoBlock` holding a `SwapStmt` (`sema` marks the `SWAP`,
/// `tests\frontend\blocks_not_compiled_yet.bas`).
#[test]
fn swap_in_a_do() {
    insta::assert_snapshot!(tree("DO: SWAP a, b: LOOP UNTIL a > 0\n"));
}

/// `SELECT CASE` and `SELECT EVERYCASE`: `IS`, ranges, lists, `CASE ELSE`, a comment before the first `CASE`,
/// `EXIT SELECT` and `EXIT CASE`.
#[test]
fn select_case() {
    insta::assert_snapshot!(tree(
        "SELECT CASE x\n  ' c\n  CASE IS < 1: PRINT 1\n  CASE 1, 2 TO 3, IS = 6\n    EXIT SELECT\n  CASE ELSE\nEND SELECT\nSELECT EVERYCASE y\n  CASE 1: EXIT CASE\nEND SELECT\n"
    ));
}

/// `TYPE` fields: `name AS type`, `AS type name, ...`, element arrays with bounds, `_DYNAMIC`/`_STATIC` before and
/// after the name, fixed-length strings, `_UNSIGNED`.
#[test]
fn type_block() {
    insta::assert_snapshot!(tree(
        "TYPE t\n  a AS LONG\n  AS INTEGER b, c(1 TO 2)\n  s AS STRING * 8\n  AS STRING * 4 u, v\n  w AS _UNSIGNED _BYTE\n\n  e(-1 TO 1, 3) _DYNAMIC AS t2\n  _STATIC f(9) AS DOUBLE\nEND TYPE\n"
    ));
}

/// `DECLARE LIBRARY` blocks: the header forms, `ALIAS` as a string or a name, `BYVAL` parameters, a FUNCTION
/// without parentheses, and a comment.
#[test]
fn declare_library() {
    insta::assert_snapshot!(tree(
        "DECLARE DYNAMIC LIBRARY \"a\", \"b\"\n  FUNCTION f& ALIAS \"g\" (BYVAL x AS LONG, y AS _OFFSET)\n  ' c\n  SUB s ALIAS t\n  FUNCTION h~&\nEND DECLARE\n"
    ));
}

/// `DEF FN` in both forms (the old compiler rejects them; `sema` says so); `DEF SEG` is another statement.
#[test]
fn def_fn() {
    insta::assert_snapshot!(tree(
        "DEF FNa (x) = x * 2\nDEF FNb\n  EXIT DEF\n  FNb = 1\nEND DEF\nDEF SEG = 0\n"
    ));
}

/// Block recovery (design D4): a closer of an outer block ends the inner ones with one error; stray closers;
/// missing closers at the end of the file and at a SUB header; a closer in a single-line `IF`; a block left open
/// in one; a statement before the first `CASE`; a statement inside `TYPE`; `NEXT` naming too many variables;
/// `EXIT` outside its block; a second `ELSE`.
#[test]
fn block_recovery() {
    insta::assert_snapshot!(tree(
        "FOR i = 1 TO 2\n  IF a THEN\nNEXT\nEND IF\nWEND\nFOR k = 1 TO 2: IF a THEN NEXT\nNEXT k\nIF a THEN DO\nSELECT CASE x\n  PRINT 1\nEND SELECT\nTYPE t\n  PRINT 2\nEND TYPE\nFOR j = 1 TO 2: NEXT j, i\nEXIT DO\nIF a THEN\nELSE\nELSE\nEND IF\nIF a THEN x ELSE y ELSE z\nWHILE b\nSUB s\nEND SUB\nDO\n"
    ));
}

/// Spec `compiler/pipeline`, "Missing END IF": one error at the header's line; the statements after it are parsed.
#[test]
fn spec_missing_end_if() {
    let p = parse_one(b"x = 1\nIF a THEN\nPRINT 2\ny = 3\n");
    let diags = p.diagnostics();
    assert_eq!(diags.list().len(), 1);
    assert_eq!(diags.list()[0].span.start, 6);
    let dump = dump_tree(p.main().root(), b"x = 1\nIF a THEN\nPRINT 2\ny = 3\n");
    assert!(
        dump.contains("PrintStmt 16..23") && dump.contains("AssignStmt 24..29"),
        "{dump}"
    );
}

/// Spec `compiler/pipeline`, "One NEXT closes two loops".
#[test]
fn spec_one_next_closes_two_loops() {
    let p = parse_one(b"FOR i = 1 TO 2\nFOR j = 1 TO 2\nNEXT j, i\nPRINT 1\n");
    assert!(p.diagnostics().list().is_empty());
}

/// Labels stand only at the start of a line, after an optional line number (measured, group 6 review).
#[test]
fn labels_only_at_line_start() {
    insta::assert_snapshot!(tree("10 lab: PRINT 1\nWHILE a: s: WEND\n"));
}

#[test]
fn error_cap() {
    let src = "FOR\n".repeat(150);
    let p = parse_one(src.as_bytes());
    assert_eq!(p.diagnostics().error_count(), 100);
    assert!(p.diagnostics().is_capped());
}

/// The one diagnostic of a program, which must be an error not marked "not supported yet": `(line, column,
/// message)`.
fn one_error(src: &str) -> (u32, u32, String) {
    let mut map = SourceMap::new();
    let file = map.add("t.bas", src.as_bytes().to_vec());
    let program = parse_settled(&mut map, file, &mut NoLoader);
    let list = program.diagnostics();
    let [d] = list.list() else {
        panic!("one diagnostic expected: {:?}", list.list());
    };
    assert!(!d.unsupported, "marked: {}", d.message);
    let (line, col) = map.file(file).line_col(d.span.start);
    (line, col, d.message.clone())
}

/// The forms the parser marked and the old compiler rejects are errors where they stand (design D2 of
/// `m4-statements-metacommands`; measured, `verification\v51_x50`, `v24_x238`, `v22_x57`, `x58`, `v47_x08`, `v24_x11`,
/// `x19`, `v57_e01`–`e08`, `e10`, `e11`).
#[test]
fn recorded_rejections_are_errors() {
    let at = |src: &str| {
        let (line, col, _) = one_error(src);
        (line, col)
    };
    assert_eq!(at("x = OR\n"), (1, 5));
    assert_eq!(at("x = AND 1\n"), (1, 5));
    assert_eq!(at("PRINT 2 ^ _NEGATE x + 3\n"), (1, 11));
    assert_eq!(at("IF THEN PRINT\n"), (1, 4));
    assert_eq!(at("IF THEN\nPRINT 1\nEND IF\n"), (1, 4));
    assert_eq!(at("IF x THEN\nELSEIF THEN\nEND IF\n"), (2, 8));
    assert_eq!(at("WRITE #1, \"w\"; \"s\"\n"), (1, 14));
    assert_eq!(at("WRITE 1; 2\n"), (1, 8));
    assert_eq!(at("WRITE 1;\n"), (1, 8));
    assert_eq!(at("WRITE #1; \"a\"\n"), (1, 9));
    assert_eq!(at("ON STRIG(1 GOSUB h\nh: RETURN\n"), (1, 12));
    assert_eq!(at("ON KEY(1 GOSUB h\nh: RETURN\n"), (1, 10));
    assert_eq!(at("ON TIMER(1 GOSUB h\nh: RETURN\n"), (1, 12));
    assert_eq!(at("_DEFINE AS LONG\n"), (1, 9));
    assert_eq!(at("_DEFINE AS\n"), (1, 9));
    assert_eq!(at("DEFINT a AS LONG\n"), (1, 10));
    assert_eq!(at("DEFLNG a-c AS LONG\n"), (1, 12));
}

/// BASIC PDS 7.1's `ON LOCAL ERROR GOTO` is a plain error at `ON` that tells what to use instead, in a SUB and in
/// the main module. QB64pe rejects it too, as "Name already in use (ERROR)" (measured,
/// `verification\v17_d_err_on_local_error_sub`, `_main`). `ON local GOTO` with a variable `local` stays `ON n GOTO`.
#[test]
fn on_local_error_is_a_plain_error() {
    let (line, col, message) = one_error("ON LOCAL ERROR GOTO h\nh: RESUME NEXT\n");
    assert_eq!((line, col), (1, 1));
    assert!(
        message.contains("BASIC PDS 7.1")
            && message.contains("`ON ERROR GOTO`")
            && message.contains("`ON ERROR GOTO 0` before the SUB ends"),
        "{message}"
    );
    let (line, col, _) = one_error("SUB s\n    on local error goto h\n    h: RESUME NEXT\nEND SUB\n");
    assert_eq!((line, col), (2, 5));
    assert!(
        parse_one(b"ON local GOTO 10, 20\n10 PRINT 1\n20 PRINT 2\n")
            .diagnostics()
            .list()
            .is_empty()
    );
}

/// `SUB` and `FUNCTION` are no names to assign to where they cannot start a procedure, in a single-line `IF`, as
/// `grammar.md` says.
#[test]
fn a_procedure_word_is_not_assigned_to() {
    for (text, col, word) in [
        ("IF 1 THEN SUB = 1\n", 11, "SUB"),
        ("IF 1 THEN x = 1 ELSE FUNCTION = 1\n", 22, "FUNCTION"),
        ("IF 1 THEN FUNCTION(1) = 1\n", 11, "FUNCTION"),
    ] {
        let (line, at, message) = one_error(text);
        assert_eq!((line, at, message), (1, col, format!("name already in use: `{word}`")));
    }
    assert!(parse_one(b"IF 1 THEN sub& = 1\n").diagnostics().list().is_empty());
}

/// `SHARED` is no name of a declaration's first item, as `grammar.md` says.
#[test]
fn shared_is_not_declared() {
    for (text, col) in [
        ("DIM SHARED SHARED\n", 12),
        ("COMMON SHARED SHARED\n", 15),
        ("STATIC shared\n", 8),
    ] {
        let (line, at, message) = one_error(text);
        assert_eq!((line, at), (1, col));
        assert!(message.starts_with("name already in use: `"), "{message}");
    }
    let (_, _, message) = one_error("DIM _RETAIN AS LONG\n");
    assert_eq!(message, "names starting with `_` are reserved: `_RETAIN`");
    assert!(parse_one(b"DIM SHARED shared&\n").diagnostics().list().is_empty());
}

/// The neighbours no recording covers stay marked: another operator word where a value is expected, `NOT` after
/// `^` is a value.
#[test]
fn unrecorded_neighbours_stay_marked() {
    let p = parse_one(b"x = XOR\n");
    assert!(p.diagnostics().list().iter().all(|d| d.unsupported));
    assert!(parse_one(b"x = 1\nPRINT 2 ^ NOT x\n").diagnostics().list().is_empty());
}

/// A loader over files held in memory, by the name the include statement writes.
struct MemLoader(&'static [(&'static str, &'static str)]);

impl qb64rust_syntax::Loader for MemLoader {
    fn load(
        &mut self,
        map: &mut SourceMap,
        _from: qb64rust_base::FileId,
        path: &[u8],
    ) -> Result<qb64rust_base::FileId, qb64rust_syntax::LoadError> {
        let (name, text) = self
            .0
            .iter()
            .find(|(name, _)| name.as_bytes() == path)
            .ok_or(qb64rust_syntax::LoadError::NotFound)?;
        Ok(map.add(*name, text.as_bytes().to_vec()))
    }
}

/// Every tree of a program whose main file includes `files`, with its diagnostics, and the blocks whose closer
/// stands in another tree (design D8 of `m4-statements-metacommands`).
fn trees(main: &str, files: &'static [(&'static str, &'static str)]) -> String {
    let mut map = SourceMap::new();
    let file = map.add("t.bas", main.as_bytes().to_vec());
    let program = parse_settled(&mut map, file, &mut MemLoader(files));
    let mut out = String::new();
    for t in &program.trees {
        let bytes = &map.file(t.file).bytes;
        out.push_str(&format!("== {}\n", map.file(t.file).name));
        out.push_str(&dump_tree(t.root(), bytes));
        for d in t.diagnostics.list() {
            out.push_str(&d.render(&map));
            out.push('\n');
        }
    }
    let mut across: Vec<_> = program.cross_open.iter().collect();
    across.sort();
    for (block, closer) in across {
        out.push_str(&format!("closed elsewhere: {block:?} by {closer:?}\n"));
    }
    out
}

/// Spec `compiler/pipeline`, "Block closed in an included file": the `NEXT` stands in the included tree as a
/// `CrossCloser`, and the `FOR` node of the main tree ends after the include.
#[test]
fn for_closed_in_an_included_file() {
    insta::assert_snapshot!(trees(
        "FOR i = 1 TO 2\n'$INCLUDE:'next.bi'\nPRINT \"after\"\n",
        &[("next.bi", "PRINT i\nNEXT\nPRINT \"in next.bi\"\n")],
    ));
}

/// A block opened in an included file and closed in the main one: the main file's `NEXT` is a `CrossCloser`.
#[test]
fn block_opened_in_an_included_file() {
    insta::assert_snapshot!(trees(
        "'$INCLUDE:'for.bi'\nPRINT k\nNEXT k\nPRINT \"after\"\n",
        &[("for.bi", "FOR k = 1 TO 2\n")],
    ));
}

/// Spec `compiler/pipeline`, "SUB closed in an included file", and a FUNCTION opened in an included file.
#[test]
fn sub_across_files() {
    insta::assert_snapshot!(trees(
        "s\nSYSTEM\nSUB s\n'$INCLUDE:'endsub.bi'\n'$INCLUDE:'fn.bi'\n    f = x\nEND FUNCTION\n",
        &[
            ("endsub.bi", "    PRINT \"in s\"\nEND SUB\nPRINT \"module level\"\n"),
            ("fn.bi", "FUNCTION f (x)\n"),
        ],
    ));
}

/// A block an included file leaves open and nothing closes: the old compiler's error at its header, in that file.
#[test]
fn block_left_open_by_an_included_file() {
    insta::assert_snapshot!(trees(
        "'$INCLUDE:'for.bi'\nPRINT 1\n",
        &[("for.bi", "FOR k = 1 TO 2\n")]
    ));
}

/// The list and map types after `AS` (design D2 of `lists-and-maps`; spec `language/collections`, "The LIST and
/// MAP types"): a list and a map, nested types, an unsigned item type, and a `TYPE` member.
#[test]
fn collection_types() {
    insta::assert_snapshot!(tree(
        "$EXTENSIONS:COLLECTIONS\nDIM names AS LIST OF STRING, ages AS MAP OF STRING TO LONG\n\
         DIM grid AS LIST OF LIST OF LONG\nDIM index AS MAP OF STRING TO LIST OF STRING\n\
         DIM sizes AS LIST OF _UNSIGNED LONG\nTYPE t\n    tags AS LIST OF STRING\nEND TYPE\n\
         DIM k AS MAP OF LIST OF LONG TO STRING\n"
    ));
}

/// The accessors of a list or map type: a map's key and item, and an item that is itself a list.
#[test]
fn collection_type_accessors() {
    use qb64rust_syntax::ast::{DimStmt, SourceFile};
    let src = "$EXTENSIONS:COLLECTIONS\nDIM a AS MAP OF STRING TO LIST OF LONG, b AS LIST OF STRING * 4\n";
    let program = parse_one(src.as_bytes());
    let root = SourceFile::cast(program.main().root()).unwrap();
    let dim = root.statements().find_map(DimStmt::cast).unwrap();
    let text = |t: qb64rust_syntax::tree::Tok| &src[t.span.start as usize..t.span.end as usize];
    let mut items = dim.items();
    let map = items.next().unwrap().as_clause().unwrap().coll_type().unwrap();
    assert!(map.is_map());
    let key: Vec<_> = map.key().unwrap().type_words().map(text).collect();
    assert_eq!(key, ["STRING"]);
    let inner = map.item().unwrap().coll_type().unwrap();
    assert!(!inner.is_map() && inner.key().is_none());
    let long: Vec<_> = inner.item().unwrap().type_words().map(text).collect();
    assert_eq!(long, ["LONG"]);
    let list = items.next().unwrap().as_clause().unwrap().coll_type().unwrap();
    assert!(!list.is_map());
    let part = list.item().unwrap();
    assert!(part.coll_type().is_none());
    assert_eq!(part.size().map(text), Some("4"));
}

/// The type clause's errors: a map with no `TO`, a type missing after `OF`, and the leading form, refused with
/// the form to write. `AS LIST STRING` parses as plain words; `sema` gives its error.
#[test]
fn collection_type_errors() {
    insta::assert_snapshot!(tree(
        "$EXTENSIONS:COLLECTIONS\nDIM ages AS MAP OF STRING\nDIM a AS LIST OF\nDIM AS LIST OF STRING b\n\
         DIM names AS LIST STRING\n"
    ));
}

/// `MAP` and `OF` are ordinary names with the feature on, and with it off `AS LIST OF STRING` is a run of plain
/// words as before (spec `language/collections`, "LIST, MAP and OF are not reserved"). `LIST` as a name is
/// tested in `tests\frontend\coll_list_*`.
#[test]
fn collection_words_are_names() {
    insta::assert_snapshot!(tree(
        "$EXTENSIONS:COLLECTIONS\nDIM map(40, 40) AS INTEGER\nof = 1\nTYPE Map\n    x AS LONG\nEND TYPE\n\
         DIM a AS Map\n"
    ));
    insta::assert_snapshot!(tree("DIM names AS LIST OF STRING\n"));
}

/// Items in square brackets after any operand, mixed with members, and an item as an assignment's target
/// (design D5 of `lists-and-maps`; spec `language/collections`, "A list's items by index").
#[test]
fn collection_items() {
    insta::assert_snapshot!(tree(
        "$EXTENSIONS:COLLECTIONS\nPRINT names[0]\nPRINT grid[0][1]\nPRINT rows(1)[0]\nPRINT people[2].name\n\
         names[0] = x\npeople[i + 1].age = 3\n"
    ));
}

/// A statement that starts with an item or an element and ends in an operation, an `OpStmt` (design D6 of
/// `lists-and-maps`): the parentheses or a literal right after the operation's name are its first argument, and an
/// assignment through the same path stays an `AssignStmt`.
#[test]
fn op_statements() {
    insta::assert_snapshot!(tree(
        "$EXTENSIONS:COLLECTIONS\ngrid[0].Add 5\nrows(1).Add 5\ngrid[1].Insert (0), 5\ngrid.Add [1, 2]\n\
         grid[0].Clear\nt(1).m[0].Add 5\na(1).b(2) = 3\n"
    ));
}

/// The accessors of an `OpStmt`: its target and its arguments.
#[test]
fn op_statement_accessors() {
    use qb64rust_syntax::ast::{OpStmt, SourceFile};
    let src = "$EXTENSIONS:COLLECTIONS\nrows(1).Insert (0), x + 1\n";
    let program = parse_one(src.as_bytes());
    assert!(program.main().diagnostics.list().is_empty());
    let root = SourceFile::cast(program.main().root()).unwrap();
    let op = root.statements().find_map(OpStmt::cast).unwrap();
    let text = |n: qb64rust_syntax::tree::Node| &src[n.span().start as usize..n.span().end as usize];
    let target = op.target().unwrap();
    assert_eq!(text(target.node()), "rows(1).Insert");
    assert!(target.arg_list().is_none());
    let args: Vec<&str> = op
        .arg_list()
        .unwrap()
        .args()
        .iter()
        .map(|a| text(a.unwrap().node()))
        .collect();
    assert_eq!(args, ["(0)", "x + 1"]);
}

/// `rows(1).Add 5` with the feature off stays what it was: a call statement, which `sema` reports.
#[test]
fn op_statement_off() {
    let program = parse_one(b"rows(1).Add 5\n");
    assert!(program.main().diagnostics.list().is_empty());
    let root = qb64rust_syntax::ast::SourceFile::cast(program.main().root()).unwrap();
    assert!(
        root.statements()
            .any(|s| qb64rust_syntax::ast::CallStmt::cast(s).is_some())
    );
}

/// The accessors of an item: its base and its key.
#[test]
fn collection_item_accessors() {
    use qb64rust_syntax::ast::{AssignStmt, Expr, SourceFile};
    let src = "$EXTENSIONS:COLLECTIONS\ngrid[0][i + 1] = 2\n";
    let program = parse_one(src.as_bytes());
    let root = SourceFile::cast(program.main().root()).unwrap();
    let assign = root.statements().find_map(AssignStmt::cast).unwrap();
    let text = |n: qb64rust_syntax::tree::Node| &src[n.span().start as usize..n.span().end as usize];
    let Some(Expr::Item(outer)) = assign.target() else {
        panic!("not an item");
    };
    assert_eq!(text(outer.key().unwrap().node()), "i + 1");
    let Some(Expr::Item(inner)) = outer.base() else {
        panic!("not an item");
    };
    assert_eq!(text(inner.base().unwrap().node()), "grid");
    assert_eq!(text(inner.key().unwrap().node()), "0");
    assert!(inner.open().is_some());
}

/// List literals (design D16 of `lists-and-maps`): empty, one value, nested, and as a SUB's argument.
#[test]
fn list_literals() {
    insta::assert_snapshot!(tree(
        "$EXTENSIONS:COLLECTIONS\nx = []\nx = [1]\nx = [[1], [2, 3]]\nShow [4, 5]\n"
    ));
}

/// A list literal's values, by its accessor; a map literal is an error at its `:` (design D16).
#[test]
fn list_literal_items_and_map_literal() {
    use qb64rust_syntax::ast::{AssignStmt, Expr, SourceFile};
    let src = "$EXTENSIONS:COLLECTIONS\nx = [a, b + 1]\n";
    let program = parse_one(src.as_bytes());
    let root = SourceFile::cast(program.main().root()).unwrap();
    let assign = root.statements().find_map(AssignStmt::cast).unwrap();
    let text = |n: qb64rust_syntax::tree::Node| &src[n.span().start as usize..n.span().end as usize];
    let Some(Expr::List(l)) = assign.value() else {
        panic!("not a list literal");
    };
    let items: Vec<&str> = l.items().map(|e| text(e.node())).collect();
    assert_eq!(items, ["a", "b + 1"]);
    assert!(l.open().is_some());

    let src = "$EXTENSIONS:COLLECTIONS\nx = [\"a\": 1]\n";
    let program = parse_one(src.as_bytes());
    let errors = program.main().diagnostics.list();
    let at = u32::try_from(src.find(':').unwrap()).unwrap();
    let at = u32::try_from(src[at as usize + 1..].find(':').unwrap()).unwrap() + at + 1;
    assert!(
        errors
            .iter()
            .any(|e| e.span.start == at && e.message.contains("map literal")),
        "{errors:?}"
    );
}

/// With `DIMINIT` on, a `FOR EACH` line may give its variable a type (design D3 of `next-declarations`), which does not
/// hide what stands after `IN`; with it off, that is one error.
#[test]
fn for_each_with_a_type() {
    use qb64rust_syntax::ast::{ForBlock, SourceFile};
    for (on, clause) in [("COLLECTIONS,DIMINIT", "AS LIST OF LONG"), ("ENUM,DIMINIT", "AS Hue")] {
        let src = format!("$EXTENSIONS:{on}\nFOR EACH n {clause} IN names: NEXT n\n");
        let program = parse_one(src.as_bytes());
        assert!(program.main().diagnostics.list().is_empty(), "{src}");
        let root = SourceFile::cast(program.main().root()).unwrap();
        let block = root.statements().find_map(ForBlock::cast).unwrap();
        let h = block.each_header().unwrap();
        let text = |s: qb64rust_base::Span| &src[s.start as usize..s.end as usize];
        assert_eq!(text(h.var().unwrap().node().span()), "n");
        assert_eq!(text(h.as_clause().unwrap().node().span()), clause);
        assert_eq!(text(h.source().unwrap().node().span()), "names");
    }
    let program = parse_one(b"$EXTENSIONS:COLLECTIONS\nFOR EACH n AS LONG IN names: NEXT\n");
    let errors = program.main().diagnostics.list();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].message.contains("DIMINIT"), "{errors:?}");
}

/// With `COLLECTIONS` on, `FOR EACH` takes an expression after `IN`, by its accessor `source` (design D9); with only
/// `ENUM` on, a name, and a name is still the enum's name.
#[test]
fn for_each_sources() {
    use qb64rust_syntax::ast::{ForBlock, SourceFile};
    for (src, want) in [
        ("$EXTENSIONS:COLLECTIONS\nFOR EACH n IN names: NEXT\n", "names"),
        ("$EXTENSIONS:COLLECTIONS\nFOR EACH n IN grid[0]: NEXT\n", "grid[0]"),
        ("$EXTENSIONS:COLLECTIONS\nFOR EACH n IN ages.Keys: NEXT\n", "ages.Keys"),
        (
            "$EXTENSIONS:COLLECTIONS\nFOR EACH n IN Pair(\"x\", \"y\"): NEXT\n",
            "Pair(\"x\", \"y\")",
        ),
        ("$EXTENSIONS:COLLECTIONS\nFOR EACH n IN [3, 1, 2]: NEXT\n", "[3, 1, 2]"),
        ("$EXTENSIONS:ENUM\nFOR EACH c IN Hue: NEXT\n", "Hue"),
    ] {
        let program = parse_one(src.as_bytes());
        assert!(program.main().diagnostics.list().is_empty(), "{src}");
        let root = SourceFile::cast(program.main().root()).unwrap();
        let block = root.statements().find_map(ForBlock::cast).unwrap();
        let h = block.each_header().unwrap();
        let s = h.source().unwrap().node().span();
        assert_eq!(&src[s.start as usize..s.end as usize], want);
        let var = h.var().unwrap().node().span();
        assert_eq!(
            &src[var.start as usize..var.end as usize],
            if want == "Hue" { "c" } else { "n" }
        );
    }
}

/// Each form of `collection_items` with the feature off is an error at its `[` that names the switch (spec
/// `language/collections`, "Brackets with the feature off").
#[test]
fn collection_items_off() {
    for line in [
        "PRINT names[0]",
        "PRINT grid[0][1]",
        "PRINT rows(1)[0]",
        "PRINT people[2].name",
        "names[0] = x",
        "x = [1, 2]",
        "grid[0].Add 5",
    ] {
        let src = format!("{line}\n");
        let program = parse_one(src.as_bytes());
        let errors = program.main().diagnostics.list();
        let at = u32::try_from(src.find('[').unwrap()).unwrap();
        assert!(
            errors
                .iter()
                .any(|e| e.span.start == at && e.message.contains("$EXTENSIONS:COLLECTIONS")),
            "{line}: {errors:?}"
        );
    }
}

/// In a single-line `IF`, the type words of an `AS` clause stop at `ELSE`: QB64pe compiles `IF x THEN REDIM a(0) AS
/// LONG ELSE y = 2` (`verification\v85_d6` in its first form, 2026-12-07). Also with a size, and in a list's type.
#[test]
fn an_as_clause_stops_at_the_else_of_a_single_line_if() {
    for line in [
        "IF x THEN REDIM a(0) AS LONG ELSE y = 2",
        "IF x THEN DIM b AS _UNSIGNED LONG ELSE y = 2",
        "IF x THEN DIM s AS STRING * 4 ELSE y = 2",
        "IF x THEN DIM AS LONG c ELSE y = 2",
        "$EXTENSIONS:COLLECTIONS\nIF x THEN DIM l AS LIST OF LONG ELSE y = 2",
    ] {
        let out = tree(&format!("{line}\n"));
        assert!(!out.contains("error"), "{line}:\n{out}");
        assert_eq!(out.matches("LineBranch").count(), 2, "{line}:\n{out}");
        assert_eq!(out.matches("AssignStmt").count(), 1, "{line}:\n{out}");
    }
}

/// Which call statements of `src` have an argument list with parentheses of its own, one entry per `CallStmt`
/// at the top level, and whether the file parsed without an error.
fn paren_calls(src: &str) -> (Vec<bool>, bool) {
    use qb64rust_syntax::ast::{CallStmt, SourceFile};
    let program = parse_one(src.as_bytes());
    let p = program.main();
    let root = SourceFile::cast(p.root()).unwrap();
    let calls = root
        .statements()
        .filter_map(CallStmt::cast)
        .map(CallStmt::paren_args)
        .collect();
    (calls, !p.diagnostics.has_errors())
}

/// A SUB call with parentheses where the extension `CALLPARENS` is on (design 5 of `call-parens`; spec
/// `language/procedures`, "A SUB call with parentheses"): the parentheses are the call's when they close at the
/// end of the statement. `Show (3), 4` and `Bump (n) + 1` stay calls of the old form, for `sema` to refuse, and a
/// name of the built-in table keeps its forms. With the feature off nothing is read the new way.
#[test]
fn calls_with_parentheses() {
    let body = "Show(3, 4)\nShow (3, 4)\nRefresh()\nShow (3), 4\nBump (n) + 1\nBump(n): x = 1\nBump (n)\n\
                Refresh\nKILL (f$)\n_DELAY (1)\nCALL Show(3, 4)\n";
    let on = format!("$EXTENSIONS:CALLPARENS\n{body}");
    assert_eq!(
        paren_calls(&on),
        (
            vec![true, true, true, false, false, true, true, false, false, false, true],
            true
        )
    );
    // Off: only `CALL` has the list in parentheses, and `Show(3, 4)` is kept in an `Error` node for `sema`.
    let (off, _) = paren_calls(body);
    assert_eq!(
        off,
        [
            false, false, false, false, false, false, false, false, false, false, true
        ]
    );
    // An operation through an item (`OpStmt`).
    let op = |src: &str| {
        use qb64rust_syntax::ast::{OpStmt, SourceFile};
        let program = parse_one(src.as_bytes());
        let root = SourceFile::cast(program.main().root()).unwrap();
        let lists: Vec<bool> = root
            .statements()
            .filter_map(OpStmt::cast)
            .map(|s| s.arg_list().is_some_and(|l| l.has_parens()))
            .collect();
        lists
    };
    let ops = "grid[0].Add(5)\ngrid[0].Add 5\ngrid[1].Insert (0), 5\ngrid[0].Clear()\n";
    assert_eq!(
        op(&format!("$EXTENSIONS:COLLECTIONS, CALLPARENS\n{ops}")),
        [true, false, false, true]
    );
    assert_eq!(
        op(&format!("$EXTENSIONS:COLLECTIONS\n{ops}"))[..3],
        [false, false, false]
    );
}

/// The values of the items of each `DIM`, `STATIC` and `SHARED` statement, one entry per item: whether it has a
/// `DimValue` with an expression; and whether the file parsed with no error.
fn dim_values(src: &str) -> (Vec<bool>, bool) {
    use qb64rust_syntax::ast::{DimStmt, SharedStmt, SourceFile, StaticStmt};
    let program = parse_one(src.as_bytes());
    let p = program.main();
    let root = SourceFile::cast(p.root()).unwrap();
    let mut values = Vec::new();
    for s in root.statements() {
        let items: Vec<_> = if let Some(d) = DimStmt::cast(s) {
            d.items().collect()
        } else if let Some(d) = StaticStmt::cast(s) {
            d.items().collect()
        } else if let Some(d) = SharedStmt::cast(s) {
            d.items().collect()
        } else {
            continue;
        };
        values.extend(items.iter().map(|i| i.value().is_some_and(|v| v.expr().is_some())));
    }
    (values, !p.diagnostics.has_errors())
}

/// A `DIM` item with a value where the extension `DIMINIT` is on (design 6 of `declare-with-value`; spec
/// `language/arrays-and-types`, "A DIM item with a value"). The value is read after every item, `STATIC` too, for
/// `sema` to refuse there. With the feature off nothing is read the new way, and the line is the old error.
#[test]
fn dim_with_value() {
    let body = "DIM n AS LONG = 5\nDIM m% = 5\nDIM AS LONG a = 1, b = a + 1\nDIM s AS STRING * 4 = \"ab\"\n\
                DIM SHARED t AS LONG = 1\nDIM u AS LONG\nSTATIC c AS LONG = 0\n";
    let on = format!("$EXTENSIONS:DIMINIT\n{body}");
    assert_eq!(
        dim_values(&on),
        (vec![true, true, true, true, true, true, false, true], true)
    );
    assert!(tree(&on).contains("DimValue"));
    let (off, ok) = dim_values(body);
    assert!(off.iter().all(|v| !v), "{off:?}");
    assert!(!ok);
    assert!(!tree(body).contains("DimValue"));
    // A value that does not parse is an error.
    assert!(!dim_values("$EXTENSIONS:DIMINIT\nDIM n AS LONG = \n").1);
    // `_ARRAYCOPY` reads its sides as items, but takes no value: `=` stays a syntax error there.
    let copy = "$EXTENSIONS:DIMINIT\n_ARRAYCOPY a() = 5 TO b()\n";
    assert!(!dim_values(copy).1);
    assert!(!tree(copy).contains("DimValue"));
}

/// Compound assignment where the extension `OPASSIGN` is on (design 3 of `compound-assign`; spec
/// `language/compound-assignment`): `+=`, `-=` and `*=` after each kind of target, with or without `LET`, keep
/// both tokens in the `AssignStmt`. The two characters apart, and every form with the feature off, are not
/// read the new way: with it off the parser asks only for `=`, as before the change. Such a line is then read
/// as before (a SUB call, for most), and `sema` refuses it (`tests\frontend\opassign_off_errors.bas`).
#[test]
fn compound_assignment() {
    use qb64rust_syntax::ast::{AssignStmt, SourceFile};
    // Each line alone: the operator of its `AssignStmt` (if it is one), whether it has a target and a value,
    // and whether the file parses without errors.
    let parsed = |src: &str| -> (Option<Option<String>>, bool, bool) {
        let program = parse_one(src.as_bytes());
        let p = program.main();
        let root = SourceFile::cast(p.root()).unwrap();
        let assign = root.statements().filter_map(AssignStmt::cast).last();
        let op = assign.map(|a| {
            a.op()
                .map(|t| src[t.span.start as usize..t.span.end as usize].to_string())
        });
        let whole = assign.is_some_and(|a| a.target().is_some() && a.value().is_some());
        (op, whole, !p.diagnostics.has_errors())
    };
    let lines = [
        ("n += 1", "+"),
        ("a(i) -= 2", "-"),
        ("r.count *= 3", "*"),
        ("names[0] += 1", "+"),
        ("LET n += 1", "+"),
        ("a(1).b(2) -= x * 2", "-"),
        ("t(1).m[0] *= 2", "*"),
        ("s$ += \"cd\"", "+"),
    ];
    for (line, op) in lines {
        let on = format!("$EXTENSIONS:OPASSIGN, COLLECTIONS\n{line}\n");
        assert_eq!(parsed(&on), (Some(Some(op.to_string())), true, true), "{line}");
        tree(&on); // the tree keeps every byte
        let off = format!("$EXTENSIONS:COLLECTIONS\n{line}\n");
        assert!(parsed(&off).0.flatten().is_none(), "{line}");
    }
    // A plain assignment has no operator, with the feature on too.
    assert_eq!(parsed("$EXTENSIONS:OPASSIGN\nn = 1\n"), (Some(None), true, true));
    // The two characters apart are no operator.
    assert!(parsed("$EXTENSIONS:OPASSIGN\nn + = 1\n").0.flatten().is_none());
    // In a single-line IF, and after a colon.
    let src = "$EXTENSIONS:OPASSIGN\nIF x THEN n += 1 ELSE n -= 1\nn = 0: n *= 2\n";
    assert!(
        !parse_one(src.as_bytes()).main().diagnostics.has_errors(),
        "{}",
        tree(src)
    );
}

/// A `FOR` line that declares its counter where `DIMINIT` is on (design 6 of `declare-with-value`; spec
/// `language/control-flow`, "A FOR line that declares its counter"). The header keeps its start, end and step.
#[test]
fn for_with_declared_counter() {
    use qb64rust_syntax::ast::{ForBlock, SourceFile};
    type Header = (Option<String>, bool, bool, bool);
    let headers = |src: &str| -> (Vec<Header>, bool) {
        let program = parse_one(src.as_bytes());
        let p = program.main();
        let root = SourceFile::cast(p.root()).unwrap();
        let text = |t: qb64rust_syntax::tree::Tok| src[t.span.start as usize..t.span.end as usize].to_string();
        let found = root
            .statements()
            .filter_map(ForBlock::cast)
            .filter_map(|b| b.header())
            .map(|h| {
                let ty = h
                    .as_clause()
                    .map(|a| a.type_words().map(text).collect::<Vec<_>>().join(" "));
                (ty, h.start().is_some(), h.end().is_some(), h.step().is_some())
            })
            .collect();
        (found, !p.diagnostics.has_errors())
    };
    let body =
        "FOR i AS INTEGER = 1 TO 3\nNEXT\nFOR j AS _UNSIGNED LONG = 1 TO 9 STEP 2\nNEXT j\nFOR k = 1 TO 2\nNEXT\n";
    let on = format!("$EXTENSIONS:DIMINIT\n{body}");
    assert_eq!(
        headers(&on),
        (
            vec![
                (Some("INTEGER".to_string()), true, true, false),
                (Some("_UNSIGNED LONG".to_string()), true, true, true),
                (None, true, true, false),
            ],
            true
        )
    );
    let (off, ok) = headers(body);
    assert!(off.iter().all(|h| h.0.is_none()), "{off:?}");
    assert!(!ok);
}

/// Interpolated strings where `INTERPOLATION` is on (design 7 of `string-interpolation`; spec
/// `language/string-interpolation`): an `InterpString` with its text tokens and an `InterpHole` per pair of
/// braces, as an argument, beside `+` and nested in braces.
#[test]
fn interpolated_string_tree() {
    insta::assert_snapshot!(tree(
        "$EXTENSIONS:INTERPOLATION\nPRINT $\"a{ n }b{{c}}\"; LEN($\"{f$(1)}\") + $\"\"\nx$ = $\"{$\"{y}\"}\" + \"z\"\n"
    ));
}

/// The parts of an interpolated string in order, and the text a run stands for.
#[test]
fn interpolated_string_parts() {
    use qb64rust_syntax::ast::{Expr, InterpPart, PrintStmt, SourceFile, interp_text_value};
    let src = "$EXTENSIONS:INTERPOLATION\nPRINT $\"a{n}\"\"b{{{m}}}\"\n";
    let program = parse_one(src.as_bytes());
    let p = program.main();
    assert!(!p.diagnostics.has_errors());
    let root = SourceFile::cast(p.root()).unwrap();
    let print = root.statements().find_map(PrintStmt::cast).unwrap();
    let interp = print
        .node()
        .child_nodes()
        .find_map(|n| match Expr::cast(n) {
            Some(Expr::Interp(s)) => Some(s),
            _ => None,
        })
        .unwrap();
    let text = |s: qb64rust_base::Span| &src[s.start as usize..s.end as usize];
    // The source is ASCII, so each byte of a text piece's value is one character.
    let ascii = |v: Vec<u8>| v.into_iter().map(char::from).collect::<String>();
    let parts: Vec<String> = interp
        .parts()
        .map(|part| match part {
            InterpPart::Text(t) => format!("text {}", ascii(interp_text_value(text(t.span).as_bytes()))),
            InterpPart::Hole(h) => format!("hole {}", text(h.expr().unwrap().node().span())),
        })
        .collect();
    assert_eq!(parts, ["text a", "hole n", "text \"b{", "hole m", "text }"]);
}

/// The errors of an interpolated string: each message, and where it points (line 2, at the column given).
#[test]
fn interpolated_string_errors() {
    let errors = |line: &str| -> Vec<String> {
        let src = format!("$EXTENSIONS:INTERPOLATION\n{line}\n");
        let mut map = SourceMap::new();
        let file = map.add("t.bas", src.clone().into_bytes());
        let program = parse_settled(&mut map, file, &mut NoLoader);
        program
            .main()
            .diagnostics
            .list()
            .iter()
            .map(|d| d.render(&map))
            .collect()
    };
    let cases = [
        ("PRINT $\"a{}b\"", "t.bas:2:10: error: empty braces"),
        ("PRINT $\"a{n b\"", "t.bas:2:10: error: this `{` is not closed"),
        (
            "PRINT $\"a}b\"",
            "t.bas:2:10: error: a `}` alone in an interpolated string: write `}}`",
        ),
        ("PRINT $\"total: {1 + }\"", "t.bas:2:21: error:"),
        (
            "PRINT $\"{x:0.00}\"",
            "t.bas:2:11: error: a format or a width in braces is not available yet",
        ),
        (
            "PRINT $\"{x,10}\"",
            "t.bas:2:11: error: a format or a width in braces is not available yet",
        ),
        ("PRINT $\"{a b}\"", "t.bas:2:12: error: expected `}`"),
        ("PRINT $\"abc", "error: the interpolated string is not closed"),
        ("PRINT $\"a{b", "t.bas:2:10: error: this `{` is not closed"),
    ];
    for (line, want) in cases {
        let got = errors(line);
        assert!(got.len() == 1 && got[0].contains(want), "{line}: {got:?}");
    }
    // One error for the statement, and the next statement is read: a `:` in braces does not end it.
    let got = errors("PRINT $\"{a:b}\": PRINT 1");
    assert_eq!(got.len(), 1, "{got:?}");
}

/// With the feature off, `$"…"` is the error a `$` that belongs to no name got before, at the `$` alone, and
/// the statement ends where it ended before: at the line end, not at a `:` in the string.
#[test]
fn interpolated_string_off() {
    for src in [
        "PRINT $\"n is {n}\"\n",
        "PRINT $\"{a:b}\" ; 1\n",
        "x = 1: PRINT $\"a\": PRINT 2\n",
    ] {
        let mut map = SourceMap::new();
        let file = map.add("t.bas", src.as_bytes().to_vec());
        let program = parse_settled(&mut map, file, &mut NoLoader);
        let p = program.main();
        assert_eq!(print(&p.green, src.as_bytes()), src.as_bytes());
        let got: Vec<String> = p.diagnostics.list().iter().map(|d| d.render(&map)).collect();
        assert_eq!(got.len(), 1, "{src}: {got:?}");
        assert!(
            got[0].contains(":1:7: error: expected an expression")
                || got[0].contains(":1:14: error: expected an expression"),
            "{src}: {got:?}"
        );
        assert!(!dump_tree(p.root(), src.as_bytes()).contains("InterpString"));
    }
}

/// The tree's dump and the rendered diagnostics of a file, its bytes printed back checked.
fn dump_and_errors(src: &str) -> (String, Vec<String>) {
    let mut map = SourceMap::new();
    let file = map.add("t.bas", src.as_bytes().to_vec());
    let program = parse_settled(&mut map, file, &mut NoLoader);
    let p = program.main();
    assert_eq!(print(&p.green, src.as_bytes()), src.as_bytes(), "round trip");
    let errors = p.diagnostics.list().iter().map(|d| d.render(&map)).collect();
    (dump_tree(p.root(), src.as_bytes()), errors)
}

/// `RETURN` in a SUB, a FUNCTION and the main module, with `RETURNVALUE` on and off (design 6 of `return-value`;
/// spec `language/procedures`). On, in a procedure, it is a `ProcReturnStmt` holding its values; in the main
/// module it stays a `ReturnStmt`, which `sema` refuses. Off, nothing new is read: no `ProcReturnStmt`, and
/// `RETURN 5` is the `ReturnStmt` with a target it was, which `sema` refuses as before.
#[test]
fn return_with_values() {
    use qb64rust_syntax::ast::{ProcDef, ProcReturnStmt, SourceFile};
    // The value counts of the `ProcReturnStmt`s in the first procedure's body, nested `IF`s included.
    let counts = |src: &str| -> (Vec<usize>, Vec<String>) {
        let program = parse_one(src.as_bytes());
        let p = program.main();
        let root = SourceFile::cast(p.root()).unwrap();
        let def = root.statements().find_map(ProcDef::cast).unwrap();
        let mut found = Vec::new();
        let mut stack: Vec<_> = def.body().collect();
        while let Some(n) = stack.pop() {
            if let Some(r) = ProcReturnStmt::cast(n) {
                found.push(r.values().count());
            }
            stack.extend(n.child_nodes());
        }
        found.sort_unstable();
        let errors = p.diagnostics.list().iter().map(|d| d.message.clone()).collect();
        (found, errors)
    };
    let lines: [(&str, &[usize]); 6] = [
        ("RETURN", &[0]),
        ("RETURN 5", &[1]),
        ("RETURN row", &[1]),
        ("RETURN a + b", &[1]),
        ("RETURN a, b", &[2]),
        ("IF x THEN RETURN 1 ELSE RETURN 2", &[1, 1]),
    ];
    for word in ["SUB", "FUNCTION"] {
        for (line, want) in lines {
            let body = format!("{word} f\n    {line}\nEND {word}\n");
            let on = format!("$EXTENSIONS:RETURNVALUE\n{body}");
            assert_eq!(counts(&on), (want.to_vec(), Vec::new()), "{word}: {line}");
            dump_and_errors(&on);
            let (dump, _) = dump_and_errors(&body);
            assert!(!dump.contains("ProcReturnStmt"), "{word}: {line}");
        }
    }
    // Off, `RETURN 5` in a procedure is a `ReturnStmt` with its target, and `RETURN a + b` a syntax error after
    // the target, as before.
    let (dump, errors) = dump_and_errors("FUNCTION f\n    RETURN 5\nEND FUNCTION\n");
    assert!(dump.contains("ReturnStmt") && errors.is_empty(), "{dump}");
    let (_, errors) = dump_and_errors("FUNCTION f\n    RETURN a + b\nEND FUNCTION\n");
    assert_eq!(errors.len(), 1, "{errors:?}");
    // In the main module `RETURN` keeps its target, on and off.
    for line in ["RETURN 100", "RETURN lab"] {
        for head in ["$EXTENSIONS:RETURNVALUE\n", ""] {
            let src = format!("{head}{line}\n");
            let (dump, errors) = dump_and_errors(&src);
            assert!(dump.contains("ReturnStmt") && !dump.contains("ProcReturnStmt"), "{src}");
            assert!(errors.is_empty(), "{src}: {errors:?}");
        }
    }
}

/// `RETURNS` in a FUNCTION header, and a list of targets, with `RETURNVALUE` on and off (design 6 of
/// `return-value`). On, the header holds a `ResultList` and `q, r = f(1)` is a `MultiAssignStmt`. A SUB call,
/// `PRINT , x` and `LOCATE , 5` are read as before. Off, nothing new is read.
#[test]
fn results_and_targets() {
    use qb64rust_syntax::ast::{MultiAssignStmt, ProcDef, SourceFile};
    // The header's result count (0 without `RETURNS`, 1 for one type), and the errors.
    let results = |src: &str| -> (usize, Vec<String>) {
        let program = parse_one(src.as_bytes());
        let p = program.main();
        let root = SourceFile::cast(p.root()).unwrap();
        let header = root
            .statements()
            .find_map(ProcDef::cast)
            .and_then(|d| d.header())
            .unwrap();
        let n = header.result_list().map_or(0, |l| match l.single() {
            Some(_) => 1,
            None => l.results().count(),
        });
        (n, p.diagnostics.list().iter().map(|d| d.message.clone()).collect())
    };
    let headers = [
        ("FUNCTION f RETURNS LONG", 1),
        ("FUNCTION f (a) RETURNS STRING", 1),
        ("FUNCTION f (a AS LONG) RETURNS (q AS LONG, r AS LONG)", 2),
        ("FUNCTION f RETURNS (q AS LONG, w AS STRING, d AS DOUBLE)", 3),
    ];
    for (header, want) in headers {
        let body = format!("{header}\nEND FUNCTION\n");
        let on = format!("$EXTENSIONS:RETURNVALUE\n{body}");
        assert_eq!(results(&on), (want, Vec::new()), "{header}");
        let (dump, errors) = dump_and_errors(&body);
        assert!(
            !dump.contains("ResultList") && errors.len() == 1,
            "{header}: {errors:?}"
        );
    }
    // One type where only `COLLECTIONS` is on; a list needs `RETURNVALUE`.
    assert_eq!(
        results("$EXTENSIONS:COLLECTIONS\nFUNCTION f RETURNS LONG\nEND FUNCTION\n"),
        (1, Vec::new())
    );
    let (_, errors) = results("$EXTENSIONS:COLLECTIONS\nFUNCTION f RETURNS (a AS LONG, b AS LONG)\nEND FUNCTION\n");
    assert!(errors.len() == 1 && errors[0].contains("`RETURNVALUE`"), "{errors:?}");
    // A result without a name, and a list of one.
    let (_, errors) = results("$EXTENSIONS:RETURNVALUE\nFUNCTION f RETURNS (LONG, LONG)\nEND FUNCTION\n");
    assert!(errors.len() == 1 && errors[0].contains("needs a name"), "{errors:?}");
    let (_, errors) = results("$EXTENSIONS:RETURNVALUE\nFUNCTION f RETURNS (q AS LONG)\nEND FUNCTION\n");
    assert!(errors.len() == 1 && errors[0].contains("`RETURNS type`"), "{errors:?}");
    // `returns` is a name elsewhere.
    let (dump, errors) = dump_and_errors("$EXTENSIONS:RETURNVALUE\nreturns = 1: PRINT returns\n");
    assert!(errors.is_empty() && dump.contains("AssignStmt"), "{errors:?}");

    // The targets of the statement read as a `MultiAssignStmt`, or `None`.
    let targets = |src: &str| -> (Option<usize>, Vec<String>) {
        let program = parse_one(src.as_bytes());
        let p = program.main();
        let root = SourceFile::cast(p.root()).unwrap();
        let multi = root.statements().find_map(MultiAssignStmt::cast);
        let n = multi.map(|m| {
            assert!(m.value().is_some());
            m.targets().count()
        });
        (n, p.diagnostics.list().iter().map(|d| d.message.clone()).collect())
    };
    let lines = [
        ("q, r = f(1)", Some(2)),
        ("p.x, v(1) = f(1)", Some(2)),
        ("a, b, c = f(1)", Some(3)),
        ("v(1), r = f(1)", None),
        ("Show a, b", None),
        ("PRINT , x", None),
        ("LOCATE , 5", None),
    ];
    for (line, want) in lines {
        let on = format!("$EXTENSIONS:RETURNVALUE\n{line}\n");
        assert_eq!(targets(&on).0, want, "{line}");
        let (dump, _) = dump_and_errors(&format!("{line}\n"));
        assert!(!dump.contains("MultiAssignStmt"), "{line}");
    }
    assert_eq!(
        targets("$EXTENSIONS:RETURNVALUE\nq, r = f(1)\n").1,
        Vec::<String>::new()
    );
}

/// `BYREF` before a parameter and before an argument, with `PARAMS` on and off (design 4 of
/// `parameter-passing`). On, a header's parameter has the word, and an argument is a `ByRefArg` holding its
/// expression. Off, nothing new is read: the tree and the errors are those of another name in its place.
#[test]
fn byref_markers() {
    use qb64rust_syntax::ast::{ArgList, ProcDef, SourceFile};
    // The marks of the first procedure's parameters, the arguments of every `ArgList` with the count marked, and
    // the errors.
    let read = |src: &str| -> (Vec<bool>, Vec<(usize, usize)>, Vec<String>) {
        let program = parse_one(src.as_bytes());
        let p = program.main();
        let root = SourceFile::cast(p.root()).unwrap();
        let params = root
            .statements()
            .find_map(ProcDef::cast)
            .and_then(|d| d.header())
            .map(|h| h.params().map(|x| x.byref().is_some()).collect())
            .unwrap_or_default();
        let mut lists = Vec::new();
        let mut stack = vec![p.root()];
        while let Some(n) = stack.pop() {
            if let Some(l) = ArgList::cast(n) {
                let given = l.args().iter().filter(|a| a.is_some()).count();
                lists.push((given, l.byref_args().filter(|b| b.expr().is_some()).count()));
            }
            stack.extend(n.child_nodes());
        }
        lists.sort_unstable();
        let errors = p.diagnostics.list().iter().map(|d| d.message.clone()).collect();
        (params, lists, errors)
    };
    // Off, the tree is that of the same text with another name for `BYREF`.
    let same_as_a_name = |src: &str| {
        let (dump, errors) = dump_and_errors(src);
        let (other, other_errors) = dump_and_errors(&src.replace("BYREF", "ZZREF"));
        assert!(!dump.contains("ByRefArg"), "{src}");
        assert_eq!(dump, other.replace("ZZREF", "BYREF"), "{src}");
        assert_eq!(errors.len(), other_errors.len(), "{src}");
    };
    let headers: [(&str, &[bool]); 4] = [
        ("SUB s (BYREF x AS LONG, y)", &[true, false]),
        ("SUB s (BYREF a() AS LONG)", &[true]),
        ("SUB s (BYREF REDIM a() AS LONG, BYREF b AS LONG)", &[true, true]),
        ("FUNCTION f& (n AS LONG, BYREF left AS LONG)", &[false, true]),
    ];
    for (header, want) in headers {
        let word = if header.starts_with("SUB") { "SUB" } else { "FUNCTION" };
        let body = format!("{header}\nEND {word}\n");
        let (params, _, errors) = read(&format!("$EXTENSIONS:PARAMS\n{body}"));
        assert_eq!((params.as_slice(), errors), (want, Vec::new()), "{header}");
        let (_, _, errors) = read(&body);
        assert_eq!(errors.len(), 1, "{header}: {errors:?}");
        same_as_a_name(&body);
    }
    // `REDIM` stands after `BYREF` only.
    let (_, _, errors) = read("$EXTENSIONS:PARAMS\nSUB s (REDIM a() AS LONG)\nEND SUB\n");
    assert_eq!(
        errors,
        ["`REDIM` in a header stands after `BYREF`: `BYREF REDIM name()`"]
    );
    // `BYVAL` stays an error in a SUB's header where `PARAMS` is on.
    let (_, _, errors) = read("$EXTENSIONS:PARAMS\nSUB s (BYVAL x AS LONG)\nEND SUB\n");
    assert_eq!(errors.len(), 1, "{errors:?}");
    // Each argument list: (arguments given, arguments marked). `s(BYREF n)` is a call with parentheses, which
    // `CALLPARENS` reads.
    // A word operator after `byref` makes it a variable: `s byref MOD 2` is one argument, unmarked.
    let lines: [(&str, &[(usize, usize)]); 11] = [
        ("s BYREF n, 2", &[(2, 1)]),
        ("s BYREF 5", &[(1, 1)]),
        ("s(BYREF n)", &[(1, 1)]),
        ("CALL s(2, BYREF n)", &[(2, 1)]),
        ("t = f(BYREF n)", &[(1, 1)]),
        ("s BYREF a()", &[(0, 0), (1, 1)]),
        ("s BYREF v(i), BYREF q.x", &[(1, 0), (2, 2)]),
        ("s byref", &[(1, 0)]),
        ("s byref MOD 2", &[(1, 0)]),
        ("s 1, byref AND 3", &[(2, 0)]),
        ("t = f(byref XOR 1)", &[(1, 0)]),
    ];
    for (line, want) in lines {
        let (_, lists, errors) = read(&format!("$EXTENSIONS:PARAMS, CALLPARENS\n{line}\n"));
        assert_eq!((lists.as_slice(), errors), (want, Vec::new()), "{line}");
        same_as_a_name(&format!("{line}\n"));
    }
}

/// The forms of shared records with `REFTYPES` on (design D4 of `ref-type`; spec `language/shared-records`): a
/// `REF TYPE` block, a field `OR NOTHING`, `NEW` with and without named fields, and `NOTHING` as a value.
#[test]
fn shared_record_forms() {
    insta::assert_snapshot!(tree(
        "$EXTENSIONS:REFTYPES, DIMINIT\nREF TYPE City\n    cash AS LONG\n    army AS Army OR NOTHING\nEND TYPE\n\
         DIM c AS City = NEW City(cash = 5, army = NOTHING)\nc = NEW City\nIF c.army <> NOTHING THEN x = 1\n"
    ));
}

/// The accessors of the new nodes: `TypeHeader::is_ref`, and `NEW`'s type name and named fields.
#[test]
fn shared_record_accessors() {
    use qb64rust_syntax::ast::{AssignStmt, Expr, SourceFile, TypeBlock};
    let src = "$EXTENSIONS:REFTYPES\nREF TYPE City\n    cash AS LONG\nEND TYPE\nTYPE Spot\n    x AS LONG\nEND TYPE\n\
               c = NEW City(cash = 5 + 1, name = \"x\")\n";
    let program = parse_one(src.as_bytes());
    assert!(!program.main().diagnostics.has_errors());
    let root = SourceFile::cast(program.main().root()).unwrap();
    let text = |t: qb64rust_syntax::tree::Tok| &src[t.span.start as usize..t.span.end as usize];
    let refs: Vec<_> = root
        .statements()
        .filter_map(TypeBlock::cast)
        .map(|b| {
            let h = b.header().unwrap();
            (h.is_ref(), h.name().map(text))
        })
        .collect();
    assert_eq!(refs, [(true, Some("City")), (false, Some("Spot"))]);
    let assign = root.statements().find_map(AssignStmt::cast).unwrap();
    let Some(Expr::New(new)) = assign.value() else {
        panic!("not a NEW");
    };
    assert_eq!(new.type_name().map(text), Some("City"));
    let names: Vec<_> = new.args().map(|a| a.name().map(text)).collect();
    assert_eq!(names, [Some("cash"), Some("name")]);
}

/// `_REF TYPE`, `_NEW` and `_NOTHING` under `_REFTYPES`, where the plain words stay names (spec
/// `compiler/extensions`, "The underscore spelling of REFTYPES").
#[test]
fn shared_record_underscore_words() {
    let out = tree(
        "$EXTENSIONS:_REFTYPES\n_REF TYPE City\n    n AS LONG\nEND TYPE\nc = _NEW City\nd = _NOTHING\n\
         new = 1\nnothing = 2\nref = 3\n",
    );
    assert!(!out.contains("error"), "{out}");
    assert_eq!(out.matches("RefMarker").count(), 1, "{out}");
    assert_eq!(out.matches("NewExpr").count(), 1, "{out}");
    assert_eq!(out.matches("NothingExpr").count(), 1, "{out}");
}

/// With `REFTYPES` on, the plain words are reserved and the error names the underscore spelling; with it off,
/// they are names and the trees have none of the new nodes.
#[test]
fn shared_record_words_off_and_reserved() {
    let body = "new = 1\nnothing = 2\nref = 3\nx = nothing + new\n";
    let off = tree(body);
    assert!(!off.contains("error"), "{off}");
    for kind in ["RefMarker", "NewExpr", "NothingExpr"] {
        assert!(!off.contains(kind), "{off}");
    }
    let on = parse_one(format!("$EXTENSIONS:REFTYPES\n{body}").as_bytes());
    let errors = on.main().diagnostics.list();
    assert!(
        errors.iter().any(|e| e.message.contains("$EXTENSIONS:_REFTYPES")),
        "{errors:?}"
    );
}

/// A file saved by QuickBASIC 4.5 in its binary form: 0xFC, 0, and bytes that are no BASIC text.
const QB45_BINARY: &[u8] = &[0xFC, 0, 1, 0, 12, 0, 0x81, 0, 200, 201, 0, 0, b'A', b'"', 10, 7];

/// Spec `compiler/pipeline`, "A file saved in a binary form": one error at the file's start that names the form,
/// and no parse error from the file's bytes. The tree still holds every byte.
#[test]
fn a_binary_file_gets_one_error() {
    let p = parse_one(QB45_BINARY);
    let errors = p.main().diagnostics.list();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].message.contains("QuickBASIC 4.5's binary format"),
        "{errors:?}"
    );
    assert_eq!((errors[0].span.start, errors[0].span.end), (0, 0));
    assert_eq!(p.main().root().span().end as usize, QB45_BINARY.len());
    assert_eq!(p.main().root().child_nodes().count(), 0);
}

/// A loader that gives the binary file for every include.
struct BinaryLoader;

impl qb64rust_syntax::Loader for BinaryLoader {
    fn load(
        &mut self,
        map: &mut SourceMap,
        _from: qb64rust_base::FileId,
        _path: &[u8],
    ) -> Result<qb64rust_base::FileId, qb64rust_syntax::LoadError> {
        Ok(map.add("old.bas", QB45_BINARY.to_vec()))
    }
}

/// An included binary file is reported in its own tree, and the including file is parsed as it stands.
#[test]
fn an_included_binary_file_gets_one_error() {
    let mut map = SourceMap::new();
    let file = map.add("t.bas", b"PRINT 1\n'$INCLUDE:'old.bas'\nPRINT 2\n".to_vec());
    let program = parse_settled(&mut map, file, &mut BinaryLoader);
    assert!(program.main().diagnostics.list().is_empty());
    let all = program.diagnostics();
    assert_eq!(all.list().len(), 1, "{:?}", all.list());
    assert_eq!(map.file(all.list()[0].span.file).name, "old.bas");
    assert!(all.list()[0].message.contains("QuickBASIC 4.5's binary format"));
}

/// `TRY … CATCH … END TRY` where `TRYCATCH` is on (OpenSpec change `try-catch`; spec `language/try-blocks`, "The TRY
/// block"): one inside another's `CATCH` part, a whole block on one line, and empty parts.
#[test]
fn try_blocks() {
    insta::assert_snapshot!(tree(
        "$EXTENSIONS:TRYCATCH\nTRY\n    OPEN f$ FOR INPUT AS #1\nCATCH\n    TRY\n        x = 1\n    CATCH\n        x = 2\n    \
         END TRY\nEND TRY\nTRY: CLOSE: CATCH: x = 3: END TRY\nTRY\nCATCH\nEND TRY\n"
    ));
}

/// The `FINALLY` part (OpenSpec change `try-finally`): alone, after a `CATCH`, in a block on one line, and empty.
#[test]
fn try_finally_blocks() {
    insta::assert_snapshot!(tree(
        "$EXTENSIONS:TRYCATCH\nTRY\n    x = 1\nFINALLY\n    CLOSE #1\nEND TRY\nTRY\n    x = 1\nCATCH\n    x = 2\nFINALLY\n    \
         x = 3\nEND TRY\nTRY: CLOSE: CATCH: x = 3: FINALLY: x = 4: END TRY\nTRY\nCATCH\nFINALLY\nEND TRY\n"
    ));
}

/// The accessors of the new nodes: the statements of each part, and the closing line.
#[test]
fn try_block_accessors() {
    use qb64rust_syntax::ast::{SourceFile, TryBlock};
    let program =
        parse_one(b"$EXTENSIONS:TRYCATCH\nTRY\nx = 1\ny = 2\nCATCH\nz = 3\nFINALLY\nCLOSE\nx = 4\ny = 5\nEND TRY\n");
    assert!(!program.main().diagnostics.has_errors());
    let root = SourceFile::cast(program.main().root()).unwrap();
    let block = root.statements().find_map(TryBlock::cast).unwrap();
    assert_eq!(block.try_part().unwrap().body().count(), 2);
    assert_eq!(block.catch_part().unwrap().body().count(), 1);
    assert_eq!(block.finally_part().unwrap().body().count(), 3);
    assert!(block.end().is_some());
}

/// `_TRY`, `_CATCH`, `_FINALLY` and `END _TRY` under `_TRYCATCH`, where the plain words stay names (spec `compiler/extensions`,
/// "The underscore spelling of TRYCATCH").
#[test]
fn try_block_underscore_words() {
    let out = tree("$EXTENSIONS:_TRYCATCH\n_TRY\ntry = 1\n_CATCH\ncatch = 2\n_FINALLY\nfinally = 4\nEND _TRY\n");
    assert!(!out.contains("error"), "{out}");
    assert_eq!(out.matches("TryBlock").count(), 1, "{out}");
    assert_eq!(out.matches("AssignStmt").count(), 3, "{out}");
}

/// With `TRYCATCH` off, `try`, `catch` and `finally` are names, and the tree is that of the same text with other names (spec
/// `language/try-blocks`, "The words where TRYCATCH is off"). With it on they are reserved, and the error names the
/// underscore spelling.
#[test]
fn try_words_off_and_reserved() {
    let body = "try = 1: catch = 2: PRINT try + catch\ntry\nCATCH 5\nDIM try AS LONG\nfinally = 4: PRINT finally\n";
    let (off, errors) = dump_and_errors(body);
    let named = body
        .replace("try", "zry")
        .replace("catch", "zatch")
        .replace("CATCH", "ZATCH")
        .replace("finally", "zinally");
    let (other, other_errors) = dump_and_errors(&named);
    assert_eq!(
        off,
        other
            .replace("zry", "try")
            .replace("zatch", "catch")
            .replace("ZATCH", "CATCH")
            .replace("zinally", "finally")
    );
    assert_eq!((errors.len(), other_errors.len()), (0, 0), "{errors:?}");
    for line in ["DIM try AS LONG", "finally = 4"] {
        let on = parse_one(format!("$EXTENSIONS:TRYCATCH\n{line}\n").as_bytes());
        let errors = on.main().diagnostics.list();
        assert!(
            errors.iter().any(|e| e.message.contains("$EXTENSIONS:_TRYCATCH")),
            "{line}: {errors:?}"
        );
    }
}

/// The errors of a block that is not whole, each at its line (spec `language/try-blocks`, "Compile errors of the
/// block"): neither `CATCH` nor `FINALLY`, no `END TRY`, a second `CATCH` or `FINALLY`, a `CATCH` after the `FINALLY`,
/// `CATCH`, `FINALLY` and `END TRY` outside a block, and either word with a name after it.
#[test]
fn try_block_errors() {
    let lines = |body: &str| dump_and_errors(&format!("$EXTENSIONS:TRYCATCH\n{body}")).1;
    let all: Vec<String> = [
        "TRY\nCLOSE #1\nEND TRY\n",
        "x = 1\nTRY\nx = 2\nCATCH\nx = 3\n",
        "TRY\nCATCH\nx = 1\nCATCH\nEND TRY\n",
        "CATCH\n",
        "END TRY\n",
        "FINALLY\n",
        "TRY\nFINALLY\nx = 1\nFINALLY\nEND TRY\n",
        "TRY\nFINALLY\nx = 1\nCATCH\nEND TRY\n",
        "TRY\nx = 1\nFINALLY f\nEND TRY\n",
        "TRY\nx = 1\nFINALLY\nx = 2\n",
        "TRY\nx = 1\nCATCH e\nEND TRY\n",
        "IF x THEN\nTRY\nEND IF\nCATCH\nEND TRY\n",
    ]
    .iter()
    .flat_map(|body| {
        let errors = lines(body);
        assert!(!errors.is_empty(), "{body}");
        std::iter::once(format!("-- {}", body.trim_end().replace('\n', " | "))).chain(errors)
    })
    .collect();
    insta::assert_snapshot!(all.join("\n"));
}
