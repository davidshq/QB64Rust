//! `TRY` blocks and `ERROR` with a message (OpenSpec change `try-catch`; specs `language/try-blocks` and
//! `language/error-handling`): what the built programs print. One program holds several scenarios, so that few
//! builds are made. The compile errors are in `tests\frontend\try_catch_*.bas`.

use crate::support::{PROGRAM_LIMIT, qb64rust, run, unattended};
use std::path::{Path, PathBuf};
use std::process::Command;

fn scratch(name: &str) -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix(&format!("qb64rust-try-{name}-"))
        .tempdir()
        .unwrap()
}

#[expect(clippy::disallowed_methods, reason = "the compiler's and the program's own messages")]
fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

/// Builds `program` as `p.bas` in `d` with `args`; its executable.
fn build(d: &Path, program: &str, args: &[&str]) -> PathBuf {
    std::fs::write(d.join("p.bas"), program).unwrap();
    let exe = d.join(format!("p{}", std::env::consts::EXE_SUFFIX));
    let mut all = vec!["-q", "-x", "p.bas", "-o", exe.to_str().unwrap()];
    all.extend_from_slice(args);
    let o = qb64rust(d, &all);
    assert!(o.status.success(), "{}", text(&o.stdout));
    exe
}

/// Runs `exe` in `d`: its output, its report on stderr and its exit code.
fn ran(d: &Path, exe: &Path) -> (String, String, Option<i32>) {
    let o = run(
        unattended(exe).current_dir(d).env("QB64PE_NOPROMPT", "y"),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    (text(&o.stdout), text(&o.stderr), o.status.code())
}

/// Builds and runs a program of `next`, which prints `expected` and ends well.
fn prints(name: &str, program: &str, expected: &str) {
    let d = scratch(name);
    let exe = build(
        d.path(),
        &format!("$EXTENSIONS:QB64RUST\n$CONSOLE:ONLY\n{program}"),
        &[],
    );
    let (out, err, code) = ran(d.path(), &exe);
    assert_eq!((out.as_str(), err.as_str(), code), (expected, "", Some(0)));
}

/// Builds and runs a program of `next`, which prints `expected` and ends with the error `message` at `line`.
fn ends(name: &str, program: &str, expected: &str, line: u32, message: &str) {
    let d = scratch(name);
    let exe = build(
        d.path(),
        &format!("$EXTENSIONS:QB64RUST\n$CONSOLE:ONLY\n{program}"),
        &[],
    );
    let (out, err, code) = ran(d.path(), &exe);
    let report = format!("\nRuntime error: Line: {line} (in main module)\n{message}\n");
    assert_eq!((out.as_str(), err.as_str(), code), (expected, report.as_str(), Some(1)));
}

/// "The TRY block", "Which part of a TRY block runs" and "Which errors CATCH takes".
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn the_part_that_runs_and_the_errors_taken() {
    prints(
        "parts",
        r#"DIM i AS LONG
TRY
    PRINT "a"
CATCH
    PRINT "b"
END TRY
PRINT "c"
TRY
    OPEN "nofile.txt" FOR INPUT AS #1
    PRINT "opened"
CATCH
    PRINT ERR; _ERRORLINE; _ERRORMESSAGE$
END TRY
TRY
    ERROR 100
CATCH
    PRINT ERR
END TRY
OPEN "one.txt" FOR OUTPUT AS #1: CLOSE
OPEN "three.txt" FOR OUTPUT AS #1: CLOSE
DIM names(1 TO 3) AS STRING
names(1) = "one.txt": names(2) = "two.txt": names(3) = "three.txt"
FOR i = 1 TO 3
    TRY
        OPEN names(i) FOR INPUT AS #1
        PRINT "opened "; names(i)
        CLOSE
    CATCH
        PRINT "missing "; names(i)
    END TRY
NEXT
ON ERROR GOTO handler
FOR i = 1 TO 4
    TRY
        ERROR VAL(MID$("001049091255", i * 3 - 2, 3))
        PRINT "resumed"
    CATCH
        PRINT "caught"; ERR
    END TRY
NEXT
SYSTEM
handler:
PRINT "handler"; ERR
RESUME NEXT
"#,
        "a\nc\n 53  11 File not found\n 100 \nopened one.txt\nmissing two.txt\nopened three.txt\n\
         caught 1 \ncaught 49 \ncaught 91 \ncaught 255 \n",
    );
}

/// "Which errors CATCH takes", "A bad subscript" and "After a bug the program goes on": each kind of bug in a block of
/// its own, one that rises through calls, and a loop that logs a bug and takes the next request. What the failing
/// statement would have stored is unchanged, and the array, the list and the file work afterward.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_block_takes_bugs() {
    prints(
        "bugs",
        r#"TYPE Node
    v AS LONG
END TYPE
ENUM Side
    None
    Union
END ENUM
DIM a(1 TO 3) AS LONG, i AS LONG, zero AS LONG, x AS LONG, s AS STRING, d AS DOUBLE, who AS Side
DIM l AS LIST OF LONG, m AS MAP OF STRING TO LONG, small AS INTEGER, big AS LONG, bad AS STRING
i = 9: x = 7: s = "old": big = 100000: bad = "Unoin"
TRY: a(i) = 1: CATCH: PRINT "store"; ERR: END TRY
TRY: x = a(i): CATCH: PRINT "read"; ERR; x: END TRY
TRY: x = 5 \ zero: CATCH: PRINT "divide"; ERR; x: END TRY
TRY: x = 5 MOD zero: CATCH: PRINT "mod"; ERR; x: END TRY
TRY: s = CHR$(300): CATCH: PRINT "chr"; ERR; s: END TRY
TRY: x = ASC(""): CATCH: PRINT "asc"; ERR; x: END TRY
TRY: d = SQR(-1): CATCH: PRINT "sqr"; ERR; d: END TRY
TRY: small = CINT(big): CATCH: PRINT "cint"; ERR; small: END TRY
TRY: x = l[4]: CATCH: PRINT "list"; ERR; x: END TRY
TRY: x = m["none"]: CATCH: PRINT "map"; ERR; x: END TRY
TRY: who = Side(bad): CATCH: PRINT "enum"; ERR; who: END TRY
TRY: PRINT USING "no field"; 5: CATCH: PRINT: PRINT "using"; ERR: END TRY
TRY: READ x: READ x: CATCH: PRINT "data"; ERR; x: END TRY
TRY: Outer: CATCH: PRINT "rises"; ERR; _ERRORLINE; _ERRORMESSAGE$: END TRY
FOR i = 1 TO 5
    TRY
        Answer(i)
    CATCH
        PRINT "log"; i; ERR
    END TRY
NEXT
a(3) = 30: l.Add(5): m["one"] = 1
PRINT a(3); l[0]; m["one"]; ERR
SYSTEM
DATA 12
SUB Outer
    Inner(9)
    PRINT "not here"
END SUB
SUB Inner (n AS LONG)
    DIM b(3) AS LONG
    b(n) = 1
    PRINT "nor here"
END SUB
SUB Answer (n AS LONG)
    DIM parts(1 TO 3) AS LONG
    OPEN "answers.txt" FOR APPEND AS #1
    CLOSE #1
    parts(n) = n
    PRINT "answered"; n
END SUB
"#,
        "store 9 \nread 9  7 \ndivide 11  7 \nmod 11  7 \nchr 5 old\nasc 5  7 \nsqr 5  0 \ncint 6  0 \nlist 9  7 \n\
         map 9  7 \nenum 5 None\nno field\nusing 5 \ndata 4  0 \nrises 9  44 Subscript out of range\n\
         answered 1 \nanswered 2 \nanswered 3 \nlog 4  9 \nlog 5  9 \n 30  5  1  0 \n",
    );
}

