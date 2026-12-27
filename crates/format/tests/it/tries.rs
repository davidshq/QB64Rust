//! The layout of a `TRY` block and of `ERROR` with a message (task 5.1 of OpenSpec change `try-catch`, design D9;
//! spec `compiler/format`, "Layout of a TRY block"). QB64pe rejects such a file, so the expected texts follow the
//! spec, not a recording.

use qb64rust_base::SourceMap;
use qb64rust_base::layout::Settings;
use qb64rust_syntax::{LoadError, Loader, parse_settled};

struct NoFiles;

impl Loader for NoFiles {
    fn load(
        &mut self,
        _: &mut SourceMap,
        _: qb64rust_base::FileId,
        _: &[u8],
    ) -> Result<qb64rust_base::FileId, LoadError> {
        Err(LoadError::NotFound)
    }
}

/// `src` after an `$EXTENSIONS` line with `feature`, formatted with `settings`; the lines after that one.
fn format_with(feature: &str, src: &str, settings: &Settings) -> String {
    let mut map = SourceMap::new();
    let whole = format!("$EXTENSIONS:{feature}\n{src}").replace('\n', "\r\n");
    let file = map.add("p.bas", whole.into_bytes());
    let parsed = parse_settled(&mut map, file, &mut NoFiles);
    let (program, diags) = qb64rust_sema::check(&map, &parsed);
    assert!(
        !diags.has_errors() && !parsed.diagnostics().has_errors(),
        "{:?} {:?}",
        diags.list(),
        parsed.diagnostics().list()
    );
    let out = qb64rust_format::format_file(&map, &parsed, &program, file, settings, true);
    let text: String = out.iter().map(|&b| char::from(b)).collect();
    let text = text.replace("\r\n", "\n");
    text.split_once('\n')
        .map(|(_, rest)| rest.to_string())
        .unwrap_or_default()
}

fn format(src: &str) -> String {
    format_with("TRYCATCH", src, &Settings::default())
}

/// Scenario "A block in a SUB": each part one level in, `Catch` and `End Try` under `Try`, comments kept.
#[test]
fn a_block_in_a_sub() {
    assert_eq!(
        format(
            "sub s\ntry ' it may fail\nerror 100\ntry\nerror 101\ncatch\nend try\ncatch ' it did\nprint err\nend try\n\
             print 1\nend sub\n"
        ),
        "Sub s\n    Try ' it may fail\n        Error 100\n        Try\n            Error 101\n        Catch\n        \
         End Try\n    Catch ' it did\n        Print Err\n    End Try\n    Print 1\nEnd Sub\n"
    );
}

/// Scenario "The underscore spelling".
#[test]
fn the_underscore_spelling() {
    assert_eq!(
        format_with("_TRYCATCH", "_try\nerror 100\n_catch\nend _try\n", &Settings::default()),
        "_Try\n    Error 100\n_Catch\nEnd _Try\n"
    );
}

/// `ERROR` with its message: the comma as in every other statement.
#[test]
fn error_with_a_message() {
    assert_eq!(
        format("error 100,\"No level \"+\"file\"\n"),
        "Error 100, \"No level \" + \"file\"\n"
    );
}

/// Scenario "A block on one line": kept on its line, and cut into lines where the setting asks for it.
#[test]
fn a_block_on_one_line() {
    let src = "try: error 100: catch: print err: end try\nprint 1\n";
    assert_eq!(format(src), "Try: Error 100: Catch: Print Err: End Try\nPrint 1\n");
    let mut split = Settings::default();
    split.one_statement_per_line = true;
    assert_eq!(
        format_with("TRYCATCH", src, &split),
        "Try\n    Error 100\nCatch\n    Print Err\nEnd Try\nPrint 1\n"
    );
}

/// Scenario "A FINALLY part" of OpenSpec change `try-finally`, and a block with all three parts in each spelling.
#[test]
fn a_finally_part() {
    assert_eq!(
        format("try\nx = 1\nfinally\nclose\nend try\n"),
        "Try\n    x = 1\nFinally\n    Close\nEnd Try\n"
    );
    assert_eq!(
        format_with(
            "_TRYCATCH",
            "_try\nx = 1\n_catch\nx = 2\n_finally ' last\nclose\nend _try\nx = 3\n",
            &Settings::default()
        ),
        "_Try\n    x = 1\n_Catch\n    x = 2\n_Finally ' last\n    Close\nEnd _Try\nx = 3\n"
    );
}
