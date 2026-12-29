//! The edition of a project (OpenSpec change `edition-next`; spec `compiler/editions`): what `edition = "next"`
//! turns on, the keys that go over it, `--edition`, `--no-settings` and `--list-editions`. Each run stops at a dump
//! or an error, so none builds.

use crate::support::{self, qb64rust, write};
use std::path::Path;
use std::process::Output;

/// An `ENUM` block and a use of it: it compiles only where `ENUM` is on.
const BLOCK: &str = "ENUM Hue\n    Red\n    Green\nEND ENUM\nDIM c AS Hue\nc = Hue.Green\n";

/// The error `OPTION _EXPLICIT` gives for `x`.
const UNDECLARED: &str = "variable `x` (SINGLE) is not declared (`OPTION _EXPLICIT`)";

#[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

/// The check of `p.bas` in `dir` with `args` before it: its exit status and its output.
fn check(dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    let mut all = vec!["--dump", "ir"];
    all.extend_from_slice(args);
    all.push("p.bas");
    let o = qb64rust(dir, &all);
    (o.status.code(), text(&o))
}

/// "What the next edition turns on": an `ENUM` with no `$EXTENSIONS` line compiles, and an undeclared variable is
/// the error of `OPTION _EXPLICIT`, also in an included file. With no edition, both are as QB64pe has them.
#[test]
fn the_next_edition() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("p.bas"), BLOCK);
    assert_eq!(check(d.path(), &[]).0, Some(1));
    write(&d.path().join("qb64rust.toml"), "[project]\nedition = \"next\"\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(0), "{out}");

    write(&d.path().join("p.bas"), "x = 1\nPRINT x\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains(&format!("p.bas:1:1: error: {UNDECLARED}")), "{out}");

    write(&d.path().join("p.bas"), "'$INCLUDE: 'lib.bm'\n");
    write(&d.path().join("lib.bm"), "y = 2\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("lib.bm:1:1: error: variable `y`"), "{out}");

    write(&d.path().join("qb64rust.toml"), "[project]\nedition = \"qb64pe\"\n");
    assert_eq!(check(d.path(), &[]).0, Some(0));
}

/// "Settings go over the edition": `explicit = false` in a `next` project, and `explicit = true` alone.
#[test]
fn explicit_goes_over_the_edition() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("p.bas"), "x = 1\nPRINT x\n");
    write(
        &d.path().join("qb64rust.toml"),
        "[project]\nedition = \"next\"\nexplicit = false\n",
    );
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(0), "{out}");
    write(&d.path().join("qb64rust.toml"), "[project]\nexplicit = true\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains(UNDECLARED), "{out}");
}

/// "The edition key" and "A bad explicit key": the file and its line are named.
#[test]
fn a_bad_edition_or_explicit() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("p.bas"), "PRINT 1\n");
    write(&d.path().join("qb64rust.toml"), "[project]\nedition = \"2027\"\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("qb64rust.toml:2:"), "{out}");
    assert!(out.contains("\"next\" or \"qb64pe\""), "{out}");
    write(&d.path().join("qb64rust.toml"), "[project]\nexplicit = \"yes\"\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("qb64rust.toml:2:"), "{out}");
}

/// "Edition option": `--edition next` with no settings file, `--no-settings` over a `next` file, and a bad value.
#[test]
fn the_edition_option() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("p.bas"), "x = 1\nPRINT x\n");
    assert_eq!(check(d.path(), &[]).0, Some(0));
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains(UNDECLARED), "{out}");

    write(&d.path().join("qb64rust.toml"), "[project]\nedition = \"next\"\n");
    assert_eq!(check(d.path(), &[]).0, Some(1));
    let (code, out) = check(d.path(), &["--no-settings"]);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(0), "{out}");

    let (code, out) = check(d.path(), &["--edition", "modern"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("\"next\" or \"qb64pe\""), "{out}");
}

/// "The group turns declarations with a value on" (OpenSpec change `declare-with-value`): in the edition `next`,
/// with no `$EXTENSIONS` line, a `DIM` with a value and a `FOR` line that declares its counter compile, and each
/// declares its name for `OPTION _EXPLICIT`, which `next` turns on. In the edition `qb64pe` the same file fails.
#[test]
fn the_next_edition_declares_with_a_value() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("p.bas"),
        "DIM n AS LONG = 3\nFOR i AS INTEGER = 1 TO n\n    PRINT i * n\nNEXT\n",
    );
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(1), "{out}");
}

