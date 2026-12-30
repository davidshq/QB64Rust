//! The features on parsed programs, without the protocol: symbols, folding ranges and go to definition (design D4,
//! D7). The fixture `fixtures\outline.bas` has every kind of symbol, block and jump.

use lsp_types::{DocumentSymbol, Position, Uri};
use qb64rust_lsp::analysis::{Analysis, OpenFile, analyze};
use qb64rust_lsp::encoding::Encoding;
use qb64rust_lsp::uri::{from_path, path_key};
use qb64rust_lsp::{definition, folding, symbols};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

fn open(uri: Uri, text: &[u8]) -> OpenFile {
    OpenFile {
        uri,
        bytes: Arc::from(text),
        encoding: Encoding::DEFAULT,
    }
}

/// Parses `main` with the open documents `others` and the include root `root`.
fn parse_with(main: &Path, text: &[u8], others: &[(&Path, &[u8])], root: &Path) -> Analysis {
    let open_files: HashMap<String, OpenFile> = others
        .iter()
        .map(|(p, t)| (path_key(p), open(from_path(p), t)))
        .collect();
    analyze(
        &path_key(main),
        &open(from_path(main), text),
        &open_files,
        root,
        Encoding::DEFAULT,
        qb64rust_lsp::no_project_defaults,
    )
}

fn parse_text(text: &str) -> Analysis {
    let main = fixture("virtual.bas");
    parse_with(&main, text.as_bytes(), &[], &fixture(""))
}

fn outline() -> Analysis {
    let path = fixture("outline.bas");
    let text = std::fs::read(&path).unwrap();
    parse_with(&path, &text, &[], &fixture(""))
}

fn show_symbols(symbols: &[DocumentSymbol], depth: usize, out: &mut String) {
    for s in symbols {
        let r = s.range;
        let sel = s.selection_range;
        writeln!(
            out,
            "{:indent$}{:?} {} {} {}:{}-{}:{} name {}:{}-{}:{}",
            "",
            s.kind,
            s.name,
            s.detail.as_deref().unwrap_or("-"),
            r.start.line,
            r.start.character,
            r.end.line,
            r.end.character,
            sel.start.line,
            sel.start.character,
            sel.end.line,
            sel.end.character,
            indent = depth * 2
        )
        .unwrap();
        show_symbols(s.children.as_deref().unwrap_or_default(), depth + 1, out);
    }
}

#[test]
fn symbols_of_every_kind() {
    let mut out = String::new();
    show_symbols(&symbols::document_symbols(&outline()), 0, &mut out);
    insta::assert_snapshot!(out);
}

#[test]
fn folding_of_every_kind() {
    let mut ranges = folding::folding_ranges(&outline());
    ranges.sort_by_key(|r| (r.start_line, r.end_line));
    let mut out = String::new();
    for r in ranges {
        writeln!(out, "{}-{} {:?}", r.start_line, r.end_line, r.kind).unwrap();
    }
    insta::assert_snapshot!(out);
}

#[test]
fn do_loop_folds_to_the_line_before_loop() {
    // Spec scenario: `DO` on line 2 and `LOOP` on line 5 fold lines 2 to 4 (0-based 1 to 3).
    let a = parse_text("x = 1\nDO\n  x = x + 1\n  PRINT x\nLOOP\n");
    let ranges = folding::folding_ranges(&a);
    assert_eq!(ranges.len(), 1);
    assert_eq!((ranges[0].start_line, ranges[0].end_line), (1, 3));
}

/// A `TRY` block folds to the line before `END TRY`, and its `CATCH` part from its own line (OpenSpec change
/// `try-catch`).
#[test]
fn a_try_block_folds_with_its_catch_part() {
    let a = parse_text("$EXTENSIONS:TRYCATCH\nTRY\n  ERROR 100\nCATCH\n  PRINT ERR\n  PRINT 1\nEND TRY\n");
    let mut ranges: Vec<_> = folding::folding_ranges(&a)
        .iter()
        .map(|r| (r.start_line, r.end_line))
        .collect();
    ranges.sort_unstable();
    assert_eq!(ranges, [(1, 5), (3, 5)]);
}