/// "Which errors CATCH takes", "A failed _ASSERT"; "An error rises to the nearest TRY", "No TRY anywhere".
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn errors_that_no_block_takes() {
    ends(
        "assert",
        "$ASSERTS\nTRY\n    _ASSERT 1 = 2\nCATCH\n    PRINT \"caught\"\nEND TRY\n",
        "",
        5,
        "_ASSERT failed",
    );
    ends(
        "no-try",
        "TRY\n    PRINT \"a\"\nCATCH\nEND TRY\nReads\nPRINT \"after\"\nSUB Reads\n    \
         OPEN \"nofile.txt\" FOR INPUT AS #1\nEND SUB\n",
        "a\n",
        10,
        "File not found",
    );
}

/// Rule `error.trap.6` of the specification: out of stack space, and an array larger than memory, end a program of `next`
/// from inside a `TRY` part, and neither its `CATCH` nor its `FINALLY` part runs.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn errors_that_end_the_program_inside_a_block() {
    let d = scratch("critical");
    let program = "$CONSOLE:ONLY\nDIM a() AS _INTEGER64, big AS LONG = 2147483647\nPRINT \"start\"\nTRY\n    \
                   IF COMMAND$ = \"stack\" THEN Forever(1)\n    REDIM a(big, big)\n    PRINT \"after\"\nCATCH\n    \
                   PRINT \"caught\"; ERR\nFINALLY\n    PRINT \"finally\"\nEND TRY\nPRINT \"end\"\nSYSTEM\n\
                   SUB Forever (n AS LONG)\n    Forever(n + 1)\n    PRINT n\nEND SUB\n";
    let exe = build(d.path(), program, &["--edition", "next"]);
    for (arg, message) in [("stack", "Out of stack space"), ("memory", "Out of memory")] {
        let (out, err, code) = ran_as(d.path(), &exe, arg, "y");
        assert_eq!(out, "start\n", "{arg}: {err}");
        assert!(err.contains(message), "{arg}: {err}");
        assert_eq!(code, Some(1), "{arg}: {err}");
    }
}

/// "An error rises to the nearest TRY": two calls deep, out of an expression, and beside `ON ERROR`.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn an_error_rises_through_calls() {
    prints(
        "rises",
        r#"ON ERROR GOTO handler
TRY
    Outer
    PRINT "after Outer"
CATCH
    PRINT "caught"; ERR; _ERRORLINE
END TRY
TRY
    PRINT "a"; Size("nofile.txt"); "b"
CATCH
    PRINT
    PRINT "caught"; ERR
END TRY
SYSTEM
handler:
PRINT "handler"; ERR
RESUME NEXT
SUB Outer
    Inner
    PRINT "after Inner"
END SUB
SUB Inner
    OPEN "nofile.txt" FOR INPUT AS #1
    PRINT "after OPEN"
END SUB
FUNCTION Size (f AS STRING) RETURNS LONG
    OPEN f FOR INPUT AS #1
    RETURN LOF(1)
END FUNCTION
"#,
        "caught 53  25 \na\ncaught 53 \n",
    );
}

/// "An error in the CATCH part", and "ERR in a CATCH part" of `language/error-handling`.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn an_error_in_the_catch_part() {
    prints(
        "catch-part",
        r#"TRY
    TRY
        ERROR 100, "from inside"
    CATCH
        PRINT "inner"; ERR
        ERROR ERR, _ERRORMESSAGE$
        PRINT "not here"
    END TRY
    PRINT "nor here"
CATCH
    PRINT "outer"; ERR; _ERRORMESSAGE$
END TRY
TRY
    ERROR 53
CATCH
    Handles
    PRINT ERR
END TRY
PRINT ERR
ON ERROR GOTO handler
TRY
    ERROR 53
CATCH
    ERROR 5
    PRINT "after a handler"; ERR
END TRY
SYSTEM
handler:
RESUME NEXT
SUB Handles
    TRY
        ERROR 100
    CATCH
        PRINT "its own"; ERR
    END TRY
END SUB
"#,
        "inner 100 \nouter 100 from inside\nits own 100 \n 53 \n 0 \nafter a handler 0 \n",
    );
    ends(
        "not-protected",
        "TRY\n    ERROR 60\nCATCH\n    PRINT ERR\n    ERROR 100\nEND TRY\n",
        " 60 \n",
        7,
        "Unprintable error",
    );
}