/// "The group turns compound assignment on" (OpenSpec change `compound-assign`): in the edition `next`, with no
/// `$EXTENSIONS` line, `+=`, `-=` and `*=` compile. In the edition `qb64pe` the same file fails.
#[test]
fn the_next_edition_has_compound_assignment() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("p.bas"),
        "DIM n AS LONG = 3\nDIM a(2) AS INTEGER\nn += 2\na(1) -= n\nn *= 4\nPRINT n; a(1)\n",
    );
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(1), "{out}");
}

/// "The group turns interpolated strings on" (OpenSpec change `string-interpolation`): in the edition `next`, with
/// no `$EXTENSIONS` line, a `PRINT` of an interpolated string compiles, its number through `_TOSTR$`. In the
/// edition `qb64pe` the same file fails.
#[test]
fn the_next_edition_has_interpolated_strings() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("p.bas"), "DIM n AS LONG = 3\nPRINT $\"{n} items\"\n");
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("_TOSTR"), "{out}");
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(1), "{out}");
}

/// "The group turns RETURNVALUE on" (OpenSpec change `return-value`): in the edition `next`, with no `$EXTENSIONS`
/// line, a FUNCTION with one result and one with two compile, and a `GOSUB` fails with the message that says to
/// write a SUB. In the edition `qb64pe` the file with results fails.
#[test]
fn the_next_edition_has_return_values() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("p.bas"),
        "DIM q AS LONG, r AS LONG\nq, r = DivMod(17, 5)\nPRINT Twice(q); r\n\
         FUNCTION Twice (n AS LONG) RETURNS LONG\n    RETURN n * 2\nEND FUNCTION\n\
         FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)\n    \
         RETURN a \\ b, a MOD b\nEND FUNCTION\n",
    );
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(1), "{out}");
    write(&d.path().join("p.bas"), "GOSUB work\nEND\nwork:\nPRINT \"w\"\nRETURN\n");
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(
        out.contains("p.bas:1:1: error: `GOSUB` is not available where `RETURNVALUE` is on: write a SUB and call it"),
        "{out}"
    );
}

/// "The group turns PARAMS on" (OpenSpec change `parameter-passing`): in the edition `next`, with no `$EXTENSIONS`
/// line, a SUB gets a copy of a plain argument and shares one marked `BYREF`; the IR shows the copy as a `Temp`
/// and the shared one as a `Ref`. In the edition `qb64pe` the same file fails at `BYREF`.
#[test]
fn the_next_edition_has_params() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("p.bas"),
        "DIM a AS LONG, b AS LONG\nBoth(a, BYREF b)\nPRINT a; b\n\
         SUB Both (x AS LONG, BYREF y AS LONG)\n    x = 1: y = 2\nEND SUB\n",
    );
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(0), "{out}");
    let o = qb64rust(d.path(), &["--edition", "next", "--dump", "ir", "p.bas"]);
    let ir = text(&o);
    assert!(ir.contains("Call BOTH [Temp(Var A:I32), Ref B:I32]"), "{ir}");
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(1), "{out}");
}

/// "The group turns shared records on" (OpenSpec change `ref-type`): in the edition `next`, with no `$EXTENSIONS`
/// line, a `REF TYPE` is declared and used. `new` names a variable only with `reftypes = "underscore"`, and in the
/// edition `qb64pe` the block fails.
#[test]
fn the_next_edition_has_shared_records() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("p.bas"),
        "REF TYPE City\n    cname AS STRING\n    near AS City OR NOTHING\nEND TYPE\n\
         DIM a AS City = NEW City(cname = \"Cairo\"), b AS City = a\nb.near = a\n\
         IF a.near <> NOTHING THEN PRINT a.near.cname; a = b\n",
    );
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(1), "{out}");
    write(&d.path().join("p.bas"), "DIM new AS LONG\nnew = 3\nPRINT new\n");
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("`new` is a reserved word in this file"), "{out}");
    let settings = "[project]\nedition = \"next\"\n[extensions]\nreftypes = \"underscore\"\n";
    write(&d.path().join("qb64rust.toml"), settings);
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(0), "{out}");
}

