//! The `$STRINGS` line (spec `language/unicode-strings`, "The $STRINGS line"; OpenSpec change `utf8-strings`,
//! design D2): `$STRINGS:UTF8` or `$STRINGS:CP437` in the main file, before its first statement, chooses what the
//! program's strings hold.
//!
//! The value is needed before the parse, since a UTF-8 program's files are UTF-8 when they declare nothing (spec
//! `compiler/source-encoding`, "A file's encoding", step 4). So [`strings_line`] reads the main file's lines before
//! the parse, as [`crate::encoding`] reads an `'$ENCODING` line. The parser then reads the same line as a
//! metacommand, for its errors (`parser\meta.rs`).

use crate::SyntaxKind;
use crate::lexer::tokenize;
use crate::pp::{Directive, directive, meta_line};
use qb64rust_base::StringEncoding;

/// The name of the metacommand, in upper case.
const NAME: &[u8] = b"$STRINGS";

/// Whether a metacommand line, in upper case and trimmed ([`meta_line`]), is a `$STRINGS` line: the name, then
/// the end of the line, blanks or `:`. `$STRINGSX` is no such line; `sema` gives it "unknown metacommand".
pub fn is_strings_line(line: &[u8]) -> bool {
    line.len() >= NAME.len()
        && line[..NAME.len()].eq_ignore_ascii_case(NAME)
        && matches!(line.get(NAME.len()), None | Some(b':' | b' ' | b'\t'))
}

/// The encoding a `$STRINGS` line names (spec `language/unicode-strings`, "Another value"). `text` is the line as
/// written, trimmed. An error is its message.
pub fn read_line(text: &[u8]) -> Result<StringEncoding, String> {
    let rest = text[NAME.len()..].trim_ascii();
    let value = rest
        .strip_prefix(b":")
        .map(<[u8]>::trim_ascii)
        .filter(|v| !v.is_empty());
    match value {
        Some(v) if v.eq_ignore_ascii_case(b"UTF8") => Ok(StringEncoding::Utf8),
        Some(v) if v.eq_ignore_ascii_case(b"CP437") => Ok(StringEncoding::Cp437),
        Some(v) => Err(format!(
            "`$STRINGS` takes `UTF8` or `CP437`, not `{}`",
            qb64rust_base::show_bytes(v)
        )),
        None => Err("expected `:` and `UTF8` or `CP437` after `$STRINGS`, as `$STRINGS:UTF8`".to_string()),
    }
}

/// The encoding the first good `$STRINGS` line of a main file's text names, read before the parse. Only the lines
/// before the file's first statement count, as for the parser: blank lines, comments and metacommand lines. The
/// lines between `$IF` and `$END IF` are passed over, since the parser refuses a `$STRINGS` line there. A line
/// the parser refuses for its value gives nothing here.
pub fn strings_line(bytes: &[u8]) -> Option<StringEncoding> {
    let tokens = tokenize(bytes);
    let mut at = 0usize;
    let mut depth = 0u32;
    for t in &tokens {
        let start = at;
        at += t.len as usize;
        match t.kind {
            SyntaxKind::Newline | SyntaxKind::MetaComment => {}
            kind if kind.is_trivia() => {}
            SyntaxKind::Metacommand => {
                let text = &bytes[start..at];
                match directive(text) {
                    // A malformed `$IF` opens a block; a malformed `$ELSEIF` stands inside one. The parser tells
                    // them apart by the message too (`parser\meta.rs`).
                    Directive::If(_) => depth += 1,
                    Directive::Malformed(msg) if !msg.contains("$ELSEIF") => depth += 1,
                    Directive::EndIf => depth = depth.saturating_sub(1),
                    Directive::Other if depth == 0 && is_strings_line(&meta_line(text)) => {
                        if let Ok(strings) = read_line(text.trim_ascii()) {
                            return Some(strings);
                        }
                    }
                    _ => {}
                }
            }
            _ => return None,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines() {
        assert!(is_strings_line(b"$STRINGS:UTF8"));
        assert!(is_strings_line(b"$STRINGS"));
        assert!(is_strings_line(b"$STRINGS : UTF8"));
        assert!(!is_strings_line(b"$STRINGSX"));
        assert_eq!(read_line(b"$STRINGS:UTF8"), Ok(StringEncoding::Utf8));
        assert_eq!(read_line(b"$strings:utf8"), Ok(StringEncoding::Utf8));
        assert_eq!(read_line(b"$STRINGS : CP437 "), Ok(StringEncoding::Cp437));
        let err = read_line(b"$STRINGS:LATIN1").unwrap_err();
        assert!(err.contains("`UTF8`") && err.contains("`CP437`"), "{err}");
        assert!(read_line(b"$STRINGS").is_err());
        assert!(read_line(b"$STRINGS:").is_err());
    }

    /// Spec `language/unicode-strings`, "At the top of the main file", and the lines the scan passes over.
    #[test]
    fn the_scan_before_the_parse() {
        let scan = |s: &str| strings_line(s.as_bytes());
        assert_eq!(
            scan("' a comment\n$STRINGS:UTF8\n$EXTENSIONS:QB64RUST\nIMPORT Text\n"),
            Some(StringEncoding::Utf8)
        );
        assert_eq!(scan("PRINT 1\n"), None);
        assert_eq!(scan("$STRINGS:CP437\n"), Some(StringEncoding::Cp437));
        assert_eq!(
            scan("REM x\n\n$CONSOLE:ONLY\n'$INCLUDE:'box.bi'\n$STRINGS:UTF8\n"),
            Some(StringEncoding::Utf8)
        );
        // Below the first statement, a label or a line number.
        assert_eq!(scan("PRINT 1\n$STRINGS:UTF8\n"), None);
        assert_eq!(scan("start:\n$STRINGS:UTF8\n"), None);
        assert_eq!(scan("10\n$STRINGS:UTF8\n"), None);
        // The first good line decides; a bad value gives nothing.
        assert_eq!(scan("$STRINGS:UTF8\n$STRINGS:CP437\n"), Some(StringEncoding::Utf8));
        assert_eq!(scan("$STRINGS:LATIN1\n"), None);
        assert_eq!(scan("$STRINGS:LATIN1\n$STRINGS:UTF8\n"), Some(StringEncoding::Utf8));
        // Inside `$IF`.
        assert_eq!(scan("$IF WIN THEN\n$STRINGS:UTF8\n$END IF\n"), None);
        assert_eq!(
            scan("$IF WIN THEN\n$END IF\n$STRINGS:UTF8\n"),
            Some(StringEncoding::Utf8)
        );
        // A `$IF` or `$ELSEIF` without `THEN`: the first opens a block, the second does not.
        assert_eq!(scan("$IF WIN\n$STRINGS:UTF8\n$END IF\n"), None);
        assert_eq!(
            scan("$IF WIN THEN\n$ELSEIF MAC\n$END IF\n$STRINGS:UTF8\n"),
            Some(StringEncoding::Utf8)
        );
        // A UTF-8 file's byte order mark.
        assert_eq!(scan("\u{FEFF}$STRINGS:UTF8\n"), Some(StringEncoding::Utf8));
    }
}