/// "Leaving a TRY block": by `RETURN`, `EXIT FOR`, `_CONTINUE`, `EXIT SUB` and `GOTO`, from either part. After each
/// the block takes no error: `ERROR 100` reaches the handler, and `ERR` is 0 again.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn leaving_a_block() {
    prints(
        "leaving",
        r#"DIM i AS LONG
ON ERROR GOTO handler
PRINT Five
ERROR 100
FOR i = 1 TO 3
    TRY
        IF i = 2 THEN EXIT FOR
        ERROR 60
    CATCH
        PRINT "caught"; ERR; i
    END TRY
NEXT
ERROR 101
FOR i = 1 TO 2
    TRY
        ERROR 60 + i
    CATCH
        IF i = 1 THEN _CONTINUE
        PRINT "caught"; ERR; i
    END TRY
    PRINT "after"; ERR
NEXT
Fails
PRINT "ERR"; ERR
ERROR 102
TRY
    GOTO outside
CATCH
    PRINT "not here"
END TRY
outside:
ERROR 103
FOR i = 1 TO 3
    TRY
        TRY
            ERROR 60
        CATCH
            ON i GOTO first, second
            PRINT "neither"; ERR
        END TRY
        PRINT "past"; ERR
    CATCH
        PRINT "not here"
    END TRY
    GOTO again
    first:
    PRINT "first"; ERR
    ERROR 104
    GOTO again
    second:
    PRINT "second"; ERR
    ERROR 105
    again:
NEXT
SYSTEM
handler:
PRINT "handler"; ERR
RESUME NEXT
FUNCTION Five () RETURNS LONG
    TRY
        RETURN 5
    CATCH
    END TRY
    RETURN 6
END FUNCTION
SUB Fails
    TRY
        ERROR 77
    CATCH
        PRINT "in Fails"; ERR
        EXIT SUB
    END TRY
    PRINT "not here"
END SUB
"#,
        " 5 \nhandler 100 \ncaught 60  1 \nhandler 101 \ncaught 62  2 \nafter 0 \nin Fails 77 \nERR 0 \n\
         handler 102 \nhandler 103 \nfirst 0 \nhandler 104 \nsecond 0 \nhandler 105 \nneither 60 \npast 0 \n",
    );
}

/// "Leaving a TRY block", "EXIT CASE": from either part, beside an `EXIT CASE` before the block, over a `SELECT`
/// further down in the block or after it, and `EXIT SELECT`. After each the block takes no error.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn leaving_a_block_by_exit_case() {
    prints(
        "exit-case",
        r#"DIM x AS LONG
ON ERROR GOTO handler
FOR x = 1 TO 4
    SELECT CASE x
        CASE 1
            TRY
                IF x = 1 THEN EXIT CASE
                PRINT "not here"
            CATCH
            END TRY
            PRINT "not here"
        CASE 2
            TRY
                ERROR 60
            CATCH
                IF ERR = 60 THEN EXIT CASE
            END TRY
            PRINT "not here"
        CASE 3
            IF x = 9 THEN EXIT CASE
            TRY
                IF x = 3 THEN EXIT CASE
                SELECT CASE x
                    CASE 3: PRINT "not here"
                END SELECT
                PRINT "not here"
            CATCH
            END TRY
            PRINT "not here"
        CASE 4
            TRY
                IF x = 4 THEN EXIT SELECT
            CATCH
            END TRY
            PRINT "not here"
    END SELECT
    PRINT "after"; x; ERR
    ERROR 100
NEXT
SELECT EVERYCASE 1
    CASE 1
        TRY
            IF x > 0 THEN EXIT CASE
        CATCH
        END TRY
        PRINT "not here"
    CASE 1
        PRINT "the next CASE"
END SELECT
FOR x = 1 TO 2
    SELECT CASE x
        CASE 1
            TRY
                IF x = 1 THEN EXIT CASE
            CATCH
            END TRY
            IF x = 9 THEN EXIT CASE
            SELECT CASE x
                CASE 1: PRINT "not here"
            END SELECT
            PRINT "not here"
        CASE 2
            TRY
                ERROR 60
            CATCH
                EXIT CASE
            END TRY
            SELECT CASE x
                CASE 2: PRINT "not here"
            END SELECT
            PRINT "not here"
    END SELECT
    PRINT "past"; x; ERR
NEXT
SYSTEM
handler:
PRINT "handler"; ERR
RESUME NEXT
"#,
        "after 1  0 \nhandler 100 \nafter 2  0 \nhandler 100 \nafter 3  0 \nhandler 100 \nafter 4  0 \n\
         handler 100 \nthe next CASE\npast 1  0 \npast 2  0 \n",
    );
}

/// "An error in a block's header": the FUNCTION fails in every kind of header, and no statement of the block runs.
/// The body of `DO … LOOP UNTIL` has run once before its header does.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn an_error_in_a_header() {
    let headers = [
        "IF Size > 0 THEN PRINT \"big\" ELSE PRINT \"small\"",
        "IF i = 99 THEN\nPRINT \"no\"\nELSEIF Size > 0 THEN\nPRINT \"big\"\nELSE\nPRINT \"small\"\nEND IF",
        "SELECT CASE Size\nCASE 0: PRINT \"zero\"\nCASE ELSE: PRINT \"else\"\nEND SELECT",
        "SELECT CASE 0\nCASE Size: PRINT \"zero\"\nCASE ELSE: PRINT \"else\"\nEND SELECT",
        "SELECT CASE 0\nCASE 1 TO Size: PRINT \"zero\"\nCASE IS > Size: PRINT \"over\"\nCASE ELSE: PRINT \"else\"\nEND SELECT",
        "FOR i = Size TO 1: PRINT \"body\": NEXT",
        "FOR i = 0 TO Size: PRINT \"body\": NEXT",
        "FOR i = 0 TO 1 STEP Size + 1: PRINT \"body\": NEXT",
        "WHILE Size = 0: PRINT \"body\": WEND",
        "DO WHILE Size = 0: PRINT \"body\": LOOP",
        "DO UNTIL Size = 1: PRINT \"body\": LOOP",
        "DO: PRINT \"once\": LOOP UNTIL Size = 0",
        "DO: PRINT \"once\": LOOP WHILE Size = 0",
    ];
    let mut program = "DIM i AS LONG\n".to_owned();
    let mut expected = String::new();
    for (n, h) in headers.iter().enumerate() {
        program.push_str(&format!("TRY\n{h}\nCATCH\nPRINT {n}; ERR\nEND TRY\n"));
        let once = if h.contains("once") { "once\n" } else { "" };
        expected.push_str(&format!("{once} {n}  53 \n"));
    }
    program.push_str(
        "SYSTEM\nFUNCTION Size () RETURNS LONG\nOPEN \"nofile.txt\" FOR INPUT AS #1\nRETURN 1\nEND FUNCTION\n",
    );
    prints("headers", &program, &expected);
}

