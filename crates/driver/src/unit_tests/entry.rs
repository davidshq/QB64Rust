//! The entry point of a test file (design D4 of `basic-unit-tests`): a console program with `$ASSERTS` that includes
//! the library and the test file, then runs the test SUB that `QB64RUST_TEST_NAME` names.

use super::discover::TestSub;
use std::path::{Path, PathBuf};

/// The two files of the library, served from memory under these names (`loader.rs`).
pub const LIBRARY_BI: &str = "qb64rust-test/qbtest.bi";
pub const LIBRARY_BM: &str = "qb64rust-test/qbtest.bm";
pub const LIBRARY_BI_TEXT: &str = include_str!("qbtest.bi");
pub const LIBRARY_BM_TEXT: &str = include_str!("qbtest.bm");

/// The variables the program reads (design D4).
pub const NAME_ENV: &str = "QB64RUST_TEST_NAME";
pub const RESULT_ENV: &str = "QB64RUST_TEST_RESULT";
pub const TEMP_ENV: &str = "QB64RUST_TEST_TEMP";

/// The path of the virtual main file of `test_file`: `<its folder>/<its name>.test-entry.bas`, never written, so
/// that everything the compiler finds from the main file's folder is found as for a build of the test file.
pub fn entry_path(test_file: &Path) -> PathBuf {
    let mut name = test_file.file_name().unwrap_or_default().to_os_string();
    name.push(".test-entry.bas");
    test_file.with_file_name(name)
}

/// The `IMPORT` lines at the head of a test file, moved to its entry point (spec `compiler/unit-tests`, "A test
/// file imports modules"): an included file cannot import, and the entry point includes the test file.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Imports {
    /// Each line's number in the test file and its text, from the line's start to the statement's end, so that a
    /// column on the entry point's line is the column on the test file's. The head's `$EXTENSIONS` lines are among
    /// them, copied and not removed: the entry point's switches are its own (spec `compiler/extensions`). A
    /// `$STRINGS` line is among them too, and removed, since only the main file may hold it (OpenSpec change
    /// `utf8-strings`).
    pub lines: Vec<(u32, Vec<u8>)>,
    /// The test file with those statements written over with spaces: its lines and columns stay as they were.
    pub rest: Vec<u8>,
}

/// The `IMPORT` statements of `bytes`' head: before its first statement that is not `MODULE`, `EXPORT`, `IMPORT` or
/// a metacommand, as the parser counts the head. An `IMPORT` below the head stays, and is the parser's error.
/// `extensions`: the project's, which the test file has when no line of its own sets them.
pub fn split_imports(bytes: &[u8], extensions: qb64rust_base::extensions::Extensions) -> Imports {
    use qb64rust_base::{Platform, SourceMap};
    use qb64rust_syntax::{NoLoader, SyntaxKind, parse_settled_on};
    let mut map = SourceMap::new();
    let file = map.add("test", bytes.to_vec());
    map.set_project_extensions(file, extensions);
    let parsed = parse_settled_on(Platform::host(), &mut map, file, &mut NoLoader);
    let mut out = Imports {
        lines: Vec::new(),
        rest: bytes.to_vec(),
    };
    let Some(tree) = parsed.trees.iter().find(|t| t.file == file) else {
        return out;
    };
    let take = |out: &mut Imports, span: qb64rust_base::Span, remove: bool| {
        let (start, end) = (span.start as usize, span.end as usize);
        let line_start = bytes[..start].iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        let line = 1 + bytes[..start].iter().filter(|&&b| b == b'\n').count();
        out.lines
            .push((qb64rust_base::to_u32(line), bytes[line_start..end].to_vec()));
        if remove {
            out.rest[start..end].fill(b' ');
        }
    };
    for node in tree.root().child_nodes() {
        match node.kind() {
            SyntaxKind::ImportStmt => take(&mut out, node.span(), true),
            SyntaxKind::MetaStmt => {
                let span = node.span();
                let text = &bytes[span.start as usize..span.end as usize];
                if text.len() >= 11 && text[..11].eq_ignore_ascii_case(b"$EXTENSIONS") {
                    take(&mut out, span, false);
                } else if qb64rust_syntax::strings::is_strings_line(text.trim_ascii()) {
                    // A `$STRINGS` line stands only in the main file, the entry point: it moves there.
                    take(&mut out, span, true);
                }
            }
            SyntaxKind::MetaCommentStmt
            | SyntaxKind::InactiveCode
            | SyntaxKind::ModuleStmt
            | SyntaxKind::ExportStmt => {}
            _ => break,
        }
    }
    // Without an import the entry point stays as it was.
    if out.rest == bytes {
        out.lines.clear();
    }
    out
}

/// The text of the entry point of the test file named `file_name` (its bare name, included from its own folder)
/// with the tests `tests`. The test file's `IMPORT` lines (`imports`, from [`split_imports`]) come first, one a
/// line, so that line N of the entry point is the N-th of them.
pub fn entry_point(file_name: &str, tests: &[TestSub], imports: &Imports) -> Vec<u8> {
    let mut head = Vec::new();
    for (_, text) in &imports.lines {
        head.extend_from_slice(text);
        head.push(b'\n');
    }
    head.extend_from_slice(entry_body(file_name, tests).as_bytes());
    head
}

