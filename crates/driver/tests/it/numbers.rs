//! What a number means in the edition `next` (OpenSpec change `next-numbers`; spec `language/numeric-semantics`). The
//! rules belong to the edition, so the verification suite, which builds without one, cannot hold these programs. They
//! are in `numbers\`, each with its reviewed output. The compile errors are a frontend test
//! (`tests\frontend\next_numbers_errors.bas`), and so is the C++ of what needs no check (`next_numbers_cpp.bas`).

use crate::source_order::{NEXT, prints_in, prints_with};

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
        SYSTEM\n";
    prints_with("", program, " 1410065408 -1 -1 -1 \n-1 \n 4464 \n");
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