/// "A failing statement stores nothing": a number, a string from a FUNCTION, several targets, and what a procedure
/// changed before it failed.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_failing_statement_stores_nothing() {
    prints(
        "stores",
        r#"DIM x AS LONG, ok AS LONG, text AS STRING
ON ERROR GOTO handler
x = 7
x = ASC("")
PRINT x
ok = 3: text = "old"
TRY
    text = ReadAll("nofile.txt")
CATCH
    PRINT text
END TRY
TRY
    ok, text = Load("nofile.txt")
CATCH
    PRINT ok; text
END TRY
TRY
    x = Changes(BYREF ok)
CATCH
    PRINT x; ok
END TRY
SYSTEM
handler:
RESUME NEXT
FUNCTION ReadAll (f AS STRING) RETURNS STRING
    OPEN f FOR INPUT AS #1
    RETURN "read"
END FUNCTION
FUNCTION Load (f AS STRING) RETURNS (ok AS LONG, text AS STRING)
    ok = 1: text = "half"
    OPEN f FOR INPUT AS #1
    RETURN 1, "read"
END FUNCTION
FUNCTION Changes (BYREF n AS LONG) RETURNS LONG
    n = 40
    ERROR 100
    RETURN 1
END FUNCTION
"#,
        " 7 \nold\n 3 old\n 7  40 \n",
    );
}

/// The same requirement, "The extension off", and "The words where TRYCATCH is off", "Names".
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn without_the_extension() {
    let d = scratch("off");
    let program = "$CONSOLE:ONLY\nON ERROR GOTO handler\nx = 7\nx = ASC(\"\")\nPRINT x\n\
                   try = 1: catch = 2: PRINT try + catch\nSYSTEM\nhandler:\nRESUME NEXT\n";
    let exe = build(d.path(), program, &[]);
    assert_eq!(ran(d.path(), &exe), (" 0 \n 3 \n".into(), String::new(), Some(0)));
}

/// Spec `compiler/extensions`, "The underscore spelling of TRYCATCH".
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn the_underscore_spelling() {
    let d = scratch("underscore");
    let program = "$EXTENSIONS:_TRYCATCH\n$CONSOLE:ONLY\ntry = 3\n_TRY\nERROR 100\n_CATCH\nPRINT ERR; try\n\
                   END _TRY\nSYSTEM\n";
    let exe = build(d.path(), program, &[]);
    assert_eq!(ran(d.path(), &exe), (" 100  3 \n".into(), String::new(), Some(0)));
}

/// "An event's SUB is on its own": a timer's SUB that uses a block of its own, then one whose error nobody takes.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn an_error_in_an_events_sub() {
    ends(
        "timer",
        r#"DIM SHARED ticks AS LONG
DIM start AS DOUBLE
ON TIMER(0.1) Tick
TIMER ON
start = TIMER(0.001)
TRY
    DO
        _LIMIT 100
    LOOP UNTIL TIMER(0.001) - start > 20
    PRINT "no tick"
CATCH
    PRINT "caught"; ERR
END TRY
SYSTEM
SUB Tick
    ticks = ticks + 1
    IF ticks = 1 THEN
        TRY
            ERROR 99
        CATCH
            PRINT "in the SUB"; ERR
        END TRY
        EXIT SUB
    END IF
    ERROR 100
END SUB
"#,
        "in the SUB 99 \n",
        27,
        "Unprintable error",
    );
}

/// "Where checking is off": every statement of the part unchecked, and an unchecked SUB below a checked call; then
/// unchecked ways out of a part after an error, and an error from before a block.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn below_checking_off() {
    prints(
        "checking",
        r#"$CHECKING:OFF
TRY
    OPEN "nofile.txt" FOR INPUT AS #1
CATCH
    PRINT "caught"; ERR
END TRY
$CHECKING:ON
TRY
    Unchecked
    PRINT "not here"
CATCH
    PRINT "caught"; ERR
END TRY
SYSTEM
$CHECKING:OFF
SUB Unchecked
    ERROR 100
END SUB
"#,
        "caught 53 \ncaught 100 \n",
    );
    prints(
        "checking-edges",
        r#"DIM i AS LONG
ON ERROR GOTO handler
$CHECKING:OFF
FOR i = 1 TO 2
    TRY
        ERROR 100
        EXIT FOR
    CATCH
        PRINT "caught"; ERR
    END TRY
NEXT
Quits
ERROR 102
$CHECKING:ON
TRY
    PRINT "in the block"
CATCH
    PRINT "not here"
END TRY
SYSTEM
handler:
PRINT "handler"; ERR
RESUME NEXT
$CHECKING:OFF
SUB Quits
    TRY
        ERROR 101
        EXIT SUB
    CATCH
        PRINT "caught"; ERR
    END TRY
END SUB
"#,
        "caught 100 \ncaught 100 \ncaught 101 \nhandler 102 \nin the block\n",
    );
}

/// `language/error-handling`: "ERROR with a message", and "Long and failing messages".
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn an_error_with_a_message() {
    prints(
        "message",
        r#"TRY
    ERROR 100, "The save file is from a newer version"
CATCH
    PRINT ERR; _ERRORMESSAGE$
    PRINT _ERRORMESSAGE$(53)
END TRY
TRY
    OPEN "nofile.txt" FOR INPUT AS #1
CATCH
    PRINT _ERRORMESSAGE$
END TRY
TRY
    ERROR 100, STRING$(2000, "x")
CATCH
    PRINT LEN(_ERRORMESSAGE$)
END TRY
TRY
    ERROR 100, ReadAll("nofile.txt")
CATCH
    PRINT ERR; _ERRORMESSAGE$
END TRY
ON ERROR GOTO handler
ERROR 7, "in a handler"
SYSTEM
handler:
PRINT ERR; _ERRORMESSAGE$
RESUME NEXT
FUNCTION ReadAll (f AS STRING) RETURNS STRING
    OPEN f FOR INPUT AS #1
    RETURN "read"
END FUNCTION
"#,
        " 100 The save file is from a newer version\nFile not found\nFile not found\n 1024 \n 53 File not found\n \
         7 in a handler\n",
    );
    ends("report", "ERROR 100, \"No level file\"\n", "", 3, "No level file");
}