/// In the edition `next` a named label that nothing uses is an error, in an included file too, and no key of the
/// project turns it off; elsewhere it is the warning `unused-label` (user, 2026-12-18). A label in use, a line number
/// and a label that only a skipped `$IF` branch names are none.
#[test]
fn an_unused_label_is_an_error_in_next() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("p.bas");
    let error = "error: label `done` is never used; the edition `next` takes no unused label";
    write(&p, "PRINT 1\ndone:\nPRINT 2\n");
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains(&format!("p.bas:2:1: {error}")), "{out}");
    let (code, out) = check(d.path(), &["-w"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("p.bas:2:1: warning: label `done` is never used\n"),
        "{out}"
    );
    let settings = "[project]\nedition = \"next\"\n[lints]\nunused-label = false\n";
    write(&d.path().join("qb64rust.toml"), settings);
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains(error), "{out}");
    // In an included file.
    write(&d.path().join("lib.bm"), "SUB Show\n    done:\n    PRINT 3\nEND SUB\n");
    write(&p, "Show()\n'$INCLUDE:'lib.bm'\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("lib.bm:2:5: ") && out.contains(error), "{out}");
    // Labels in use, a line number, a SUB's call with a colon, and a label only a skipped branch names.
    write(
        &p,
        "DIM n AS LONG\n10 again:\nn = n + 1\nShow: PRINT n\nIF n < 3 THEN GOTO again\n\
         RESTORE numbers\nREAD n\n$IF LINUX AND MAC THEN\n    GOTO spare\n$END IF\nspare:\nEND\nnumbers:\nDATA 5\n\
         SUB Show\n    PRINT \"s\"\nEND SUB\n",
    );
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(0), "{out}");
}

/// A refused `CONST` gives no second error where its name is used (spec `compiler/editions`, "A refused CONST in the
/// next edition"): not "not declared" in `next`, nor at a later `CONST` that names it, also for an item the refused
/// statement skipped and in a SUB. A name no `CONST` gave is still not declared. In the edition `qb64pe`, where
/// `PRINT k` makes `k` an implicit variable, the later `CONST` gives no error either; a variable `DIM`med after the
/// refused `CONST` keeps its error there.
#[test]
fn a_refused_const_gives_no_second_error() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("p.bas"),
        "CONST k = \"a\" + 1, m = 3\nPRINT k; m\nk = 5\nCONST j = k * 2\nDIM x AS LONG\nx = nothere + 1\nShow\n\
         SUB Show\n    PRINT k\n    CONST s = 1 + \"b\"\n    PRINT s\nEND SUB\n",
    );
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(1), "{out}");
    let errors: Vec<&str> = out.lines().filter(|l| l.contains(": error: ")).collect();
    assert_eq!(
        errors,
        [
            "p.bas:1:11: error: cannot mix strings and numbers",
            "p.bas:6:5: error: variable `nothere` (SINGLE) is not declared (`OPTION _EXPLICIT`)",
            "p.bas:10:15: error: cannot mix strings and numbers",
        ],
        "{out}"
    );
    assert!(!out.contains("not supported yet"), "{out}");

    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(1), "{out}");
    let errors: Vec<&str> = out.lines().filter(|l| l.contains(": error: ")).collect();
    assert_eq!(
        errors,
        [
            "p.bas:1:15: error: cannot mix strings and numbers",
            "p.bas:10:17: error: cannot mix strings and numbers",
        ],
        "{out}"
    );

    write(
        &d.path().join("p.bas"),
        "CONST z = \"c\" + 1\nDIM z AS LONG\nCONST w = z\n",
    );
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(
        out.contains("p.bas:3:11: error: `z` is a variable, not a constant"),
        "{out}"
    );

    // A main refused `CONST` used in a SUB, where `PRINT k` makes an implicit local `k`.
    write(
        &d.path().join("p.bas"),
        "CONST k = \"a\" + 1\nShow\nSUB Show\n    PRINT k\n    CONST j = k * 2\nEND SUB\n",
    );
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(1), "{out}");
    let errors: Vec<&str> = out.lines().filter(|l| l.contains(": error: ")).collect();
    assert_eq!(errors, ["p.bas:1:15: error: cannot mix strings and numbers"], "{out}");
}