/// A `FINALLY` part folds as a `CATCH` part does (OpenSpec change `try-finally`).
#[test]
fn a_finally_part_folds() {
    let a = parse_text(
        "$EXTENSIONS:TRYCATCH\nTRY\n  ERROR 100\nCATCH\n  PRINT ERR\n  PRINT 1\nFINALLY\n  PRINT 2\n  PRINT 3\nEND TRY\n",
    );
    let mut ranges: Vec<_> = folding::folding_ranges(&a)
        .iter()
        .map(|r| (r.start_line, r.end_line))
        .collect();
    ranges.sort_unstable();
    assert_eq!(ranges, [(1, 8), (3, 5), (6, 8)]);
}

#[test]
fn outline_of_spec_scenario() {
    // `SUB a`, a label `top:` in the main module and `again:` inside `a`: `a` (with child `again`) and `top`.
    let a = parse_text("top:\nPRINT 1\nSUB a\nagain:\nEND SUB\n");
    let s = symbols::document_symbols(&a);
    let names: Vec<_> = s.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["top", "a"]);
    let children: Vec<_> = s[1]
        .children
        .as_ref()
        .unwrap()
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(children, ["again"]);
}

/// The definition of the name at `needle`'s first occurrence on line `line` (0-based), as `line:column` (0-based)
/// and the file's name.
fn def_at(a: &Analysis, line: u32, needle: &str) -> Option<(String, u32, u32)> {
    let main = a.parsed.main().file;
    let file = a.map.file(main);
    let (start, end) = file.line_content(line).unwrap();
    let text = &file.bytes[start as usize..end as usize];
    let col = text
        .windows(needle.len())
        .position(|w| w == needle.as_bytes())
        .expect("needle on the line");
    // Inside the name, not at its start.
    let pos = Position::new(line, u32::try_from(col + 1).unwrap());
    let offset = a.info(main).columns.offset(file, pos);
    let span = definition::definition(a, offset)?;
    let r = a.range(span);
    let name = Path::new(&a.map.file(span.file).name)
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    Some((name, r.start.line, r.start.character))
}

#[test]
fn definition_of_each_form() {
    let a = outline();
    let at = |line, col| Some(("outline.bas".to_string(), line, col));
    // A call without `CALL` before the definition, on line 12 (1-based); `SUB bump` is on line 48.
    assert_eq!(def_at(&a, 11, "bump"), at(47, 4));
    // `DECLARE` points to the definition; so does the header itself.
    assert_eq!(def_at(&a, 4, "bump"), at(47, 4));
    assert_eq!(def_at(&a, 47, "bump"), at(47, 4));
    // `CALL bump(n)` inside the procedure.
    assert_eq!(def_at(&a, 51, "bump"), at(47, 4));
    // A function call in an expression, the suffix written.
    assert_eq!(def_at(&a, 12, "twice"), at(54, 9));
    // `GOTO again` in the main module and inside `bump`: each its own body's label.
    assert_eq!(def_at(&a, 39, "again"), at(40, 0));
    assert_eq!(def_at(&a, 50, "again"), at(48, 4));
    // `GOSUB 10`: the line number; `ON ERROR GOTO handler`: the main module's label.
    assert_eq!(def_at(&a, 42, "10"), at(41, 0));
    assert_eq!(def_at(&a, 38, "handler"), at(44, 0));
    // A variable, a name with no definition, a keyword: nothing.
    assert_eq!(def_at(&a, 12, "total"), None);
    assert_eq!(def_at(&a, 45, "NEXT"), None);
    assert_eq!(def_at(&a, 9, "DIM"), None);
}

#[test]
fn definition_at_the_end_of_a_name() {
    let a = parse_text("GOTO done\ndone:\n");
    let main = a.parsed.main().file;
    let offset = a.info(main).columns.offset(a.map.file(main), Position::new(0, 9));
    let span = definition::definition(&a, offset).unwrap();
    assert_eq!(a.range(span).start, Position::new(1, 0));
}

#[test]
fn on_error_in_a_procedure_names_the_main_module_label() {
    let a = parse_text("hnd:\nRESUME NEXT\nSUB s\nhnd:\nON ERROR GOTO hnd\nEND SUB\n");
    assert_eq!(def_at(&a, 4, "hnd"), Some(("virtual.bas".into(), 0, 0)));
}

#[test]
fn definition_across_included_files() {
    let dir = tempfile::tempdir().unwrap();
    let lib = dir.path().join("lib.bm");
    std::fs::write(&lib, "SUB hello\nPRINT \"hi\"\nEND SUB\n").unwrap();
    let main = dir.path().join("main.bas");
    let a = parse_with(&main, b"hello\n'$INCLUDE: 'lib.bm'\n", &[], dir.path());
    assert_eq!(def_at(&a, 0, "hello"), Some(("lib.bm".into(), 0, 4)));
}