/// "ERROR with a message": with the fixes on, a number above 255 is error 5, as for `ERROR n` alone. The program is of the
/// edition `qb64pe`, since `next` has no `ON ERROR`.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn an_error_number_out_of_range() {
    let d = scratch("range");
    let program = r#"$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
ON ERROR GOTO handler
ERROR 255, "the last"
ERROR 300
ERROR 300, "three hundred"
ERROR 1000, "a thousand"
TRY
    ERROR 300, "in a block"
CATCH
    PRINT "caught"; ERR; _ERRORMESSAGE$
END TRY
SYSTEM
handler:
PRINT ERR; _ERRORMESSAGE$
RESUME NEXT
"#;
    let exe = build(d.path(), program, &["--fixes", "on"]);
    let (out, err, code) = ran(d.path(), &exe);
    let expected = " 255 the last\n 5 Illegal function call\n 5 three hundred\n 5 a thousand\ncaught 5 in a block\n";
    assert_eq!((out.as_str(), err.as_str(), code), (expected, "", Some(0)));
}

/// Runs `exe` in `d` with the argument `arg`, which picks one of the program's scenarios, and `QB64PE_NOPROMPT` as given.
fn ran_as(d: &Path, exe: &Path, arg: &str, noprompt: &str) -> (String, String, Option<i32>) {
    let o = run(
        unattended(exe).current_dir(d).arg(arg).env("QB64PE_NOPROMPT", noprompt),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    (text(&o.stdout), text(&o.stderr), o.status.code())
}

/// The line of `program` that ends with the comment `' <mark>`.
fn line_of(program: &str, mark: &str) -> usize {
    let mark = format!("' {mark}");
    let at = program.lines().position(|l| l.ends_with(&mark));
    at.unwrap_or_else(|| panic!("no line is marked {mark}")) + 1
}

/// The report of an error in the edition `next`, with its number, and in `qb64pe` without.
fn report(program: &str, mark: &str, message: &str) -> String {
    let line = line_of(program, mark);
    format!("\nRuntime error: Line: {line} (in main module)\n{message}\n")
}

/// Ways out of blocks with a `FINALLY` part and errors that a `CATCH` takes; the same in both editions.
const FINALLY: &str = r#"$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
DIM i AS LONG, again AS LONG
FOR again = 1 TO 2
    TRY
        IF again = 2 THEN ERROR 100
        PRINT "a"
    CATCH
        PRINT "b"; ERR
    FINALLY
        PRINT "c"; ERR
    END TRY
    PRINT "d"
NEXT
PRINT "-- files"
FOR i = 1 TO 2
    TRY
        Uses
    CATCH
        PRINT "caught"; ERR; FREEFILE
    END TRY
NEXT
PRINT "-- error in CATCH"
TRY
    TRY
        ERROR 100
    CATCH
        ERROR 101
    FINALLY
        PRINT "inner"; ERR
    END TRY
CATCH
    PRINT "outer"; ERR
END TRY
PRINT "-- several blocks"
PRINT Several
PRINT Kept
Deep(3)
PRINT "-- loops"
FOR i = 1 TO 3
    TRY
        _CONTINUE
    FINALLY
        PRINT i;
    END TRY
NEXT
PRINT
FOR i = 1 TO 3
    SELECT CASE i
        CASE 1
            TRY
                EXIT CASE
            FINALLY
                PRINT "case";
                SELECT CASE i
                    CASE 1
                        PRINT " one";
                        EXIT CASE
                        PRINT "not here"
                END SELECT
            END TRY
            PRINT "not here"
        CASE 2
            TRY
                ERROR 100
            CATCH
                EXIT SELECT
            FINALLY
                PRINT " select";
            END TRY
            PRINT "not here"
        CASE 3
            TRY
                TRY
                    EXIT FOR
                FINALLY
                    PRINT " for 1";
                END TRY
            FINALLY
                PRINT " for 2";
            END TRY
            PRINT "not here"
    END SELECT
    PRINT " end"; i;
NEXT
PRINT
PRINT "-- the error that waits"
TRY
    TRY
        ERROR 100, "No level file" ' first
    FINALLY
        Takes
        PRINT "ERR is"; ERR
    END TRY
CATCH
    PRINT ERR; _ERRORMESSAGE$; _ERRORLINE
END TRY
TRY
    TRY
        ERROR 100
    FINALLY
        ERROR 101
        PRINT "not here"
    END TRY
CATCH
    PRINT ERR
END TRY
TRY
    TRY
        OPEN "nofile.txt" FOR INPUT AS #1
    FINALLY
        CLOSE #1
    END TRY
CATCH
    PRINT ERR; _ERRORMESSAGE$
END TRY
PRINT "-- two calls"
TRY
    Outer
    PRINT "not here"
CATCH
    PRINT "caught"; ERR
END TRY
PRINT "-- empty parts"
TRY
FINALLY
END TRY
TRY
    ERROR 100
CATCH
FINALLY
END TRY
PRINT "-- unchecked"
TRY
    Unchecked
CATCH
    PRINT "caught"; ERR
END TRY
PRINT "end"; ERR
SYSTEM
SUB Uses
    TRY
        OPEN "one.txt" FOR OUTPUT AS #1
        ERROR 100
    FINALLY
        CLOSE #1
    END TRY
END SUB
FUNCTION Several RETURNS LONG
    TRY
        TRY
            RETURN 5
        FINALLY
            PRINT "first ";
        END TRY
        PRINT "not here"
    FINALLY
        PRINT "second";
    END TRY
    PRINT "not here"
END FUNCTION
FUNCTION Kept RETURNS LONG
    DIM n AS LONG
    n = 5
    TRY
        RETURN n
    FINALLY
        n = 6
    END TRY
END FUNCTION
SUB Deep (n AS LONG)
    TRY
        IF n = 1 THEN EXIT SUB
        Deep(n - 1)
        PRINT "after"; n
    FINALLY
        PRINT "level"; n
    END TRY
END SUB
SUB Takes
    TRY
        OPEN "nofile.txt" FOR INPUT AS #1
    CATCH
        PRINT "Takes"; ERR
    FINALLY
        PRINT "Takes ends"
    END TRY
END SUB
SUB Outer
    TRY
        Inner
        PRINT "not here"
    FINALLY
        PRINT "Outer"
    END TRY
END SUB
SUB Inner
    TRY
        OPEN "nofile.txt" FOR INPUT AS #1
        PRINT "not here"
    FINALLY
        PRINT "Inner"
    END TRY
END SUB
$CHECKING:OFF
SUB Unchecked
    TRY
        ERROR 100
        EXIT SUB
    FINALLY
        PRINT "one"
        PRINT "two"
    END TRY
END SUB
"#;

/// "When the FINALLY part runs", "Where the program goes after the FINALLY part", "The error that waits", "Leaving a TRY
/// block", "A FINALLY part in each procedure" and "An unchecked part before FINALLY", in both editions.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_finally_part_runs_on_every_way_out() {
    let first = line_of(FINALLY, "first");
    let expected = format!(
        "a\nc 0 \nd\nb 100 \nc 0 \nd\n\
         -- files\ncaught 100  1 \ncaught 100  1 \n\
         -- error in CATCH\ninner 0 \nouter 101 \n\
         -- several blocks\nfirst second 5 \n 5 \nlevel 1 \nafter 2 \nlevel 2 \nafter 3 \nlevel 3 \n\
         -- loops\n 1  2  3 \ncase one end 1  select end 2  for 1 for 2\n\
         -- the error that waits\nTakes 53 \nTakes ends\nERR is 0 \n 100 No level file {first} \n 101 \n 53 File not found\n\
         -- two calls\nInner\nOuter\ncaught 53 \n\
         -- empty parts\n\
         -- unchecked\none\ntwo\ncaught 100 \nend 0 \n"
    );
    std::thread::scope(|s| {
        for edition in ["next", "qb64pe"] {
            let expected = &expected;
            s.spawn(move || {
                let d = scratch("finally");
                let exe = build(d.path(), FINALLY, &["--edition", edition]);
                let (out, err, code) = ran(d.path(), &exe);
                assert_eq!(
                    (out.as_str(), err.as_str(), code),
                    (expected.as_str(), "", Some(0)),
                    "{edition}"
                );
            });
        }
    });
}