/// The older forms that `next` leaves out (spec `compiler/editions`, "Forms the next edition leaves out"; user,
/// 2026-12-18): each program with the errors it gets in `next`, all of them and no others. In the edition `qb64pe` none
/// of them is given.
#[test]
fn next_leaves_older_forms_out() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("p.bas");
    let cases: &[(&str, &[&str])] = &[
        // Conditions of `$IF`.
        (
            "$IF DEBUG THEN\nPRINT 1\n$END IF\n$IF MODE > 3 THEN\n$END IF\n",
            &[
                "1:1: error: `DEBUG` has no value here: give it one above with `$LET DEBUG = 0`, or ask `DEBUG = DEFINED`",
                "4:1: error: `MODE` has no value here: give it one above with `$LET MODE = 0`, or ask `MODE = DEFINED`",
            ],
        ),
        (
            "$LET A = 1\n$IF (A = 1) THEN\n$END IF\n$IF DEFINED(A) THEN\n$END IF\n",
            &[
                "2:1: error: a `$IF` condition has no parentheses: put one `$IF` inside the other",
                "4:1: error: a `$IF` condition has no calls: to ask whether a name has a value, write `A = DEFINED`",
            ],
        ),
        (
            "$IF A = UNDEFINED THEN\n$ELSEIF B THEN\n$END IF\n$IF A <> UNDEFINED THEN\n$ELSEIF B THEN\n$END IF\n",
            &["5:1: error: `B` has no value here: give it one above with `$LET B = 0`, or ask `B = DEFINED`"],
        ),
        // Declarations without a type. One such name gives no error where it is used.
        (
            "DIM a, b AS LONG\nPRINT a; b\nDIM c()\nDIM d%, e AS LONG\nDIM f() AS LONG\nREDIM f(5)\nSub1(1)\n\
             SUB Sub1 (n)\n    STATIC k\n    PRINT n; k\nEND SUB\n",
            &[
                "1:5: error: `a` has no type: write one after it with `AS`, such as `AS LONG`",
                "3:5: error: `c` has no type: write one after it with `AS`, such as `AS LONG`",
                "8:11: error: `n` has no type: write one after it with `AS`, such as `AS LONG`",
                "9:12: error: `k` has no type: write one after it with `AS`, such as `AS LONG`",
            ],
        ),
        (
            "DEFINT A-Z\n_DEFINE B AS LONG\nPRINT F(1); G&\nFUNCTION F (n AS LONG)\n    F = n\nEND FUNCTION\n\
             FUNCTION G&\n    G = 2\nEND FUNCTION\n",
            &[
                "1:1: error: `DEFINT` gives a type by the first letter: write each declaration's type with `AS` instead",
                "2:1: error: `_DEFINE` gives a type by the first letter: write each declaration's type with `AS` instead",
                "4:10: error: the FUNCTION `F` has no type: write `RETURNS` and the type of its result at the end of \
                 the line",
            ],
        ),
        // Jumps into a block: a loop, the other part of an `IF`, a `CASE`, in a procedure.
        (
            "DIM i AS LONG\nIF i = 0 THEN GOTO inside\nFOR i = 1 TO 3\ninside:\nNEXT\nIF i = 0 THEN\n    GOTO other\n\
             ELSE\n    other:\nEND IF\nON i GOTO a, b\nSELECT CASE i\n    CASE 1\n        a:\nEND SELECT\nb:\n\
             IF i = 5 THEN 10\nDO\n10 PRINT i\nLOOP UNTIL i > 0\nShow()\nSUB Show\n    GOTO in\n    WHILE 1 = 0\n\
             \x20       in:\n    WEND\nEND SUB\n",
            &[
                "2:20: error: `GOTO inside` jumps into the `FOR` on line 3: a jump may only leave a block",
                "7:10: error: `GOTO other` jumps into the `ELSE` on line 8: a jump may only leave a block",
                "11:11: error: `GOTO a` jumps into the `CASE` on line 13: a jump may only leave a block",
                "17:15: error: `GOTO 10` jumps into the `DO` on line 18: a jump may only leave a block",
                "23:10: error: `GOTO in` jumps into the `WHILE` on line 24: a jump may only leave a block",
            ],
        ),
        // The label of a `RUN` stands in no block at all.
        (
            "DIM i AS LONG\nDO\nagain:\n    RUN again\nLOOP UNTIL i > 0\nRUN fine\nEND\nfine:\n",
            &[
                "4:9: error: `RUN again` jumps into the `DO` on line 2: the label of a `RUN` stands outside every \
                 block",
            ],
        ),
        // `ON ERROR` and `RESUME`, each form, also in a block and in a procedure: one error for each line.
        (
            "ON ERROR GOTO handler\nON ERROR GOTO _NEWHANDLER handler\nON ERROR GOTO _LASTHANDLER\n\
             ON ERROR GOTO 0\nDO\n    again:\n    ERROR 53\nLOOP UNTIL Tried = 1\nEND\nhandler:\nRESUME\n\
             RESUME NEXT\nRESUME again\nFUNCTION Tried&\n    ON ERROR GOTO handler\n    RESUME NEXT\n    Tried = 1\n\
             END FUNCTION\n",
            &[
                "1:1: error: `ON ERROR` sends the errors of the whole program to one handler: put the statements that \
                 may fail in a `TRY` block",
                "2:1: error: `ON ERROR` sends the errors of the whole program to one handler: put the statements that \
                 may fail in a `TRY` block",
                "3:1: error: `ON ERROR` sends the errors of the whole program to one handler: put the statements that \
                 may fail in a `TRY` block",
                "4:1: error: `ON ERROR` sends the errors of the whole program to one handler: put the statements that \
                 may fail in a `TRY` block",
                "11:1: error: `RESUME` ends a handler of `ON ERROR`: use a `TRY` block, whose `CATCH` part goes on \
                 after `END TRY`",
                "12:1: error: `RESUME` ends a handler of `ON ERROR`: use a `TRY` block, whose `CATCH` part goes on \
                 after `END TRY`",
                "13:1: error: `RESUME` ends a handler of `ON ERROR`: use a `TRY` block, whose `CATCH` part goes on \
                 after `END TRY`",
                "15:5: error: `ON ERROR` sends the errors of the whole program to one handler: put the statements that \
                 may fail in a `TRY` block",
                "16:5: error: `RESUME` ends a handler of `ON ERROR`: use a `TRY` block, whose `CATCH` part goes on \
                 after `END TRY`",
            ],
        ),
        (
            "DECLARE SUB Show ()\nDECLARE FUNCTION F& ()\nPRINT F\nFUNCTION F&\n    F = 1\nEND FUNCTION\n",
            &[
                "1:1: error: `DECLARE SUB` is not needed: a SUB or FUNCTION is known in the whole program, so leave the \
                 line out",
                "2:1: error: `DECLARE FUNCTION` is not needed: a SUB or FUNCTION is known in the whole program, so \
                 leave the line out",
            ],
        ),
        (
            "Show()\nPRINT F\nSUB Show\nEND FUNCTION\nFUNCTION F&\n    F = 1\nEND SUB\n",
            &[
                "4:1: error: `END FUNCTION` closes a SUB: write `END SUB`",
                "7:1: error: `END SUB` closes a FUNCTION: write `END FUNCTION`",
            ],
        ),
        (
            "Show()\nPRINT Show\nSUB Show\nEND SUB\nFUNCTION Show&\n    Show = 1\nEND FUNCTION\n",
            &["5:10: error: `Show&` is the name of the SUB on line 3 already: a SUB and a FUNCTION cannot share one"],
        ),
        (
            "ON TIMER(1) Tick 3\nON KEY(1) Tick(3)\nSUB Tick (k AS LONG)\n    PRINT k\nEND SUB\n",
            &["1:18: error: the argument of a call stands in parentheses: write `Tick(3)`"],
        ),
    ];
    for (program, errors) in cases {
        write(&p, program);
        let (_, out) = check(d.path(), &["--edition", "next"]);
        for e in *errors {
            assert!(
                out.contains(&format!("p.bas:{e} (the edition `next`)\n")),
                "{e}\n{program}{out}"
            );
        }
        assert_eq!(out.matches(": error: ").count(), errors.len(), "{program}{out}");
        let (_, out) = check(d.path(), &["--edition", "qb64pe"]);
        assert!(!out.contains("(the edition `next`)"), "{program}{out}");
    }
    // Two SUBs of one name keep the error of every edition.
    write(&p, "Show()\nSUB Show\nEND SUB\nSUB Show\nEND SUB\n");
    let (_, out) = check(d.path(), &["--edition", "next"]);
    assert!(out.contains("p.bas:4:5: error: name already in use: `Show`"), "{out}");
    // The forms that stay: jumps out of blocks and back inside one, a guarded name, a name that only the branch not
    // taken evaluates, `WASM`, a text compared with, and QB64pe's own file of `$COLOR`.
    write(
        &p,
        "$COLOR:32\n$LET MODE = FAST\n$IF A = DEFINED THEN\n$IF A > 3 THEN\n$END IF\n$ELSEIF WASM OR MODE = SLOW THEN\n\
         $ELSEIF _CONSOLE_ = 0 THEN\n$ELSEIF B THEN\n$END IF\n\
         DIM i AS LONG, j AS LONG\nFOR i = 1 TO 3\n    FOR j = 1 TO 3\n        IF j = 2 THEN GOTO nexti\n\
         \x20       IF i = 3 THEN GOTO done\n    NEXT\n    nexti:\nNEXT\ndone:\nCOLOR Red\nShow(2)\n\
         SUB Show (n AS LONG)\n    SHARED i AS LONG\n    again:\n    IF n > 0 THEN\n        n = n - 1\n\
         \x20       GOTO again\n    END IF\n    PRINT i\nEND SUB\n",
    );
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(0), "{out}");
}

