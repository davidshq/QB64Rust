//! The `$EXTENSIONS` line (spec `compiler/extensions`; OpenSpec change `extensions-switch-enum`, design D3): one or
//! more items, separated by commas, each a feature's or a group's name with `!` before it to turn it off. The
//! parser reads the lines of each file before its first statement; the set it ends with is
//! [`crate::Tree::extensions`].

use qb64rust_base::extensions::{Extensions, ItemError, known_names};

/// The name of the metacommand, in upper case.
const NAME: &[u8] = b"$EXTENSIONS";

/// Whether a metacommand line, in upper case and trimmed (`pp::meta_line`), is a `$EXTENSIONS` line: the name, then
/// the end of the line, blanks or `:`. `$EXTENSIONSX` is no such line; `sema` gives it "unknown metacommand".
pub fn is_extensions_line(line: &[u8]) -> bool {
    line.len() >= NAME.len()
        && line[..NAME.len()].eq_ignore_ascii_case(NAME)
        && matches!(line.get(NAME.len()), None | Some(b':' | b' ' | b'\t'))
}

/// The set `set` after the items of a `$EXTENSIONS` line (spec `compiler/extensions`, "The $EXTENSIONS line" and
/// "A bad $EXTENSIONS line"). `text` is the line as written, trimmed. A line with an error changes nothing: its
/// message is the error.
pub fn read_line(text: &[u8], set: Extensions) -> Result<Extensions, String> {
    let rest = text[NAME.len()..].trim_ascii_start();
    let Some(items) = rest.strip_prefix(b":") else {
        return Err("expected `:` and an extension's name after `$EXTENSIONS`, as `$EXTENSIONS:ENUM`".to_string());
    };
    if items.trim_ascii().is_empty() {
        return Err("a `$EXTENSIONS` line names no extension; the extensions are ".to_string() + &known_names());
    }
    let mut out = set;
    for item in items.split(|&b| b == b',') {
        // The names are ASCII; any other byte makes the item unknown, and it is shown as written.
        let shown = qb64rust_base::show_bytes(item);
        out = out.apply(&shown).map_err(|e| match e {
            ItemError::Empty => "an empty item in a `$EXTENSIONS` line".to_string(),
            ItemError::Unknown(name) => {
                format!("unknown extension `{name}`; the extensions are {}", known_names())
            }
        })?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use qb64rust_base::extensions::{Feature, Spelling};

    #[test]
    fn lines() {
        assert!(is_extensions_line(b"$EXTENSIONS:ENUM"));
        assert!(is_extensions_line(b"$EXTENSIONS"));
        assert!(is_extensions_line(b"$EXTENSIONS : ENUM"));
        assert!(!is_extensions_line(b"$EXTENSIONSX"));
        assert!(!is_extensions_line(b"$EXTENSION:ENUM"));
        let off = Extensions::OFF;
        let plain = off.with(Feature::Enum, Some(Spelling::Plain));
        assert_eq!(read_line(b"$EXTENSIONS:ENUM", off), Ok(plain));
        assert_eq!(
            read_line(
                b"$extensions: qb64rust, !enum, !modules, !collections, !callparens, !diminit, !opassign, !interpolation, !returnvalue, !params, !reftypes, !trycatch",
                off
            ),
            Ok(off)
        );
        assert_eq!(read_line(b"$EXTENSIONS : ENUM", off), Ok(plain));
        let err = read_line(b"$EXTENSIONS:ENUMS", off).unwrap_err();
        assert!(
            err.contains("`ENUMS`")
                && err.contains(
                    "ENUM, MODULES, COLLECTIONS, CALLPARENS, DIMINIT, OPASSIGN, INTERPOLATION, RETURNVALUE, PARAMS, REFTYPES, TRYCATCH, QB64RUST"
                ),
            "{err}"
        );
        assert!(read_line(b"$EXTENSIONS:", off).is_err());
        assert!(read_line(b"$EXTENSIONS:   ", off).is_err());
        assert!(read_line(b"$EXTENSIONS", off).is_err());
        assert!(read_line(b"$EXTENSIONS:ENUM,", plain).is_err());
        // A line with an error changes nothing, even the items before it.
        assert!(read_line(b"$EXTENSIONS:ENUM, nope", off).is_err());
    }

    /// The set a file's tree ends with, and the messages of its errors.
    fn parsed(src: &str) -> (Extensions, Vec<String>) {
        let tree = crate::parser::parse_tree(crate::tree::TreeId(0), qb64rust_base::FileId(0), src.as_bytes());
        let messages = tree.diagnostics.list().iter().map(|d| d.message.clone()).collect();
        (tree.extensions, messages)
    }

    /// The scenarios of spec `compiler/extensions`, "The $EXTENSIONS line" and "Where the line stands".
    #[test]
    fn scenarios() {
        let off = Extensions::OFF;
        let plain = off.with(Feature::Enum, Some(Spelling::Plain));
        let none: Vec<String> = Vec::new();
        assert_eq!(parsed("PRINT 1\n"), (off, none.clone()));
        assert_eq!(parsed("$EXTENSIONS:ENUM\nPRINT 1\n"), (plain, none.clone()));
        assert_eq!(
            parsed(
                "$EXTENSIONS: qb64rust, !enum, !modules, !collections, !callparens, !diminit, !opassign, !interpolation, !returnvalue, !params, !reftypes, !trycatch\n"
            ),
            (off, none.clone())
        );
        assert_eq!(parsed("$EXTENSIONS:!ENUM\n$EXTENSIONS:ENUM\n"), (plain, none.clone()));
        assert_eq!(
            parsed("' a comment\n\n$CONSOLE\nREM another\n$EXTENSIONS:ENUM\nPRINT 1\n"),
            (plain, none.clone())
        );
        assert_eq!(parsed("'$INCLUDE: 'x.bi'\n$EXTENSIONS:ENUM\n").0, plain);
        let (set, errors) = parsed("PRINT 1\n$EXTENSIONS:ENUM\n");
        assert_eq!(set, off);
        assert_eq!(
            errors,
            ["a `$EXTENSIONS` line must stand before the file's first statement"]
        );
        // A label or a line number is a statement too.
        assert_eq!(parsed("10\n$EXTENSIONS:ENUM\n").0, off);
        assert_eq!(parsed("start:\n$EXTENSIONS:ENUM\n").0, off);
        assert_eq!(
            parsed("$IF 0 THEN\n$EXTENSIONS:ENUM\n$END IF\nenum = 3\n"),
            (off, none.clone())
        );
        assert_eq!(parsed("$IF 1 THEN\n$EXTENSIONS:ENUM\n$END IF\n").0, plain);
        let (set, errors) = parsed("$EXTENSIONS:ENUMS\n");
        assert_eq!(set, off);
        assert_eq!(
            errors,
            [
                "unknown extension `ENUMS`; the extensions are ENUM, MODULES, COLLECTIONS, CALLPARENS, DIMINIT, OPASSIGN, INTERPOLATION, RETURNVALUE, PARAMS, REFTYPES, TRYCATCH, QB64RUST"
            ]
        );
        assert_eq!(parsed("$EXTENSIONS:\n").1.len(), 1);
        // A metacommand after a colon is no metacommand.
        assert_eq!(parsed("PRINT 1: $EXTENSIONS:ENUM\n").0, off);
    }

    /// The members of the first `ENUM` block of a file, with whether each has a value, and the file's errors.
    fn members(src: &str) -> (Vec<(String, bool)>, Vec<String>) {
        let tree = crate::parser::parse_tree(crate::tree::TreeId(0), qb64rust_base::FileId(0), src.as_bytes());
        let messages = tree.diagnostics.list().iter().map(|d| d.message.clone()).collect();
        let block = tree.root().child_nodes().find_map(crate::ast::EnumBlock::cast);
        let text =
            |s: qb64rust_base::Span| qb64rust_base::show_bytes(&src.as_bytes()[s.start as usize..s.end as usize]);
        let names = block.map_or_else(Vec::new, |b| {
            b.members()
                .map(|m| {
                    let name = m.name().map(|t| text(t.span));
                    (name.unwrap_or_default(), m.value().is_some())
                })
                .collect()
        });
        (names, messages)
    }

    /// The parser's part of spec `language/enums`: "The ENUM block", "The words of the feature are reserved where
    /// it is on" and the underscore spelling.
    #[test]
    fn enum_forms() {
        let ok = |src: &str| {
            let (m, e) = members(src);
            assert!(e.is_empty(), "{src}: {e:?}");
            m
        };
        let m = |names: &[(&str, bool)]| names.iter().map(|(n, v)| ((*n).to_string(), *v)).collect::<Vec<_>>();
        assert_eq!(
            ok("$EXTENSIONS:ENUM\nENUM Hue\n  Red\n  ' a comment\n\n  Blue = 10\nEND ENUM\n"),
            m(&[("Red", false), ("Blue", true)])
        );
        assert_eq!(
            ok("$EXTENSIONS:ENUM\nENUM Hue: Red: Green: END ENUM\n"),
            m(&[("Red", false), ("Green", false)])
        );
        assert_eq!(
            ok("$EXTENSIONS:ENUM\nenum Phase\nStart\nNext\nStop\nend enum\n").len(),
            3
        );
        // `REM` starts a comment wherever it stands first.
        assert_eq!(ok("$EXTENSIONS:ENUM\nENUM Part\nFirst\nRem\nEND ENUM\n").len(), 1);
        assert_eq!(ok("$EXTENSIONS:_ENUM\nenum = 3\n_ENUM Hue\nRed\nEND _ENUM\n").len(), 1);
        assert_eq!(ok("$EXTENSIONS:ENUM\nFOR EACH c IN Hue\nPRINT c\nNEXT c\n").len(), 0);
        ok("$EXTENSIONS:ENUM\nFOR each = 1 TO 3: NEXT\n");
        ok("$EXTENSIONS:ENUM\nFUNCTION Mix (a AS Hue) RETURNS Hue\nEND FUNCTION\n");
        ok("$EXTENSIONS:ENUM\nPRINT ENUMNAME$(c); ENUMVALID(Hue, 3)\n");
        ok("enum = 3: PRINT enum\n");

        let errors = |src: &str| members(src).1;
        assert_eq!(
            errors("$EXTENSIONS:ENUM\nENUM Hue\nRed\n"),
            ["`ENUM` without `END ENUM`"]
        );
        assert_eq!(
            errors("$EXTENSIONS:ENUM\nENUM Hue\nRed\nPRINT 1\nEND ENUM\n")[0],
            "expected a member (`name` or `name = value`) or `END ENUM`"
        );
        let reserved = "`enum` is a reserved word in this file, since the extension `ENUM` is on; to keep the name, \
                        write `$EXTENSIONS:_ENUM`";
        assert_eq!(errors("$EXTENSIONS:ENUM\nenum = 3\n"), [reserved]);
        assert_eq!(errors("$EXTENSIONS:_ENUM, ENUM\nenum = 3\n"), [reserved]);
        assert_eq!(errors("$EXTENSIONS:ENUM\nENUM Kind\nEnum\nEND ENUM\n").len(), 1);
        assert_eq!(errors("$EXTENSIONS:ENUM\nx = Kind.Enum\n").len(), 1);
        assert_eq!(errors("$EXTENSIONS:ENUM\nenumname$ = \"x\"\n").len(), 1);
        assert_eq!(errors("$EXTENSIONS:_ENUM\n_enum = 3\n").len(), 1);
        assert_eq!(
            errors("$EXTENSIONS:ENUM\nENUM Part\nData = 3\nEND ENUM\n")[0],
            "`DATA` cannot name a member: it starts a `DATA` line wherever it stands first"
        );
        // A FUNCTION's type after `AS` needs the extension.
        assert_eq!(errors("FUNCTION Mix (a AS LONG) AS LONG\nEND FUNCTION\n").len(), 1);
    }
}