/// Errors that nothing takes, and other ends of a program; `COMMAND$` picks one.
const NOTHING_TAKES: &str = r#"$CONSOLE:ONLY
$ASSERTS
DIM start AS DOUBLE
SELECT CASE COMMAND$
    CASE "calls"
        TRY
            Fails
            PRINT "not here"
        FINALLY
            PRINT "outer"
        END TRY
        PRINT "not here"
    CASE "in the part"
        TRY
            ERROR 100
        FINALLY
            PRINT "part"
            ERROR 101 ' part
            PRINT "not here"
        END TRY
    CASE "message"
        TRY
            TRY
                ERROR 100, "No level file" ' message
            FINALLY
                PRINT "one"
            END TRY
        FINALLY
            Takes
            PRINT "two"
        END TRY
    CASE "timer"
        ON TIMER(0.1) Tick
        TIMER ON
        start = TIMER(0.001)
        TRY
            DO
                _LIMIT 100
            LOOP UNTIL TIMER(0.001) - start > 20
        FINALLY
            PRINT "the interrupted block's"
        END TRY
    CASE "end"
        TRY
            PRINT "one"
            END
        FINALLY
            PRINT "not here"
        END TRY
    CASE "end in the part"
        TRY
            ERROR 100
        FINALLY
            PRINT "part"
            SYSTEM 3
        END TRY
    CASE "assert"
        TRY
            _ASSERT 1 = 2 ' assert
        FINALLY
            PRINT "not here"
        END TRY
    CASE "unchecked"
        Unchecked
        PRINT "not here"
    CASE "no block"
        PRINT "before"
        ERROR 5 ' no block
        PRINT "not here"
    CASE "catch"
        TRY
            ERROR 100
        CATCH
            ERROR 101 ' catch
        FINALLY
            PRINT "part"
        END TRY
END SELECT
SUB Fails
    TRY
        ERROR 100 ' calls
    FINALLY
        PRINT "inner"
    END TRY
END SUB
SUB Takes
    TRY
        ERROR 7
    CATCH
        PRINT "Takes"; ERR
    END TRY
END SUB
SUB Tick
    TRY
        ERROR 100 ' timer
    FINALLY
        PRINT "the SUB's"
    END TRY
END SUB
$CHECKING:OFF
SUB Unchecked
    TRY
        ERROR 100
        PRINT "left out"
    FINALLY ' unchecked
        PRINT "one"
        PRINT "two"
    END TRY
END SUB
"#;