/// Rule `array.whole.3` of the specification: in `next` a whole array is an argument and no value. The edition turns the fix
/// `whole-array-value` on, which the frontend tests run without.
#[test]
fn a_whole_array_is_no_value_in_next() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("p.bas"),
        "DIM a(3) AS LONG, b(3) AS LONG, n AS LONG\nShow(a())\nn = a() + 1\nPRINT a()\n\
         IF a() = b() THEN PRINT \"same\"\nn = a()\nPRINT Whole(1)\nSUB Show (x() AS LONG)\n    PRINT x(1)\nEND SUB\n\
         FUNCTION Whole (k AS LONG) RETURNS LONG\n    DIM own(2) AS LONG\n    RETURN own()\nEND FUNCTION\n",
    );
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(1), "{out}");
    let at: Vec<&str> = out
        .lines()
        .filter_map(|l| l.strip_prefix("p.bas:")?.split_once(": error: "))
        .map(|(place, message)| {
            assert!(message.contains("whole array"), "{out}");
            place
        })
        .collect();
    assert_eq!(at, ["3:5", "4:7", "5:4", "6:5", "13:12"], "{out}");
}

/// The forms that `next` allows and QB64pe refuses (spec `compiler/editions`, "Forms only the next edition allows";
/// Q16, Q19, Q20, Q22 and Q31 of the specification; user, 2026-12-18): each program compiles in `next`, and in the
/// edition `qb64pe` gives the error shown. What they store is in `verification\v93_c1`, `v93_d1`, `v95_d1` and
/// `v96_f1`.
#[test]
fn next_allows_more_forms() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("p.bas");
    let cases: &[(&str, &str)] = &[
        // Q31: a parameter's `TYPE` below its procedure.
        (
            "Show()\nSUB Show\n    DIM q AS Pt\n    Place(q)\nEND SUB\nSUB Place (q AS Pt)\nEND SUB\nTYPE Pt\n    x AS LONG\nEND TYPE\n",
            "6:12: error: the `TYPE PT` of a parameter must be defined above its SUB or FUNCTION",
        ),
        // Q20: `_ANDALSO`, `_ORELSE` and `_NEGATE` in a `CONST`, and a type after the name.
        (
            "CONST a = 1 _ANDALSO 2, b = 0 _ORELSE 0\nPRINT a; b\n",
            "1:13: error: not supported yet: `_ANDALSO` and `_ORELSE` in a `CONST`",
        ),
        (
            "CONST c = _NEGATE 0\nPRINT c\n",
            "1:11: error: not supported yet: operator `_NEGATE` in a `CONST`",
        ),
        (
            "CONST n AS LONG = 3\nPRINT n\n",
            "1:9: error: not supported yet: word `AS` (expected `=`)",
        ),
        // Q16: `STATIC` with a value.
        (
            "Count()\nSUB Count\n    STATIC n AS LONG = 5\n    PRINT n\nEND SUB\n",
            "3:22: error: not supported yet: operator `=`",
        ),
        // Q19: an enum's value in braces.
        (
            "ENUM Hue\n    Red\nEND ENUM\nDIM h AS Hue\nPRINT $\"{h}\"\n",
            "1:1: error",
        ),
        // Q22: an element and an item as the first target.
        (
            "DIM a(2) AS LONG, r AS LONG\na(1), r = Two()\nPRINT a(1); r\n\
             FUNCTION Two RETURNS (x AS LONG, y AS LONG)\n    RETURN 1, 2\nEND FUNCTION\n",
            "2:1: error",
        ),
    ];
    for (program, qb64pe_error) in cases {
        write(&p, program);
        let (code, out) = check(d.path(), &["--edition", "next"]);
        assert_eq!(code, Some(0), "{program}{out}");
        let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
        assert_eq!(code, Some(1), "{program}{out}");
        assert!(
            out.contains(&format!("p.bas:{qb64pe_error}")),
            "{qb64pe_error}\n{program}{out}"
        );
    }
    // The errors of the new forms in `next`, all of them and no others.
    write(
        &p,
        "ENUM Hue\n    Red\nEND ENUM\nCONST a& AS LONG = 1\nCONST b AS Hue = Hue.Red\nCONST c AS INTEGER = 40000\n\
         CONST d AS LONG = Hue.Red\nGo()\nSUB Go\n    DIM v AS LONG\n    STATIC s1 AS LONG = v\n\
         \x20   STATIC s2 AS INTEGER = 40000\n    STATIC s3(2) AS LONG = 0\n    STATIC s4 AS Pt = 0\n\
         \x20   STATIC s5 AS Hue = 0\n    STATIC s6 AS LONG = 1\n    STATIC s6 AS LONG = 2\n    PRINT v; s6\nEND SUB\n\
         TYPE Pt\n    x AS LONG\nEND TYPE\n",
    );
    let (_, out) = check(d.path(), &["--edition", "next"]);
    let errors = [
        "4:10: error: `a&` has a type suffix, so it takes no `AS`",
        "5:9: error: a constant of an enum takes its type from the member: leave out `AS`",
        "6:22: error: `40000` does not fit an `INTEGER`, which holds -32768 to 32767; `AS _UNSIGNED INTEGER` holds it (the edition `next`)",
        "7:9: error: a constant of an enum takes no `AS`: `CONST name = Hue.Red`",
        "11:25: error: `v` is a variable, not a constant",
        "12:28: error: `40000` does not fit an `INTEGER`, which holds -32768 to 32767; `AS _UNSIGNED INTEGER` holds it (the edition `next`)",
        "13:26: error: the array `s3` cannot be given a value in its `STATIC`: assign its elements below",
        "14:23: error: a `STATIC` variable of the type `PT` takes no value: assign it in the procedure",
        "15:24: error: the first value of a `STATIC` enum variable is one of its members",
        "17:12: error: name already in use: `s6`",
    ];
    for e in errors {
        assert!(out.contains(&format!("p.bas:{e}\n")), "{e}\n{out}");
    }
    assert_eq!(out.matches(": error: ").count(), errors.len(), "{out}");
}

