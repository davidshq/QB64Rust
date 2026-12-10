//! The characters of a string (OpenSpec change `utf8-strings`, designs D4 and D5): the three operations of a loop
//! over a string, each a call of a helper of `text_rt.h`. The header goes into `global.txt` after the bodies, only
//! when a program uses one, so a program with no loop over a string gets the same C++ as before.

use crate::Emitter;
use qb64rust_base::StringEncoding;
use qb64rust_ir::{Expr, Program, TextOp};

/// The helpers, C++ that goes into the program after the constant of its strings.
pub(crate) const RUNTIME: &str = include_str!("text_rt.h");

impl Emitter<'_> {
    /// The C++ of the operation `op` on the string `text`, at the byte position `at` for a code point or a length.
    pub(crate) fn text_op(&mut self, op: TextOp, text: &Expr, at: Option<&Expr>) -> String {
        self.text_used = true;
        let s = self.value(text);
        match (op, at) {
            (TextOp::Count, _) => format!("qbr_text_count({s})"),
            (TextOp::Code, Some(at)) => format!("qbr_text_code({s},{})", self.value(at)),
            (TextOp::Length, Some(at)) => format!("qbr_text_len({s},{})", self.value(at)),
            (_, None) => unreachable!("validated: a code point and a length take a position"),
        }
    }
}

/// The constant of the program's strings and the helpers, or nothing when `used` is false.
pub(crate) fn runtime(p: &Program, used: bool) -> String {
    if !used {
        return String::new();
    }
    let utf8 = i32::from(p.strings == StringEncoding::Utf8);
    format!("static const int32 qbr_text_utf8={utf8};\n{RUNTIME}")
}

/// The line that tells libqb a program's strings hold UTF-8, so that its screen reads characters (OpenSpec change
/// `utf8-screen`, design D1): a static initializer that runs before `main`. A code page 437 program gets nothing,
/// so its C++ is the same as before.
pub(crate) fn screen_flag(p: &Program) -> &'static str {
    if p.strings == StringEncoding::Utf8 {
        "extern int32 qb64rust_strings_utf8;\nstatic const int32 qb64rust_strings_set=(qb64rust_strings_utf8=1);\n"
    } else {
        ""
    }
}

#[cfg(test)]
mod tests {
    use super::RUNTIME;

    /// The numbers between the `= {` after `head` in `src` and the next `};`.
    fn table_after(src: &str, head: &str) -> Vec<u32> {
        let body = &src[src.find(head).unwrap()..];
        let body = &body[body.find("= {").unwrap() + 3..body.find("};").unwrap()];
        body.split([',', '{', '}'])
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(|t| t.parse().unwrap())
            .collect()
    }

    /// Asserts that `table` holds the code points of the bytes from `first` to 255, and `symbols` the pairs of code
    /// point and byte of the bytes 1 to 31 and 127, as `cp437.rs` gives them.
    fn assert_cp437(table: &[u32], first: u8, symbols: &[u32]) {
        assert_eq!(table.len(), 256 - usize::from(first));
        for (b, &cp) in (first..=255).zip(table) {
            assert_eq!(cp, u32::from(qb64rust_base::cp437::char_of(b)), "byte {b}");
        }
        assert_eq!(symbols.len(), 64);
        for pair in symbols.chunks(2) {
            let c = char::from_u32(pair[0]).unwrap();
            let b = u8::try_from(pair[1]).unwrap();
            assert_eq!(qb64rust_base::cp437::byte_of(c), Some(b), "{c}");
        }
    }

    /// `text_rt.h` keeps no table of its own: it reads libqb's.
    #[test]
    fn the_helpers_read_libqbs_table() {
        assert!(RUNTIME.contains("#include \"qb64rust-utf8.h\""));
        assert!(!RUNTIME.contains("qbr_cp437"));
    }

    /// The table that libqb's screen and `text_rt.h` read (`libqb\internal\c\libqb\src\qb64rust-utf8.cpp`,
    /// OpenSpec change `utf8-screen`, design D2) is the one of `cp437.rs` for the bytes 128 to 255, and so are its
    /// symbols.
    #[test]
    #[expect(clippy::disallowed_methods, reason = "a C++ file of libqb, ASCII, not BASIC source")]
    fn the_libqb_table_is_the_one_of_cp437() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../libqb/internal/c/libqb/src/qb64rust-utf8.cpp"
        );
        let src = std::fs::read_to_string(path).unwrap();
        assert_cp437(
            &table_after(&src, "qb64rust_cp437_high[128]"),
            128,
            &table_after(&src, "qb64rust_cp437_symbols[32][2]"),
        );
    }
}