/// "FINALLY and an error that nothing takes" and "When the FINALLY part does not run" in the edition `next`, and the
/// scenarios of its report in `compiler/editions`: the number after the text, no question, exit code 1, and
/// `QB64PE_NOPROMPT=continue`, which ends the program too.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn an_error_nothing_takes_in_next() {
    let d = scratch("nothing-takes");
    let exe = build(d.path(), NOTHING_TAKES, &["--edition", "next"]);
    let report = |mark: &str, message: &str| report(NOTHING_TAKES, mark, message);
    let other = "Unprintable error";
    for (arg, out, err, code) in [
        (
            "calls",
            "inner\nouter\n",
            report("calls", &format!("{other} (error 100)")),
            1,
        ),
        (
            "in the part",
            "part\n",
            report("part", &format!("{other} (error 101)")),
            1,
        ),
        (
            "message",
            "one\nTakes 7 \ntwo\n",
            report("message", "No level file (error 100)"),
            1,
        ),
        (
            "timer",
            "the SUB's\n",
            report("timer", &format!("{other} (error 100)")),
            1,
        ),
        ("end", "one\n\nPress any key to continue", String::new(), 0),
        ("end in the part", "part\n", String::new(), 3),
        ("assert", "", report("assert", "_ASSERT failed (error 314)"), 1),
        (
            "unchecked",
            "one\ntwo\n",
            report("unchecked", &format!("{other} (error 100)")),
            1,
        ),
        (
            "no block",
            "before\n",
            report("no block", "Illegal function call (error 5)"),
            1,
        ),
        ("catch", "part\n", report("catch", &format!("{other} (error 101)")), 1),
    ] {
        for noprompt in ["y", "continue"] {
            let got = ran_as(d.path(), &exe, arg, noprompt);
            assert_eq!(got, (out.to_string(), err.clone(), Some(code)), "{arg}, {noprompt}");
        }
    }
}

/// `compiler/editions`, "The setting that goes on", "The text on stderr", "A message of the program's own" and the two on the
/// edition `qb64pe`: a program without a `TRY` block, in both editions.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn the_report_of_each_edition() {
    let program = "$EXTENSIONS:QB64RUST\n$CONSOLE:ONLY\nDIM a(1 TO 3) AS LONG, i AS LONG: i = 9\n\
                   IF COMMAND$ = \"message\" THEN ERROR 100, \"No level file\"\na(i) = 1\nPRINT \"goes on\"\nSYSTEM\n";
    let d = scratch("report");
    let report = |line: u32, message: &str| format!("\nRuntime error: Line: {line} (in main module)\n{message}\n");
    let exe = build(d.path(), program, &["--edition", "next"]);
    let nine = report(5, "Subscript out of range (error 9)");
    for noprompt in ["y", "continue"] {
        let got = ran_as(d.path(), &exe, "", noprompt);
        assert_eq!(got, (String::new(), nine.clone(), Some(1)), "{noprompt}");
    }
    let got = ran_as(d.path(), &exe, "message", "y");
    assert_eq!(got, (String::new(), report(4, "No level file (error 100)"), Some(1)));

    let exe = build(d.path(), program, &["--edition", "qb64pe"]);
    let nine = report(5, "Subscript out of range");
    let got = ran_as(d.path(), &exe, "", "y");
    assert_eq!(got, (String::new(), nine.clone(), Some(1)));
    let got = ran_as(d.path(), &exe, "", "continue");
    assert_eq!(got, ("goes on\n".into(), nine, Some(0)));
}

/// The same requirements in the edition `qb64pe`: the error is handled where it was raised, by the handler, by "yes" and by
/// "no", and the part runs only when the program goes on to it: `RESUME label` to a line after the block skips it.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn an_error_nothing_takes_in_qb64pe() {
    let program = r#"$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
IF COMMAND$ <> "" THEN ON ERROR GOTO handler
TRY
    PRINT "one"
    ERROR 100 ' raised
    PRINT "two"
FINALLY
    PRINT "part"; ERR
END TRY
$CHECKING:OFF
TRY
    ERROR 101
FINALLY ' unchecked
    PRINT "second part"
END TRY
$CHECKING:ON
Leaves
TRY
    ERROR 102 ' skips
FINALLY
    PRINT "fourth part"
END TRY
past:
PRINT "past"
SYSTEM
handler:
PRINT "handler"; ERR; _ERRORLINE
IF ERR = 102 THEN RESUME past
RESUME NEXT
SUB Leaves
    TRY
        IF ASC("") = 0 THEN EXIT SUB ' leaves
    FINALLY
        PRINT "third part"
    END TRY
END SUB
"#;
    let d = scratch("nothing-takes-old");
    let exe = build(d.path(), program, &[]);
    let raised = report(program, "raised", "Unprintable error");
    let [r, u, l, s] = ["raised", "unchecked", "leaves", "skips"].map(|m| line_of(program, m));
    assert_eq!(
        ran_as(d.path(), &exe, "", "y"),
        ("one\n".into(), raised.clone(), Some(1)),
        "no"
    );
    let (out, err, code) = ran_as(d.path(), &exe, "", "continue");
    assert_eq!(
        (out.as_str(), code),
        (
            "one\ntwo\npart 0 \nsecond part\nthird part\nfourth part\npast\n",
            Some(0)
        )
    );
    assert!(err.starts_with(&raised) && !err.contains("(error"), "{err}");
    let out = format!(
        "one\nhandler 100  {r} \ntwo\npart 0 \nhandler 101  {u} \nsecond part\nhandler 5  {l} \nthird part\n\
         handler 102  {s} \npast\n"
    );
    assert_eq!(ran_as(d.path(), &exe, "handler", "y"), (out, String::new(), Some(0)));
}

/// A program that catches an error two calls deep, then reports one that a procedure of its own raises.
const DEEP: &str = "$EXTENSIONS:QB64RUST\n$CONSOLE:ONLY\nTRY\nOuter\nPRINT \"not here\"\nCATCH\n\
                    PRINT \"caught\"; ERR\nEND TRY\nLater\nSYSTEM\n\
                    SUB Outer\nInner\nPRINT \"not here\"\nEND SUB\n\
                    SUB Inner\nERROR 100\nPRINT \"not here\"\nEND SUB\n\
                    SUB Later\nERROR 5\nEND SUB\n";

/// The report of [`DEEP`]'s second error in a build with the call trace: it does not name `Outer` and `Inner`.
const DEEP_TRACE: &str = "\nRuntime error: Line: 20 (in main module)\nIllegal function call\nCall stack:\n  \
                          SUB Later (p.bas:20)\n  Main module (p.bas:9)\n";