/// `cities.Clear: armies.Clear` is a label and a statement, so the first list is not cleared. The error in `next`, and
/// the warning elsewhere, say so (user, 2026-12-18).
#[test]
fn a_list_operation_read_as_a_label() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("p.bas"),
        "$EXTENSIONS:QB64RUST\nTYPE City\n    roads AS LIST OF LONG\nEND TYPE\n\
         DIM a AS LIST OF LONG, m AS MAP OF LONG TO LONG, c AS City, n AS LONG\n\
         a.Clear: m.Clear\nm.Clear: a.Clear\nc.roads.Clear: a.Clear\nn.Clear: a.Clear\na.Other: a.Clear\nPRINT n\n",
    );
    let says = |name: &str| {
        format!(
            "`{name}:` at the start of a line is a label, which is never used: write `{name}` on a line of its own, \
             without the `:`"
        )
    };
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(1), "{out}");
    let (_, warned) = check(d.path(), &["-w"]);
    for (line, name) in [(6, "a.Clear"), (7, "m.Clear"), (8, "c.roads.Clear")] {
        let text = says(name);
        assert!(out.contains(&format!("p.bas:{line}:1: error: {text}")), "{out}");
        assert!(warned.contains(&format!("p.bas:{line}:1: warning: {text}")), "{warned}");
    }
    for (line, name) in [(9, "n.Clear"), (10, "a.Other")] {
        assert!(
            out.contains(&format!("p.bas:{line}:1: error: label `{name}` is never used")),
            "{out}"
        );
    }
}

