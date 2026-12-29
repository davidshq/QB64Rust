//! What a number means in the edition `next` (OpenSpec change `next-numbers`; spec `language/numeric-semantics`). The
//! rules belong to the edition, so the verification suite, which builds without one, cannot hold these programs. They
//! are in `numbers\`, each with its reviewed output. The compile errors are a frontend test
//! (`next_numbers_errors.bas`, `next_fractions_errors.bas`, `next_bits_errors.bas` and `next_constants_errors.bas` in
//! `tests\frontend\`), and so is the C++ of what needs no check (`next_numbers_cpp.bas`).

use crate::source_order::{NEXT, prints_in, prints_with, text};
use crate::support::{self, COMPILER_LIMIT, PROGRAM_LIMIT, run, unattended};

/// `program` in the edition `next` prints `expected`, built with constant folding and without it.
fn prints_folded_or_not(program: &str, expected: &str) {
    prints_with(NEXT, program, expected);
    prints_in(&[("QB64RUST_NO_FOLD", "1")], NEXT, &[], program, expected);
}

/// The scenarios of "Whole numbers compute in 64 bits", "Storing a whole number" and "Whole numbers compare by value", and
/// "A computed value".
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn whole_numbers_compute_store_and_compare() {
    prints_folded_or_not(include_str!("numbers/whole.bas"), include_str!("numbers/whole.out"));
}

/// The scenarios of "One type for each value", "Written numbers" and "Written numbers in other bases".
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_written_number_takes_the_type_beside_it() {
    prints_folded_or_not(include_str!("numbers/written.bas"), include_str!("numbers/written.out"));
}

/// "Red read back" and "A file of QB64pe's".
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_color_is_the_same_when_it_is_read_back() {
    prints_with(
        NEXT,
        include_str!("numbers/colors.bas"),
        include_str!("numbers/colors.out"),
    );
}

/// "A standard module": the file of `Text` is held to the rules too.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn the_module_text_keeps_its_bytes() {
    prints_with(
        NEXT,
        include_str!("numbers/text_module.bas"),
        include_str!("numbers/text_module.out"),
    );
}

/// The scenarios of the spec `language/builtin-functions` for the edition `next`, and the stores of `ASC` and `READ`, which
/// keep the old value when the new one does not fit.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn built_ins_give_one_type_and_round_once() {
    prints_folded_or_not(
        include_str!("numbers/builtins.bas"),
        include_str!("numbers/builtins.out"),
    );
}

/// The scenarios of the spec `language/control-flow` on `FOR` in the edition `next`, with a counter of each integer type at
/// both ends of its range and a limit beyond each.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_for_compares_by_value_and_ends_with_its_counter() {
    prints_folded_or_not(include_str!("numbers/for.bas"), include_str!("numbers/for.out"));
}

/// The scenarios of "Division by zero" and "No infinite result", for each type of a fraction in each place that uses one.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_result_that_is_not_finite_is_an_error_where_it_is_used() {
    prints_folded_or_not(include_str!("numbers/finite.bas"), include_str!("numbers/finite.out"));
}

/// `^` with no result raises error 5: rule `expr.val.10` of the specification.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_power_without_a_result_is_error_5() {
    prints_folded_or_not(include_str!("numbers/power.bas"), include_str!("numbers/power.out"));
}

/// The features that the edition turns on, with its rules on numbers: `+=`, items, results, `BYREF`, copies, values in a
/// `DIM` and a `STATIC`, `FOR EACH` and interpolated strings.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn the_editions_features_keep_its_rules_on_numbers() {
    prints_folded_or_not(
        include_str!("numbers/features.bas"),
        include_str!("numbers/features.out"),
    );
}

/// The scenarios of "Bits of whole numbers", "The type of a bit operation", "The short-circuit operators", "Signs before a
/// value", "Setting a bit" and "An exit code that is out of range", and `NOT`, `EQV` and `IMP` for each unsigned type.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn bits_signs_and_exit_codes() {
    prints_folded_or_not(include_str!("numbers/bits.bas"), include_str!("numbers/bits.out"));
}