fn entry_body(file_name: &str, tests: &[TestSub]) -> String {
    let mut out = format!("$CONSOLE:ONLY\n$ASSERTS\n'$INCLUDE:'{LIBRARY_BI}'\n'$INCLUDE:'{file_name}'\nqbtest_begin\n");
    out.push_str(&format!("SELECT CASE UCASE$(ENVIRON$(\"{NAME_ENV}\"))\n"));
    for t in tests {
        out.push_str(&format!("CASE \"{}\": {}\n", t.name.to_ascii_uppercase(), t.name));
    }
    out.push_str(&format!(
        "CASE ELSE: qbtest_unknown\nEND SELECT\nqbtest_done\nSYSTEM\n'$INCLUDE:'{LIBRARY_BM}'\n"
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use qb64rust_base::extensions::{Extensions, Feature, Spelling};

    #[test]
    fn the_entry_point_of_a_fixture() {
        let tests = [
            TestSub {
                name: "TestAdd".into(),
                line: 3,
            },
            TestSub {
                name: "test_sub".into(),
                line: 7,
            },
        ];
        assert_eq!(
            entry_point("math_test.bas", &tests, &Imports::default()),
            b"$CONSOLE:ONLY\n$ASSERTS\n'$INCLUDE:'qb64rust-test/qbtest.bi'\n'$INCLUDE:'math_test.bas'\nqbtest_begin\n\
             SELECT CASE UCASE$(ENVIRON$(\"QB64RUST_TEST_NAME\"))\nCASE \"TESTADD\": TestAdd\nCASE \"TEST_SUB\": test_sub\n\
             CASE ELSE: qbtest_unknown\nEND SELECT\nqbtest_done\nSYSTEM\n'$INCLUDE:'qb64rust-test/qbtest.bm'\n"
        );
    }

    /// Spec `compiler/unit-tests`, "A test file imports modules".
    #[test]
    fn the_imports_move_to_the_entry_point() {
        let src = "' tests\n$EXTENSIONS:MODULES\n  IMPORT Words FROM \"../lib/words.bm\"\nIMPORT Tidy FROM Words ' bare\n\
                   SUB TestTidy\nEND SUB\n";
        let imports = split_imports(src.as_bytes(), Extensions::OFF);
        assert_eq!(
            imports.lines,
            [
                (2, b"$EXTENSIONS:MODULES".to_vec()),
                (3, b"  IMPORT Words FROM \"../lib/words.bm\"".to_vec()),
                (4, b"IMPORT Tidy FROM Words".to_vec()),
            ]
        );
        // The test file keeps its lines and columns, and its `$EXTENSIONS` line.
        assert_eq!(imports.rest.len(), src.len());
        let rest: Vec<&[u8]> = imports.rest.split(|&b| b == b'\n').collect();
        assert_eq!(rest[1], b"$EXTENSIONS:MODULES");
        assert_eq!(rest[2], [b' '; 37]);
        assert_eq!(rest[3], b"                       ' bare");
        let entry = entry_point("words_test.bas", &[], &imports);
        assert!(entry.starts_with(
            b"$EXTENSIONS:MODULES\n  IMPORT Words FROM \"../lib/words.bm\"\nIMPORT Tidy FROM Words\n$CONSOLE:ONLY\n"
        ));
    }

    /// OpenSpec change `utf8-strings`: a test file's `$STRINGS` line moves to the entry point, the main file.
    #[test]
    fn the_strings_line_moves_to_the_entry_point() {
        let src = "$STRINGS:UTF8\nSUB TestA\nEND SUB\n";
        let imports = split_imports(src.as_bytes(), Extensions::OFF);
        assert_eq!(imports.lines, [(1, b"$STRINGS:UTF8".to_vec())]);
        assert_eq!(imports.rest, b"             \nSUB TestA\nEND SUB\n");
        assert!(entry_point("a_test.bas", &[], &imports).starts_with(b"$STRINGS:UTF8\n$CONSOLE:ONLY\n"));
    }

    #[test]
    fn only_the_imports_of_the_head_move() {
        // An `IMPORT` below a statement stays, for the parser's error; a file without one is left as it is.
        let below = "SUB TestA\nEND SUB\nIMPORT Words\n";
        let on = Extensions::OFF.with(Feature::Modules, Some(Spelling::Plain));
        assert_eq!(
            split_imports(below.as_bytes(), on),
            Imports {
                lines: Vec::new(),
                rest: below.as_bytes().to_vec(),
            }
        );
        let none = "$EXTENSIONS:MODULES\nSUB TestA\nEND SUB\n";
        assert!(split_imports(none.as_bytes(), Extensions::OFF).lines.is_empty());
    }

    #[test]
    fn the_project_turns_modules_on() {
        // With no `$EXTENSIONS` line, the project's settings make `IMPORT` a statement; with modules off it is none.
        let src = "IMPORT Words FROM \"words.bm\"\nIMPORT Tidy, Pad FROM Words\nSUB TestA\nEND SUB\n";
        let on = Extensions::OFF.with(Feature::Modules, Some(Spelling::Plain));
        let lines: Vec<u32> = split_imports(src.as_bytes(), on).lines.iter().map(|l| l.0).collect();
        assert_eq!(lines, [1, 2]);
        assert!(split_imports(src.as_bytes(), Extensions::OFF).lines.is_empty());
    }

    #[test]
    fn the_entry_path_is_beside_the_test_file() {
        let p = entry_path(Path::new("lib/math_test.bas"));
        assert_eq!(p, Path::new("lib/math_test.bas.test-entry.bas"));
    }
}