/// Each `$INCLUDE` the parse loaded links its file name to the file: one on disk, one open and not saved, and one
/// inside a SUB and after `REM`. A missing file has no link.
#[test]
fn include_links() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("lib.bm"), "SUB hello\nEND SUB\n").unwrap();
    let open_only = dir.path().join("open.bi");
    let main = dir.path().join("main.bas");
    let text = b"'$INCLUDE: 'lib.bm'\n'$include:'missing.bi'\nSUB s\n  REM $INCLUDE: 'open.bi'\nEND SUB\n";
    let a = parse_with(&main, text, &[(&open_only, b"DIM x\n")], dir.path());
    let links = qb64rust_lsp::links::document_links_in(&a, a.parsed.main().file);
    let got: Vec<_> = links
        .iter()
        .map(|l| {
            let r = l.range;
            let target = l
                .target
                .as_ref()
                .unwrap()
                .as_str()
                .rsplit('/')
                .next()
                .unwrap()
                .to_string();
            (r.start.line, r.start.character, r.end.character, target)
        })
        .collect();
    assert_eq!(
        got,
        [(0, 12, 18, "lib.bm".to_string()), (3, 17, 24, "open.bi".to_string())]
    );
}

/// A user SUB's header is its signature, each parameter marked; a FUNCTION is offered only for a call with `(`.
#[test]
fn signature_of_a_user_procedure() {
    let a = parse_text("SUB greet (who$, times AS INTEGER)\nEND SUB\nFUNCTION twice% (n%)\nEND FUNCTION\n");
    let help = qb64rust_lsp::signature::signature_help(Some(&a), "greet \"Ann\", ").unwrap();
    let s = &help.signatures[0];
    assert_eq!(s.label, "SUB greet (who$, times AS INTEGER)");
    assert_eq!(help.active_parameter, Some(1));
    let params: Vec<_> = s
        .parameters
        .iter()
        .flatten()
        .map(|p| match p.label {
            lsp_types::ParameterLabel::LabelOffsets([x, y]) => &s.label[x as usize..y as usize],
            lsp_types::ParameterLabel::Simple(_) => unreachable!(),
        })
        .collect();
    assert_eq!(params, ["who$", "times AS INTEGER"]);
    let twice = qb64rust_lsp::signature::signature_help(Some(&a), "PRINT TWICE(").unwrap();
    assert_eq!(twice.signatures[0].label, "FUNCTION twice% (n%)");
    assert_eq!(qb64rust_lsp::signature::signature_help(Some(&a), "twice "), None);
}

/// A SUB called with parentheses where the extension `CALLPARENS` is on (task 2.6 of `call-parens`): the
/// signature marks the parameter of the cursor, and go to definition reaches the header, also in a one-line `IF`.
#[test]
fn a_call_with_parentheses() {
    let text = "$EXTENSIONS:CALLPARENS\nShow(3, 4)\nIF 1 THEN Show(5, 6)\n\
                SUB Show (a AS LONG, b AS LONG)\n    PRINT a + b\nEND SUB\n";
    let a = parse_text(text);
    assert!(!a.parsed.main().diagnostics.has_errors());
    let help = qb64rust_lsp::signature::signature_help(Some(&a), "Show(3, ").unwrap();
    assert_eq!(help.signatures[0].label, "SUB Show (a AS LONG, b AS LONG)");
    assert_eq!(help.active_parameter, Some(1));
    let help = qb64rust_lsp::signature::signature_help(Some(&a), "IF 1 THEN Show(").unwrap();
    assert_eq!(help.active_parameter, Some(0));
    let at = Some(("virtual.bas".to_string(), 3, 4));
    assert_eq!(def_at(&a, 1, "Show"), at);
    assert_eq!(def_at(&a, 2, "Show"), at);
}

/// A header with a byte above 127 before a parameter (a CP437 `é` in an `ALIAS`) marks the parameter in UTF-16
/// units, as the client counts the label.
#[test]
fn signature_marks_count_utf16_units() {
    let main = fixture("virtual.bas");
    let text = b"DECLARE LIBRARY\r\n    SUB tick ALIAS \"t\x82\" (BYVAL n AS LONG)\r\nEND DECLARE\r\n";
    let a = parse_with(&main, text, &[], &fixture(""));
    let help = qb64rust_lsp::signature::signature_help(Some(&a), "tick ").unwrap();
    let s = &help.signatures[0];
    let units: Vec<u16> = s.label.encode_utf16().collect();
    let lsp_types::ParameterLabel::LabelOffsets([x, y]) = s.parameters.as_ref().unwrap()[0].label else {
        unreachable!()
    };
    assert_eq!(
        String::from_utf16(&units[x as usize..y as usize]).unwrap(),
        "BYVAL n AS LONG",
        "{:?}",
        s.label
    );
}