/// What `program` prints, the lines it writes on stderr and its exit code, built with the settings file `settings` and run
/// with no prompt at an error: it goes on after one.
fn runs_on(settings: &str, program: &str) -> (String, String, Option<i32>) {
    let d = tempfile::Builder::new().prefix("qb64rust-numbers-").tempdir().unwrap();
    std::fs::write(d.path().join("qb64rust.toml"), settings).unwrap();
    std::fs::write(d.path().join("p.bas"), program).unwrap();
    let exe = d.path().join(format!("p{}", std::env::consts::EXE_SUFFIX));
    let mut cmd = support::compiler();
    cmd.current_dir(d.path())
        .args(["-q", "-x", "p.bas", "-o", exe.to_str().unwrap()]);
    let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
    assert!(o.status.success(), "{}", text(&o.stdout));
    let o = run(
        unattended(&exe)
            .current_dir(d.path())
            .env("QB64PE_NOPROMPT", "continue"),
        None,
        PROGRAM_LIMIT,
        "program",
    );
    (text(&o.stdout), text(&o.stderr), o.status.code())
}

/// "An exit code that is out of range" with no `TRY`: the error is serviced where the code is computed, before the
/// program ends. The edition `qb64pe` ends with the low 32 bits.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn an_exit_code_out_of_range_is_an_error_without_try() {
    let program = "$CONSOLE:ONLY\nDIM q AS _INTEGER64\nq = 4294967299\nPRINT \"before\"\nSYSTEM q\n";
    let (out, err, _) = runs_on(NEXT, program);
    assert_eq!(out, "before\n");
    assert!(err.contains("Line: 5 (in main module)\nOverflow (error 6)\n"), "{err}");
    let (out, err, code) = runs_on("", program);
    assert_eq!((out.as_str(), err.as_str(), code), ("before\n", "", Some(3)));
}

/// The scenarios of the spec `language/constants` for the edition `next`: an expression gives in a `CONST` what it gives in a
/// statement.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_constant_computes_as_a_statement() {
    prints_folded_or_not(
        include_str!("numbers/constants.bas"),
        include_str!("numbers/constants.out"),
    );
}

/// Every function that a `CONST` takes gives there what it gives in a statement, but for the last digit of a math function.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_function_gives_the_same_in_a_constant() {
    prints_folded_or_not(
        include_str!("numbers/functions.bas"),
        include_str!("numbers/functions.out"),
    );
}

/// "The edition qb64pe": what the rules change stays as it was there.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn the_edition_qb64pe_keeps_its_numbers() {
    let program = "$EXTENSIONS:ENUM\n\
        $CONSOLE:ONLY\n\
        CONST mask = &HFFFF\n\
        ENUM Masks: None: Low = &HFFFF: END ENUM\n\
        n& = 100000: PRINT n& * n&; &HFFFF; mask; CLNG(Masks.Low)\n\
        s! = 2.1: PRINT s! = 2.1\n\
        i% = 70000: PRINT i%\n\
        PRINT _SETBIT(-16, 3); 7 AND 1.5; 2 ^ 3 ^ 2\n\
        t$ = \"abc\": ASC(t$, 1) = 70000: PRINT t$\n\
        PRINT CINT(2.5000001#); HEX$(n& + 0); 7 / 2\n\
        FOR k& = 1 TO 7 / 2: PRINT k&;: NEXT: PRINT\n\
        ON ERROR GOTO handler\n\
        i% = 5: READ i%: PRINT i%\n\
        SYSTEM\n\
        DATA 70000\n\
        handler: PRINT \"error\"; ERR: RESUME NEXT\n";
    let printed = " 1410065408 -1 -1 -1 \n-1 \n 4464 \n 18446744073709551608  2  64 \npbc\n 3 186A0 3.5 \n 1  2  3  4 \nerror 6 \n 0 \n";
    prints_with("", program, printed);
}

/// 1,140 random cases of whole numbers against Python's integers, which have no limit (`tools/numbers/make_numbers.py`).
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn random_whole_numbers_agree_with_python() {
    prints_folded_or_not(
        include_str!("numbers/generated_operators.bas"),
        include_str!("numbers/generated_operators.out"),
    );
    prints_folded_or_not(
        include_str!("numbers/generated_stores.bas"),
        include_str!("numbers/generated_stores.out"),
    );
    prints_folded_or_not(
        include_str!("numbers/generated_nested.bas"),
        include_str!("numbers/generated_nested.out"),
    );
}
