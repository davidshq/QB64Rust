//! The order in which the edition `next` evaluates the parts of a statement, and its `SELECT CASE` (OpenSpec change
//! `next-evaluation-order`; specs `language/evaluation-order`, `language/procedures`, `language/control-flow`). The order
//! belongs to the edition, so the verification suite, which builds without one, cannot hold these programs. The longer
//! ones are in `source_order\`, each with its reviewed output.

use crate::support::{self, COMPILER_LIMIT, PROGRAM_LIMIT, run, unattended};
use std::fmt::Write;
use std::process::Command;

#[expect(clippy::disallowed_methods, reason = "the compiler's and the program's own messages")]
pub(crate) fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

/// Builds `program` with the settings file `settings` and runs it: it prints `expected` and ends well.
pub(crate) fn prints_with(settings: &str, program: &str, expected: &str) {
    prints_beside(settings, &[], program, expected);
}

/// [`prints_with`] of a program that has the files `others`, each a name and its text, beside it.
pub(crate) fn prints_beside(settings: &str, others: &[(&str, &str)], program: &str, expected: &str) {
    prints_in(&[], settings, others, program, expected);
}

/// [`prints_beside`] with the environment variables `vars` set for the compiler.
pub(crate) fn prints_in(vars: &[(&str, &str)], settings: &str, others: &[(&str, &str)], program: &str, expected: &str) {
    let d = tempfile::Builder::new().prefix("qb64rust-order-").tempdir().unwrap();
    std::fs::write(d.path().join("qb64rust.toml"), settings).unwrap();
    for (name, text) in others {
        std::fs::write(d.path().join(name), text).unwrap();
    }
    std::fs::write(d.path().join("p.bas"), program).unwrap();
    let exe = d.path().join(format!("p{}", std::env::consts::EXE_SUFFIX));
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_qb64rust"));
    cmd.env(support::OBJECTS_LOCK_ENV, support::objects_lock());
    cmd.current_dir(d.path())
        .envs(vars.iter().copied())
        .args(["-q", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
    let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
    assert!(o.status.success(), "{}", text(&o.stdout));
    let o = run(
        unattended(&exe).current_dir(d.path()).env("QB64PE_NOPROMPT", "y"),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    assert_eq!(text(&o.stdout), expected);
    assert_eq!((text(&o.stderr).as_str(), o.status.code()), ("", Some(0)));
}

pub(crate) const NEXT: &str = "[project]\nedition = \"next\"\n";

/// "A variable is read where it stands", and "A later argument changes the variable, in next": each kind of value (number,
/// string, record, array, list, map, shared record) in each place, before a FUNCTION that changes it.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_part_has_the_value_of_its_turn() {
    prints_with(
        NEXT,
        include_str!("source_order/values.bas"),
        include_str!("source_order/values.out"),
    );
}

/// "The order in the edition next", "The store comes last" and "The targets' indexes in next": the calls of each
/// statement count up from 1.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn calls_run_from_left_to_right() {
    prints_with(
        NEXT,
        include_str!("source_order/calls.bas"),
        include_str!("source_order/calls.out"),
    );
}

/// The same where a statement nests or repeats: list literals, `NEW`, `+=`, calls in calls, in `_ANDALSO`, `_IIF` and the test
/// of a loop, recursion, a `_BIT` array, and a shared record's field and a map's item among several targets.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn nested_and_conditional_parts_keep_their_values() {
    prints_with(
        NEXT,
        include_str!("source_order/nested.bas"),
        include_str!("source_order/nested.out"),
    );
}

/// "An index outside", "The value makes the array smaller" and "Two errors".
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn an_error_in_the_target_comes_first_and_nothing_is_stored() {
    prints_with(
        NEXT,
        include_str!("source_order/errors.bas"),
        include_str!("source_order/errors.out"),
    );
}

/// The copies made for a call are freed, also when a later argument raises an error: 6,000 calls with nine copies of up
/// to 24 KB each end well. That memory does not grow was measured (design D3).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn copies_for_a_call_are_freed_after_an_error() {
    prints_with(NEXT, include_str!("source_order/copies.bas"), " 9000  3000 \n");
}

/// "The selector of SELECT CASE in the edition next" and "The comparisons of a CASE in the edition next".
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn select_case_reads_its_selector_once_and_compares_as_if() {
    prints_with(
        NEXT,
        include_str!("source_order/select.bas"),
        include_str!("source_order/select.out"),
    );
}