/// The other builds: a call trace, coverage, a value trace and debug information (which has the call trace too).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn the_other_builds() {
    let plain = "\nRuntime error: Line: 20 (in main module)\nIllegal function call\n";
    for (option, report) in [
        ("--call-trace", DEEP_TRACE),
        ("--coverage", plain),
        ("--trace-values", plain),
        ("--debug", DEEP_TRACE),
    ] {
        let d = scratch("builds");
        let exe = build(d.path(), DEEP, &[option]);
        let o = run(
            unattended(&exe)
                .current_dir(d.path())
                .env("QB64PE_NOPROMPT", "y")
                .env("QB64RUST_COVERAGE", d.path().join("c.txt"))
                .env("QB64RUST_TRACE", d.path().join("t.txt")),
            None,
            PROGRAM_LIMIT,
            "program",
        );
        assert_eq!(
            (text(&o.stdout).as_str(), text(&o.stderr).as_str(), o.status.code()),
            ("caught 100 \n", report, Some(1)),
            "{option}"
        );
    }
}

/// A program whose error goes through two `FINALLY` parts, and is taken, and then one that nothing takes.
const PARTS: &str = "$CONSOLE:ONLY\nTRY\nOuter\nCATCH\nPRINT \"caught\"; ERR\nEND TRY\nTRY\nInner\nFINALLY\n\
                     PRINT \"last\"\nEND TRY\nSYSTEM\n\
                     SUB Outer\nTRY\nInner\nFINALLY\nPRINT \"outer\"\nEND TRY\nEND SUB\n\
                     SUB Inner\nTRY\nERROR 100\nFINALLY\nPRINT \"inner\"\nEND TRY\nEND SUB\n";

const PARTS_OUT: &str = "inner\nouter\ncaught 100 \ninner\nlast\n";

/// The report of [`PARTS`]'s second error, with the call trace and without.
const PARTS_TRACE: &str = "\nRuntime error: Line: 22 (in main module)\nUnprintable error (error 100)\nCall stack:\n  \
                           SUB Inner (p.bas:22)\n  Main module (p.bas:8)\n";
const PARTS_PLAIN: &str = "\nRuntime error: Line: 22 (in main module)\nUnprintable error (error 100)\n";

/// [`PARTS`] in the other builds. The coverage record counts each line of a part once per run of it.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn the_other_builds_with_finally() {
    for (option, report) in [
        ("--call-trace", PARTS_TRACE),
        ("--coverage", PARTS_PLAIN),
        ("--trace-values", PARTS_PLAIN),
        ("--debug", PARTS_TRACE),
    ] {
        let d = scratch("parts");
        let exe = build(d.path(), PARTS, &["--edition", "next", option]);
        let counts = d.path().join("c.txt");
        let o = run(
            unattended(&exe)
                .current_dir(d.path())
                .env("QB64PE_NOPROMPT", "y")
                .env("QB64RUST_COVERAGE", &counts)
                .env("QB64RUST_TRACE", d.path().join("t.txt")),
            None,
            PROGRAM_LIMIT,
            "program",
        );
        assert_eq!(
            (text(&o.stdout).as_str(), text(&o.stderr).as_str(), o.status.code()),
            (PARTS_OUT, report, Some(1)),
            "{option}"
        );
        if option == "--coverage" {
            let record = text(&std::fs::read(&counts).unwrap());
            for (line, times) in [(10, 1), (17, 1), (22, 2), (24, 2)] {
                let entry = format!("\n0\t{line}\t");
                let at: Vec<&str> = record.match_indices(&entry).map(|(i, _)| &record[i + 1..]).collect();
                assert_eq!(at.len(), 1, "line {line} has one entry: {record}");
                let count = at[0].split('\t').nth(3);
                assert_eq!(count, Some(times.to_string().as_str()), "line {line}: {record}");
            }
        }
    }
}

/// The same program built for the wasm target, with the call trace, and run by Node. Without the Emscripten SDK the
/// test says so and passes.
#[test]
#[ignore = "builds with the Emscripten SDK (QB64RUST_EMSDK_ROOT) and the C++ toolchain"]
fn the_wasm_target() {
    let sdk = match qb64rust_driver::toolchain::find_emsdk(None) {
        Ok(sdk) => sdk,
        Err(why) => {
            eprintln!("skipped: no Emscripten SDK ({why})");
            return;
        }
    };
    for (edition, program, out, report) in [
        ("qb64pe", DEEP, "caught 100 \n", DEEP_TRACE),
        ("next", PARTS, PARTS_OUT, PARTS_TRACE),
    ] {
        let d = scratch("wasm");
        std::fs::write(d.path().join("p.bas"), program).unwrap();
        let args = ["-q", "-x", "--target", "wasm", "--call-trace", "--edition", edition];
        let o = qb64rust(d.path(), &[&args[..], &["p.bas", "-o", "p.js"]].concat());
        assert!(o.status.success(), "{}", text(&o.stdout));
        let mut node = Command::new(&sdk.node);
        node.current_dir(d.path())
            .arg(d.path().join("p.js"))
            .env("QB64PE_NOPROMPT", "continue");
        let o = run(&mut node, None, PROGRAM_LIMIT, "node");
        assert_eq!(
            (text(&o.stdout).as_str(), text(&o.stderr).as_str()),
            (out, report),
            "{edition}"
        );
    }
}

/// "The TRY block", "In a module": in a module's SUB, and in the module's own top level.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn in_a_module() {
    let d = scratch("module");
    std::fs::write(
        d.path().join("files.bas"),
        "$EXTENSIONS:QB64RUST\nMODULE Files\nEXPORT Check, Need\nDIM SHARED started AS LONG\nTRY\nERROR 60\nCATCH\n\
         started = ERR\nEND TRY\nSUB Check (f AS STRING)\nTRY\nNeed(f)\nPRINT \"there\"\nCATCH\n\
         PRINT \"missing\"; ERR; started\nEND TRY\nEND SUB\nSUB Need (f AS STRING)\nOPEN f FOR INPUT AS #1\nEND SUB\n",
    )
    .unwrap();
    let program = "$EXTENSIONS:QB64RUST\n$CONSOLE:ONLY\nIMPORT Files\nFiles.Check(\"nofile.txt\")\nTRY\n\
                   Files.Need(\"nofile.txt\")\nCATCH\nPRINT \"in the main file\"; ERR\nEND TRY\nSYSTEM\n";
    let exe = build(d.path(), program, &[]);
    assert_eq!(
        ran(d.path(), &exe),
        ("missing 53  60 \nin the main file 53 \n".into(), String::new(), Some(0))
    );
}