/// An include named with `\` is found on every host, as the compiler finds it: on Linux the `\` is a `/`.
#[test]
fn definition_across_an_include_named_with_a_backslash() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("inc")).unwrap();
    std::fs::write(
        dir.path().join("inc").join("lib.bm"),
        "SUB hello\nPRINT \"hi\"\nEND SUB\n",
    )
    .unwrap();
    let main = dir.path().join("main.bas");
    let a = parse_with(&main, b"hello\n'$INCLUDE: 'inc\\lib.bm'\n", &[], dir.path());
    assert_eq!(def_at(&a, 0, "hello"), Some(("lib.bm".into(), 0, 4)));
}

/// Signature help in a call of a module's procedure, by the module's name and by an alias (spec
/// `editor/language-server`; OpenSpec change `utf8-strings`, task 5.2): the header in the module's file.
#[test]
fn signature_help_of_a_module_call() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("words.bas"),
        "$EXTENSIONS:MODULES\nMODULE Words\nEXPORT Pad\nFUNCTION Pad$ (s AS STRING, n AS LONG)\nEND FUNCTION\n",
    )
    .unwrap();
    let main = dir.path().join("main.bas");
    for (import, before) in [
        ("Words", "x$ = Words.Pad$(\"a\", "),
        ("Words AS W", "x$ = W.Pad$(\"a\", "),
    ] {
        let text = format!("$EXTENSIONS:MODULES\nIMPORT {import}\n");
        let a = parse_with(&main, text.as_bytes(), &[], dir.path());
        let help = qb64rust_lsp::signature::signature_help(Some(&a), before).expect(before);
        assert_eq!(
            help.signatures[0].label, "FUNCTION Pad$ (s AS STRING, n AS LONG)",
            "{before}"
        );
        assert_eq!(help.active_parameter, Some(1), "{before}");
    }
    // The standard module `Text`, which no folder holds.
    let a = parse_with(&main, b"$EXTENSIONS:MODULES\nIMPORT Text\n", &[], dir.path());
    let help = qb64rust_lsp::signature::signature_help(Some(&a), "PRINT Text.Left$(\"ab\", ").expect("Text");
    assert_eq!(help.signatures[0].label, "FUNCTION Left$ (s AS STRING, n AS LONG)");
    assert_eq!(help.active_parameter, Some(1));
}

/// A program's parse loads the module it imports, from an open document before the disk (OpenSpec change `modules`,
/// design D10); a module file is a program of its own, with no module tree.
#[test]
fn a_module_from_an_open_document() {
    let dir = tempfile::tempdir().unwrap();
    let words = dir.path().join("words.bas");
    std::fs::write(&words, "$EXTENSIONS:MODULES\nMODULE Words\n").unwrap();
    let open_text: &[u8] = b"$EXTENSIONS:MODULES\nMODULE Words\nEXPORT Hello\nSUB Hello\nEND SUB\n";
    let main = dir.path().join("main.bas");
    let a = parse_with(
        &main,
        b"$EXTENSIONS:MODULES\nIMPORT Words\nWords.Hello\n",
        &[(&words, open_text)],
        dir.path(),
    );
    assert_eq!(a.parsed.modules.len(), 1);
    let m = &a.parsed.modules[0];
    assert_eq!(m.name, "Words");
    assert_eq!(&a.map.file(m.file).bytes[..], open_text);
    assert_eq!(a.info(m.file).key, path_key(&words));
    let alone = parse_with(&words, open_text, &[], dir.path());
    assert!(alone.parsed.modules.is_empty());
}

/// Each word that has a color, with its kind, one line of the program on one line.
fn colors(text: &str) -> String {
    let a = parse_text(text);
    let mut out = String::new();
    let mut last = 0;
    for (tok, kind) in qb64rust_lsp::tokens::kinds_in(&a, a.parsed.main().file) {
        let line = a.range(tok.span).start.line;
        if !out.is_empty() {
            out.push_str(if line == last { " | " } else { "\n" });
        }
        last = line;
        let word = &text[tok.span.start as usize..tok.span.end as usize];
        write!(out, "{word} {kind:?}").unwrap();
    }
    out
}