/// Every program of the guide, cookbook and tutorial, compiles in a project of the edition `next` (design D9 of
/// `edition-next`), with the extension `CALLPARENS` turned off: they are QB64pe programs, whose calls have no
/// parentheses, until they are rewritten for `next` (design 10 of `call-parens`; user, 2026-12-08). Each is copied
/// to a folder whose `qb64rust.toml` says so; none reads another file at compile time.
#[test]
fn guide_programs_compile_in_the_next_edition() {
    let guide = support::repo().join("tests").join("guide");
    let mut programs: Vec<_> = ["recipes", "tutorial"]
        .iter()
        .flat_map(|dir| std::fs::read_dir(guide.join(dir)).unwrap())
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "bas"))
        .collect();
    programs.sort();
    assert!(programs.len() > 30, "{programs:?}");
    let d = tempfile::tempdir().unwrap();
    let settings = "[project]\nedition = \"next\"\n[extensions]\ncallparens = false\n";
    write(&d.path().join("qb64rust.toml"), settings);
    let failed: Vec<String> = programs
        .iter()
        .filter_map(|p| {
            let name = p.file_name().unwrap().to_str().unwrap();
            std::fs::copy(p, d.path().join(name)).unwrap();
            let o = qb64rust(d.path(), &["--dump", "ir", name]);
            (!o.status.success()).then(|| format!("{name}:\n{}", text(&o)))
        })
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
    // The line that turns `CALLPARENS` off is what lets them compile: without it a call with no parentheses is
    // refused.
    write(&d.path().join("qb64rust.toml"), "[project]\nedition = \"next\"\n");
    let o = qb64rust(d.path(), &["--dump", "ir", "c08-sub.bas"]);
    assert!(!o.status.success());
    assert!(
        text(&o).contains("a call takes its arguments in parentheses"),
        "{}",
        text(&o)
    );
}

