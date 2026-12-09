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

#[cfg(test)]
mod tests {
    use super::RUNTIME;

    /// The table of code points in `text_rt.h` is the one of `cp437.rs`, byte by byte, and so are its symbols.
    #[test]
    fn the_table_is_the_one_of_cp437() {
        let start = RUNTIME.find("qbr_cp437[256] = {").unwrap();
        let body = &RUNTIME[start..];
        let body = &body[body.find('{').unwrap() + 1..body.find("};").unwrap()];
        let table: Vec<u32> = body
            .split(',')
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(|t| t.parse().unwrap())
            .collect();
        assert_eq!(table.len(), 256);
        for (b, &cp) in table.iter().enumerate() {
            let b = u8::try_from(b).unwrap();
            assert_eq!(cp, u32::from(qb64rust_base::cp437::char_of(b)), "byte {b}");
        }
        let start = RUNTIME.find("qbr_cp437_symbols[32][2] = {").unwrap();
        let body = &RUNTIME[start..];
        let body = &body[body.find("= {").unwrap() + 3..body.find("};").unwrap()];
        let pairs: Vec<(u32, u8)> = body
            .split('}')
            .filter_map(|t| t.split_once('{').map(|(_, p)| p))
            .map(|p| {
                let (c, b) = p.split_once(',').unwrap();
                (c.trim().parse().unwrap(), b.trim().parse().unwrap())
            })
            .collect();
        assert_eq!(pairs.len(), 32);
        for (cp, b) in pairs {
            let c = char::from_u32(cp).unwrap();
            assert_eq!(qb64rust_base::cp437::byte_of(c), Some(b), "{c}");
        }
    }
}