/// Scenario "Colors of a program" (spec `editor/language-server`).
#[test]
fn semantic_tokens_of_each_kind() {
    let got = colors(
        "$CONSOLE:ONLY\nOPTION _EXPLICIT\nTYPE Point\n    x AS LONG\nEND TYPE\nDIM SHARED p AS Point, n AS _UNSIGNED LONG ' two\n\
         CONST Most = 10\nREDIM _PRESERVE a(1 TO 3) AS STRING * 8\nFOR n = 1 TO Most STEP 2\n    p.x = n AND 3\n    \
         IF LEN(a(1)) > 0 THEN PRINT \"yes\"; Half!(n)\nNEXT n\nShow n\nCALL Show(2)\n_DELAY 0.5\nEND\nDATA one,2\n\n\
         SUB Show (n AS LONG)\n    ? n\nEND SUB\n\nFUNCTION Half! (n AS LONG)\n    Half! = n / 2\nEND FUNCTION\n",
    );
    insta::assert_snapshot!(got);
}

/// Scenario "Colors of a branch that is not compiled".
#[test]
fn semantic_tokens_leave_out_a_branch_not_compiled() {
    assert_eq!(
        colors("$IF 1 = 2 THEN\nPRINT 1\n$ELSE\nPRINT 2\n$END IF\n"),
        colors("$IF 1 = 2 THEN\nx\n$ELSE\nPRINT 2\n$END IF\n")
    );
}

/// The protocol's form: each token's place counted from the one before it.
#[test]
fn semantic_tokens_count_from_the_one_before() {
    let a = parse_text("PRINT 1\n\n  PRINT \"é\"; 2\n");
    let tokens = qb64rust_lsp::tokens::semantic_tokens_in(&a, a.parsed.main().file).data;
    let got: Vec<_> = tokens
        .iter()
        .map(|t| (t.delta_line, t.delta_start, t.length, t.token_type))
        .collect();
    assert_eq!(got[..3], [(0, 0, 5, 0), (0, 6, 1, 4), (2, 2, 5, 0)]);
    assert_eq!(got.len(), 5);
}

/// The texts selected one after the other from the place of `needle`'s first `|`, which is taken out of the program.
fn grown(marked: &str) -> Vec<String> {
    let at = marked.find('|').unwrap();
    let text = marked.replacen('|', "", 1);
    let a = parse_text(&text);
    let before = &text[..at];
    let line = before.matches('\n').count();
    let character = before.len() - before.rfind('\n').map_or(0, |i| i + 1);
    let position = Position::new(line.try_into().unwrap(), character.try_into().unwrap());
    let found = qb64rust_lsp::selection::selection_ranges_in(&a, a.parsed.main().file, &[position]);
    let mut out = Vec::new();
    let mut next = found.into_iter().next();
    let offset = |p: Position| {
        let start: usize = text.split_inclusive('\n').take(p.line as usize).map(str::len).sum();
        start + p.character as usize
    };
    while let Some(range) = next {
        out.push(text[offset(range.range.start)..offset(range.range.end)].to_string());
        next = range.parent.map(|p| *p);
    }
    out
}

/// Scenario "Selection grows from a word to the file".
#[test]
fn selection_ranges_grow() {
    let text = "x = 1\nFOR i = 1 TO 3\n    a = 1\n    PRINT LEFT$(s$, |n + 1); i\nNEXT i\nEND\n";
    assert_eq!(
        grown(text),
        [
            "n",
            "n + 1",
            "(s$, n + 1)",
            "LEFT$(s$, n + 1)",
            "PRINT LEFT$(s$, n + 1); i",
            "a = 1\n    PRINT LEFT$(s$, n + 1); i",
            "FOR i = 1 TO 3\n    a = 1\n    PRINT LEFT$(s$, n + 1); i\nNEXT i",
            &text.replace('|', ""),
        ]
    );
}

/// Scenario "Selection from an empty line": the block around it, then the file.
#[test]
fn selection_ranges_from_an_empty_line() {
    let text = "DO\n    a = 1\n|\n    b = 2\nLOOP\n";
    let got = grown(text);
    assert_eq!(got.last().unwrap(), &text.replace('|', ""));
    assert!(got.contains(&"a = 1\n\n    b = 2".to_string()), "{got:?}");
}