/// Every program of the guide's topic guides compiles in the edition `next` (design 7 of `guide-topics`), as the
/// step `guide-topics` builds it: `--edition next --no-settings`, calls with parentheses and all. Each is copied to
/// a folder of its own with the contents of its `.files` folder, as the runner copies them, so that the modules it
/// imports are found. A program that does not run (`.norun`, such as a sound) is compiled too.
#[test]
fn guide_topic_programs_compile_in_the_next_edition() {
    let topics = support::repo().join("tests").join("guide").join("topics");
    let Ok(entries) = std::fs::read_dir(&topics) else {
        return;
    };
    let mut programs: Vec<_> = entries
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "bas"))
        .collect();
    programs.sort();
    let failed: Vec<String> = programs
        .iter()
        .filter_map(|p| {
            let d = tempfile::tempdir().unwrap();
            let name = p.file_name().unwrap().to_str().unwrap();
            std::fs::copy(p, d.path().join(name)).unwrap();
            let files = p.with_extension("files");
            if files.is_dir() {
                copy_tree(&files, d.path());
            }
            let o = qb64rust(d.path(), &["--edition", "next", "--no-settings", "--dump", "ir", name]);
            (!o.status.success()).then(|| format!("{name}:\n{}", text(&o)))
        })
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Copies the tree `from` into `to`.
fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let p = e.unwrap().path();
        let dest = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_tree(&p, &dest);
        } else {
            std::fs::copy(&p, &dest).unwrap();
        }
    }
}

/// "What the next edition turns on", "UTF-8 strings", and "Settings go over the edition", "The next edition with
/// code page 437 strings" (OpenSpec change `utf8-input`, design D6). The lint `chr-above-127`, which only a UTF-8
/// program gets, shows which strings the program has: in a `next` project, with `--edition next` and no settings
/// file, and not with `strings = "cp437"` or `$STRINGS:CP437`.
#[test]
fn the_next_edition_has_utf8_strings() {
    let d = tempfile::tempdir().unwrap();
    let lint = "warning: `CHR$(196)`";
    let warns = |args: &[&str]| {
        let mut all = vec!["-w", "-z"];
        all.extend_from_slice(args);
        all.push("p.bas");
        let o = qb64rust(d.path(), &all);
        assert_eq!(o.status.code(), Some(0), "{}", text(&o));
        text(&o).contains(lint)
    };
    write(&d.path().join("p.bas"), "PRINT CHR$(196)\n");
    assert!(!warns(&[]));
    assert!(warns(&["--edition", "next"]));
    write(&d.path().join("qb64rust.toml"), "[project]\nedition = \"next\"\n");
    assert!(warns(&[]));
    write(
        &d.path().join("qb64rust.toml"),
        "[project]\nedition = \"next\"\nstrings = \"cp437\"\n",
    );
    assert!(!warns(&[]));
    write(&d.path().join("qb64rust.toml"), "[project]\nedition = \"next\"\n");
    write(&d.path().join("p.bas"), "$STRINGS:CP437\nPRINT CHR$(196)\n");
    assert!(!warns(&[]));
}

/// "Listing the editions": two lines, `next` first; with another argument it is a usage error.
#[test]
fn editions_list() {
    let d = tempfile::tempdir().unwrap();
    let o = qb64rust(d.path(), &["--list-editions"]);
    assert_eq!(o.status.code(), Some(0));
    let out = text(&o);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    assert!(lines[0].starts_with("next "), "{out}");
    for word in ["fix", "QB64RUST", "UTF-8 source", "UTF-8 strings", "OPTION _EXPLICIT"] {
        assert!(lines[0].contains(word), "{word}: {out}");
    }
    assert!(lines[1].starts_with("qb64pe "), "{out}");
    let o = qb64rust(d.path(), &["--list-editions", "p.bas"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(text(&o).contains("usage: qb64rust"));
    assert!(text(&qb64rust(d.path(), &["--help"])).contains("--list-editions"));
}