/// A `CASE` matches exactly when the same comparison in an `IF` is true: each item form, for each pair of numeric types
/// and for numbers written in the program.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_case_agrees_with_if_for_every_pair_of_types() {
    const TYPES: [&str; 14] = [
        "_BYTE",
        "_UNSIGNED _BYTE",
        "INTEGER",
        "_UNSIGNED INTEGER",
        "LONG",
        "_UNSIGNED LONG",
        "_INTEGER64",
        "_UNSIGNED _INTEGER64",
        "SINGLE",
        "DOUBLE",
        "_FLOAT",
        "_BIT * 5",
        "_OFFSET",
        "_UNSIGNED _OFFSET",
    ];
    const VALUES: [&str; 14] = [
        "0",
        "1",
        "2",
        "2.4",
        "2.5",
        "-1",
        "127.6",
        "255",
        "32767.5",
        "65535",
        "16777217",
        "4294967295",
        "9007199254740993",
        "0.1",
    ];
    const ITEMS: [(&str, &str); 8] = [
        ("v", "e = v"),
        ("v TO w", "e >= v _ANDALSO e <= w"),
        ("IS = v", "e = v"),
        ("IS <> v", "e <> v"),
        ("IS < v", "e < v"),
        ("IS > v", "e > v"),
        ("IS <= v", "e <= v"),
        ("IS >= v", "e >= v"),
    ];
    // `Check` counts the tests and those where the two disagree.
    let test = |item: &str, condition: &str| {
        format!(
            "    SELECT CASE e: CASE {item}: Check(_TRUE, {condition}): CASE ELSE: Check(_FALSE, {condition}): END SELECT\n"
        )
    };
    // A type that does not hold a value takes its low bits: a store of it would raise error 6.
    let set = |name: &str, ty: &str, index: &str| {
        if ty.starts_with("_BIT") {
            format!("{name} = ((_CAST(_INTEGER64, t({index})) AND 31) XOR 16) - 16")
        } else {
            format!("{name} = _CAST({ty}, t({index}))")
        }
    };
    let n = VALUES.len();
    let (mut calls, mut subs) = (String::new(), String::new());
    for (a, selector) in TYPES.iter().enumerate() {
        for (b, item) in TYPES.iter().enumerate() {
            writeln!(calls, "    P{a}x{b}(i, j, j MOD {n} + 1)").unwrap();
            writeln!(subs, "SUB P{a}x{b} (i AS LONG, j AS LONG, k AS LONG)").unwrap();
            writeln!(subs, "    DIM e AS {selector}, v AS {item}, w AS {item}").unwrap();
            let sets = [set("e", selector, "i"), set("v", item, "j"), set("w", item, "k")];
            writeln!(subs, "    {}", sets.join(": ")).unwrap();
            for (item, condition) in ITEMS {
                subs.push_str(&test(item, condition));
            }
            subs.push_str("END SUB\n");
        }
        writeln!(calls, "    IF j = 1 THEN Q{a}(i)").unwrap();
        write!(
            subs,
            "SUB Q{a} (i AS LONG)\n    DIM e AS {selector}\n    {}\n",
            set("e", selector, "i")
        )
        .unwrap();
        for v in VALUES {
            for (item, condition) in ITEMS {
                let number = |s: &str| s.replace('v', v).replace('w', "2.6");
                subs.push_str(&test(&number(item), &number(condition)));
            }
        }
        subs.push_str("END SUB\n");
    }
    let mut program = format!("$CONSOLE:ONLY\nDIM SHARED tests AS LONG, bad AS LONG, t(1 TO {n}) AS _FLOAT\n");
    program.push_str("DIM i AS LONG, j AS LONG\n");
    for (i, v) in VALUES.iter().enumerate() {
        writeln!(program, "t({}) = {v}", i + 1).unwrap();
    }
    write!(program, "FOR i = 1 TO {n}: FOR j = 1 TO {n}\n{calls}NEXT: NEXT\n").unwrap();
    program.push_str("PRINT tests; bad\nSYSTEM\n");
    program.push_str("SUB Check (c AS LONG, f AS LONG)\n    tests = tests + 1\n");
    program.push_str("    IF (c <> 0) <> (f <> 0) THEN bad = bad + 1\nEND SUB\n");
    let (types, items) = (TYPES.len(), ITEMS.len());
    let tests = types * types * n * n * items + types * n * n * items;
    prints_with(NEXT, &(program + &subs), &format!(" {tests}  0 \n"));
}

/// The parameters of a file with `PARAMS` off are the caller's variables, so a later argument's change shows; and
/// "Indexes evaluated once in next", in a file with `TRYCATCH` off.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn the_order_does_not_come_from_an_extension() {
    let program = r#"$CONSOLE:ONLY
TYPE Mixed
    n AS LONG
    s AS STRING
    f AS STRING * 2
END TYPE
DIM SHARED t AS STRING
DIM a(0 TO 2) AS Mixed, b(0 TO 2) AS Mixed
t = "old"
Show(t, Change())
t = "old"
PRINT t; "+"; LEFT$(t, 3) + STR$(Change())
b(2).s = "copied"
a(F(1)) = b(F(2))
PRINT a(1).s
a(F(1)).n = F(2)
PRINT
SYSTEM
SUB Show (s AS STRING, n AS LONG)
    PRINT s; n
END SUB
FUNCTION Change () RETURNS LONG
    t = "new"
    RETURN 1
END FUNCTION
FUNCTION F (n AS LONG) RETURNS LONG
    PRINT n;
    RETURN n
END FUNCTION
"#;
    let off = format!("{NEXT}\n[extensions]\nparams = false\ntrycatch = false\n");
    prints_with(&off, program, "new 1 \nold+old 1\n 1  2 copied\n 1  2 \n");
}

/// The extensions alone, in the edition `qb64pe`, keep QB64pe's order.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn the_edition_qb64pe_keeps_its_order_with_every_extension_on() {
    let program = r#"$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
TYPE Plain
    n AS LONG
END TYPE
DIM SHARED t AS STRING, v AS LONG
DIM r(0 TO 2) AS Plain
t = "old"
PRINT t + Change()
r(F(1)).n = F(2)
PRINT
v = 1
SELECT EVERYCASE v
    CASE 1: PRINT "one": v = 2
    CASE 2: PRINT "two"
    CASE 1.6: PRINT "rounded"
END SELECT
SYSTEM
FUNCTION Change RETURNS STRING
    t = "new"
    RETURN ""
END FUNCTION
FUNCTION F (n AS LONG) RETURNS LONG
    PRINT n;
    RETURN n
END FUNCTION
"#;
    prints_with(
        "[project]\nedition = \"qb64pe\"\n",
        program,
        "new\n 2  1 \none\ntwo\nrounded\n",
    );
}
