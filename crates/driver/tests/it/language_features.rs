//! The language server's features over the driver's semantic index (OpenSpec change `m5b-language-features`, spec
//! `editor/language-server`): the index itself, then the index job, hover, references, rename and completion driven
//! in-process.

use crate::support::lsp::{Client, WAIT};
use crate::support::repo;
use qb64rust_base::{SourceMap, Span};
use qb64rust_driver::{check_program, frontend, hover, index_for_server};
use qb64rust_lsp::analysis::{Analysis, OpenFile, analyze};
use qb64rust_lsp::definition;
use qb64rust_lsp::encoding::Encoding;
use qb64rust_lsp::index::{EntryKind, Indexed, SymbolIndex};
use qb64rust_lsp::rename;
use qb64rust_lsp::uri::from_path;
use qb64rust_lsp::{Hooks, no_project_defaults};
use qb64rust_syntax::ParsedProgram;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// The error code of an answer for a text that changed (LSP `ContentModified`).
const CONTENT_MODIFIED: i32 = -32801;

impl Client {
    /// The params of a request at the `nth` (from 0) occurrence of `needle` in `text`, `offset` bytes into it.
    fn at(path: &Path, text: &str, needle: &str, nth: usize, offset: usize) -> Value {
        let (line, character) = position(text, needle, nth, offset);
        json!({ "textDocument": { "uri": from_path(path) }, "position": { "line": line, "character": character } })
    }

    /// The (file name, 0-based line, column) of each location of a references answer, with the declaration or not.
    fn references(&mut self, path: &Path, text: &str, needle: &str, nth: usize, decl: bool) -> Vec<Place> {
        let mut params = Client::at(path, text, needle, nth, 0);
        params["context"] = json!({ "includeDeclaration": decl });
        let r = self.request("textDocument/references", params);
        let v = r.response_result.unwrap();
        v.as_array().unwrap().iter().map(place).collect()
    }

    /// The place of a definition answer; `None` for no definition.
    fn definition(&mut self, path: &Path, text: &str, needle: &str, nth: usize) -> Option<Place> {
        let r = self.request("textDocument/definition", Client::at(path, text, needle, nth, 0));
        let v = r.response_result.unwrap();
        (!v.is_null()).then(|| place(&v))
    }

    /// A rename's answer: per file name, its edits as (line, column, end column, new text) in order; or the error's
    /// code and message.
    fn rename(&mut self, path: &Path, text: &str, needle: &str, nth: usize, to: &str) -> Result<Edits, (i32, String)> {
        let mut params = Client::at(path, text, needle, nth, 0);
        params["newName"] = json!(to);
        let r = self.request("textDocument/rename", params);
        let v = r.response_result.map_err(|e| (e.code, e.message))?;
        let mut out: Edits = Vec::new();
        for (uri, edits) in v["changes"].as_object().unwrap() {
            let file = place(&json!({ "uri": uri, "range": { "start": { "line": 0, "character": 0 } } })).0;
            let mut list: Vec<(u64, u64, u64, String)> = edits
                .as_array()
                .unwrap()
                .iter()
                .map(|e| {
                    let (s, end) = (&e["range"]["start"], &e["range"]["end"]);
                    assert_eq!(s["line"], end["line"], "an edit on one line");
                    let n = |v: &Value| v.as_u64().unwrap();
                    let new = e["newText"].as_str().unwrap().to_string();
                    (n(&s["line"]), n(&s["character"]), n(&end["character"]), new)
                })
                .collect();
            list.sort();
            out.push((file, list));
        }
        out.sort();
        Ok(out)
    }

    /// The labels and kinds of a completion answer.
    fn complete(&mut self, path: &Path, text: &str, needle: &str, nth: usize, offset: usize) -> Vec<(String, u64)> {
        let r = self.request("textDocument/completion", Client::at(path, text, needle, nth, offset));
        let v = r.response_result.unwrap();
        assert_eq!(v["isIncomplete"], json!(false));
        let items = v["items"].as_array().unwrap();
        items
            .iter()
            .map(|i| (i["label"].as_str().unwrap().to_string(), i["kind"].as_u64().unwrap()))
            .collect()
    }

    /// The Markdown of a hover; `None` for no hover.
    fn hover(&mut self, path: &Path, text: &str, needle: &str, nth: usize) -> Option<String> {
        let r = self.request("textDocument/hover", Client::at(path, text, needle, nth, 0));
        let v = r.response_result.unwrap();
        (!v.is_null()).then(|| v["contents"]["value"].as_str().unwrap().to_string())
    }
}

/// A location as (file name, 0-based line, column).
type Place = (String, u64, u64);

/// A rename's edits: per file name, (line, column, end column, new text).
type Edits = Vec<(String, Vec<(u64, u64, u64, String)>)>;

/// `text` with one file's edits of a rename applied.
fn apply(text: &str, edits: &[(u64, u64, u64, String)]) -> String {
    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    for (line, from, to, new) in edits.iter().rev() {
        let at = |n: u64| usize::try_from(n).unwrap();
        lines[at(*line)].replace_range(at(*from)..at(*to), new);
    }
    lines.join("\n")
}

fn place(loc: &Value) -> Place {
    let uri: lsp_types::Uri = loc["uri"].as_str().unwrap().parse().unwrap();
    let path = qb64rust_lsp::uri::to_path(&uri).unwrap();
    let start = &loc["range"]["start"];
    (
        path.file_name().unwrap().to_string_lossy().into_owned(),
        start["line"].as_u64().unwrap(),
        start["character"].as_u64().unwrap(),
    )
}

fn p(file: &str, line: u64, column: u64) -> Place {
    (file.to_string(), line, column)
}

/// The 0-based line and column of the `nth` occurrence of `needle` in `text` (ASCII), `offset` bytes into it.
fn position(text: &str, needle: &str, nth: usize, offset: usize) -> (usize, usize) {
    let at = text
        .match_indices(needle)
        .nth(nth)
        .unwrap_or_else(|| panic!("{needle} #{nth} not in the text"))
        .0
        + offset;
    let before = &text[..at];
    let line = before.matches('\n').count();
    let column = at - before.rfind('\n').map_or(0, |i| i + 1);
    (line, column)
}

/// The index of a few front-end programs, with every hover text, scope and body (design D1): variables of every
/// storage class, `SHARED`, labels of three bodies, user types with member arrays, constants.
#[test]
fn index_of_frontend_programs() {
    for name in [
        "proc_scopes.bas",
        "labels_bodies.bas",
        "member_arrays_typed.bas",
        "const_suffixed.bas",
    ] {
        let bytes = std::fs::read(repo().join("tests/frontend").join(name)).unwrap();
        let fe = frontend(name, bytes);
        let index = hover::symbol_index(&fe.map, &fe.program, &fe.diagnostics);
        insta::assert_snapshot!(format!("index_{}", name.trim_end_matches(".bas")), index.dump(&fe.map));
    }
}

static RUNS: AtomicUsize = AtomicUsize::new(0);

/// The driver's index, counting its runs.
fn counting_index(map: &SourceMap, parsed: &ParsedProgram, main: Option<&Path>, root: &Path) -> SymbolIndex {
    RUNS.fetch_add(1, Ordering::SeqCst);
    index_for_server(map, parsed, main, root)
}

/// "Two hovers, one run": the front end runs once for two requests on the same text, and again after an edit.
#[test]
fn two_hovers_one_run() {
    let dir = tempfile::tempdir().unwrap();
    let hooks = Hooks {
        index: counting_index,
        ..qb64rust_driver::server_hooks()
    };
    let mut c = Client::start_with(dir.path(), hooks);
    let p = dir.path().join("p.bas");
    let text = "x = 1\nPRINT x\n";
    c.open(&p, text);
    assert!(c.hover(&p, text, "x", 0).is_some());
    assert!(c.hover(&p, text, "x", 1).is_some());
    assert_eq!(RUNS.load(Ordering::SeqCst), 1);
    let text = "y = 1\nPRINT y\n";
    c.change(&p, text);
    assert!(c.hover(&p, text, "y", 1).is_some());
    assert_eq!(RUNS.load(Ordering::SeqCst), 2);
    c.shutdown();
}

/// The driver's index, half a second late for a program with `SLOW` in it.
fn slow_index(map: &SourceMap, parsed: &ParsedProgram, main: Option<&Path>, root: &Path) -> SymbolIndex {
    let bytes = &map.file(parsed.main().file).bytes;
    if bytes.windows(4).any(|w| w == b"SLOW") {
        std::thread::sleep(Duration::from_millis(500));
    }
    index_for_server(map, parsed, main, root)
}

/// "Edit while waiting": a request that waits for the index of a text that then changes is answered with
/// `ContentModified`; the next one gets the new text's index.
#[test]
fn edit_while_waiting() {
    let dir = tempfile::tempdir().unwrap();
    let hooks = Hooks {
        index: slow_index,
        ..qb64rust_driver::server_hooks()
    };
    let mut c = Client::start_with(dir.path(), hooks);
    let p = dir.path().join("p.bas");
    let text = "x = 1 ' SLOW\nPRINT x\n";
    c.open(&p, text);
    let id = c.send("textDocument/references", {
        let mut v = Client::at(&p, text, "x", 1, 0);
        v["context"] = json!({ "includeDeclaration": true });
        v
    });
    let hover = c.send("textDocument/hover", Client::at(&p, text, "x", 1, 0));
    c.change(&p, "x = 2\nPRINT x\n");
    for id in [id, hover] {
        let code = c.answer(&id).response_result.err().map(|e| e.code);
        assert_eq!(code, Some(CONTENT_MODIFIED));
    }
    let text = "x = 2\nPRINT x\n";
    assert!(c.hover(&p, text, "x", 1).is_some());
    c.shutdown();
}

static SLOW_RUNS: AtomicUsize = AtomicUsize::new(0);

/// [`slow_index`], counting its runs.
fn counting_slow_index(map: &SourceMap, parsed: &ParsedProgram, main: Option<&Path>, root: &Path) -> SymbolIndex {
    SLOW_RUNS.fetch_add(1, Ordering::SeqCst);
    slow_index(map, parsed, main, root)
}

/// An index job whose text changed before the worker started it is skipped (design D2): while the first job runs,
/// a second is sent and made stale; only the first and a third run.
#[test]
fn stale_index_job_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let hooks = Hooks {
        index: counting_slow_index,
        ..qb64rust_driver::server_hooks()
    };
    let mut c = Client::start_with(dir.path(), hooks);
    let p = dir.path().join("p.bas");
    let texts = ["x = 1 ' SLOW\nPRINT x\n", "x = 2 ' SLOW\nPRINT x\n", "x = 3\nPRINT x\n"];
    c.open(&p, texts[0]);
    let first = c.send("textDocument/hover", Client::at(&p, texts[0], "x", 1, 0));
    // The first job must have started, or under load the change makes it stale too and it is skipped.
    let deadline = Instant::now() + WAIT;
    while SLOW_RUNS.load(Ordering::SeqCst) == 0 {
        assert!(Instant::now() < deadline, "the first index job never started");
        std::thread::sleep(Duration::from_millis(5));
    }
    c.change(&p, texts[1]);
    let second = c.send("textDocument/hover", Client::at(&p, texts[1], "x", 1, 0));
    c.change(&p, texts[2]);
    for id in [first, second] {
        let code = c.answer(&id).response_result.err().map(|e| e.code);
        assert_eq!(code, Some(CONTENT_MODIFIED));
    }
    assert!(c.hover(&p, texts[2], "x", 1).is_some());
    assert_eq!(SLOW_RUNS.load(Ordering::SeqCst), 2);
    c.shutdown();
}

/// A cancelled request that waits for the index is answered `RequestCancelled` at once; the index is still built
/// for the next request.
#[test]
fn cancel_while_waiting() {
    let dir = tempfile::tempdir().unwrap();
    let hooks = Hooks {
        index: slow_index,
        ..qb64rust_driver::server_hooks()
    };
    let mut c = Client::start_with(dir.path(), hooks);
    let p = dir.path().join("p.bas");
    let text = "x = 1 ' SLOW\nPRINT x\n";
    c.open(&p, text);
    let id = c.send("textDocument/hover", Client::at(&p, text, "x", 1, 0));
    // `send` numbers the requests: the hover's is the last.
    c.notify("$/cancelRequest", json!({ "id": c.next }));
    let code = c.answer(&id).response_result.err().map(|e| e.code);
    assert_eq!(code, Some(-32800), "RequestCancelled");
    assert!(c.hover(&p, text, "x", 1).is_some());
    c.shutdown();
}

/// "Hover": the scenarios of the spec, a variable, a constant, a built-in, a built-in with a reference page, a
/// keyword, and a keyword without a page.
#[test]
fn hover_scenarios() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let p = dir.path().join("p.bas");
    let text = "CONST LIMIT = 10\na$ = \"hello\"\nx$ = LEFT$(a$, 2)\nFOR i = 1 TO LIMIT\nNEXT\nhealth = _CLAMP(health, 0, 100)\nKEY OFF\na\n\n' Counts *up*.\n'------\nREM to three\nSUB a\n    DIM n AS _UNSIGNED LONG\n    n = 3\nEND SUB\n";
    c.open(&p, text);
    let n = c.hover(&p, text, "n = 3", 0).unwrap();
    assert_eq!(n, "```qb64\nn AS _UNSIGNED LONG\n```\nLocal to `SUB a`.");
    let limit = c.hover(&p, text, "LIMIT", 1).unwrap();
    // An integer constant without a suffix is typed `_INTEGER64`, as QB64pe types it.
    assert_eq!(
        limit,
        "```qb64\nCONST LIMIT = 10\n```\nConstant, `_INTEGER64`, in the main module."
    );
    // "A procedure's comments": the comment lines above its header, a line of only signs left out.
    let a = c.hover(&p, text, "a\n\n", 0).unwrap();
    assert!(a.contains("SUB a"), "{a}");
    assert!(a.ends_with("\n\nCounts \\*up\\*\\.  \nto three"), "{a}");
    let left = c.hover(&p, text, "LEFT$", 0).unwrap();
    assert!(left.contains("Left$(STRING, LONG) AS STRING"), "{left}");
    assert!(
        left.ends_with("[Language reference](https://davidshq.github.io/qb64rust-website/docs/reference/left-str/)"),
        "{left}"
    );
    let clamp = c.hover(&p, text, "_CLAMP", 0).unwrap();
    assert!(clamp.contains("_Clamp("), "{clamp}");
    assert!(clamp.contains("holds a value between two bounds"), "{clamp}");
    let for_ = c.hover(&p, text, "FOR", 0).unwrap();
    assert!(for_.starts_with("`FOR` repeats statements"), "{for_}");
    // `TO` is covered on the page of `FOR`, whose sentence is not about it; `OFF` has no page.
    assert_eq!(c.hover(&p, text, "1 TO", 0), None);
    assert_eq!(c.hover(&p, text, "OFF", 0), None);
    c.shutdown();
}

/// "Quick fix for a language extension" (spec `editor/language-server`) on the error the compiler itself publishes
/// for `ENUM` in a file without the line, so that a change of the error's wording that breaks the fix fails here.
#[test]
fn quick_fix_of_the_compilers_error() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let p = dir.path().join("p.bas");
    c.open(&p, "ENUM Hue\nRed\nEND ENUM\n");
    let uri = from_path(&p);
    let r = c.request("qb64rust/check", json!({ "uri": uri }));
    assert!(r.response_result.is_ok());
    let published = c
        .notes
        .iter()
        .rev()
        .find(|n| n.method == "textDocument/publishDiagnostics" && n.params["uri"] == uri.as_str())
        .expect("the check's diagnostics")
        .params["diagnostics"]
        .clone();
    let error = published
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["range"]["start"]["line"] == 0)
        .unwrap_or_else(|| panic!("no error at `ENUM`: {published}"))
        .clone();
    let params = json!({
        "textDocument": { "uri": uri },
        "range": error["range"],
        "context": { "diagnostics": [error] },
    });
    let actions = c.request("textDocument/codeAction", params).response_result.unwrap();
    let fix = actions
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["kind"] == "quickfix")
        .unwrap_or_else(|| panic!("no quick fix: {actions}"));
    assert_eq!(fix["title"], "Add the line `$EXTENSIONS:ENUM`");
    assert_eq!(fix["edit"]["changes"][uri.as_str()][0]["newText"], "$EXTENSIONS:ENUM\n");
    c.shutdown();
}

/// "The language server uses the edition" (spec `compiler/editions`): in a folder whose `qb64rust.toml` holds
/// `edition = "next"`, an undeclared variable is an error of the check; with `explicit = false` too, it is not. An
/// unknown edition is the settings file's error, named with its line.
#[test]
fn undeclared_variable_in_a_next_project() {
    let root = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("p.bas");
    let uri = from_path(&p);
    let errors_of = |toml: &str, program: &str| {
        std::fs::write(dir.path().join("qb64rust.toml"), toml).unwrap();
        let mut c = Client::start(root.path());
        c.open(&p, program);
        assert!(
            c.request("qb64rust/check", json!({ "uri": uri }))
                .response_result
                .is_ok()
        );
        let published = c
            .notes
            .iter()
            .rev()
            .find(|n| n.method == "textDocument/publishDiagnostics" && n.params["uri"] == uri.as_str())
            .expect("the check's diagnostics")
            .params["diagnostics"]
            .clone();
        c.shutdown();
        published
            .as_array()
            .unwrap()
            .iter()
            .filter(|d| d["severity"] == 1)
            .map(|d| d["message"].as_str().unwrap_or("").to_string())
            .collect::<Vec<_>>()
    };
    let errors = |toml: &str| errors_of(toml, "x = 1\nPRINT x\n");
    let next = errors("[project]\nedition = \"next\"\n");
    assert!(
        next.iter().any(|m| m.contains("variable `x` (SINGLE) is not declared")),
        "{next:?}"
    );
    let off = errors("[project]\nedition = \"next\"\nexplicit = false\n");
    assert!(off.is_empty(), "{off:?}");
    // So is an unused label, whatever the table `[lints]` says.
    let label = errors_of(
        "[project]\nedition = \"next\"\n\n[lints]\nall = false\n",
        "again:\nPRINT 1\n",
    );
    assert!(
        label.iter().any(|m| m.starts_with("label `again` is never used")),
        "{label:?}"
    );
    // An edition this compiler does not know is the settings file's error, at its line.
    let bad = errors("[project]\nedition = \"2027\"\n");
    assert!(
        bad.iter()
            .any(|m| m.starts_with("qb64rust.toml:2: the value of `edition`")),
        "{bad:?}"
    );
}

/// "Answers from the document's program" (OpenSpec change `include-file-program`, task 5.3): an include file open
/// alone, whose program `main.bas` is on disk, gets the hover of a shared variable ("Shared variable"), its
/// definition in the main file, references in both files, and a rename that edits `main.bas` too.
#[test]
fn answers_from_the_program_of_an_include_file() {
    let dir = tempfile::tempdir().unwrap();
    let main_text = "DIM SHARED total AS LONG\n'$INCLUDE: 'lib.bm'\ntotal = 1\nbump\n";
    std::fs::write(dir.path().join("main.bas"), main_text).unwrap();
    let mut c = Client::start(dir.path());
    let lib = dir.path().join("lib.bm");
    let lib_text = "SUB bump\ntotal = total + 1\nEND SUB\n";
    c.open(&lib, lib_text);
    let main_uri = from_path(&dir.path().join("main.bas"));
    assert_eq!(c.program(&lib).as_deref(), Some(main_uri.as_str()));
    let h = c.hover(&lib, lib_text, "total", 0).expect("a hover");
    assert_eq!(h, "```qb64\ntotal AS LONG\n```\nShared by the main module.");
    assert_eq!(c.definition(&lib, lib_text, "total", 0), Some(p("main.bas", 0, 11)));
    let refs = c.references(&lib, lib_text, "total", 1, false);
    assert_eq!(refs, [p("main.bas", 2, 0), p("lib.bm", 1, 0), p("lib.bm", 1, 8)]);
    let edits = c.rename(&lib, lib_text, "total", 0, "score").unwrap();
    let files: Vec<&str> = edits.iter().map(|(f, _)| f.as_str()).collect();
    assert_eq!(files, ["lib.bm", "main.bas"]);
    assert_eq!(
        apply(main_text, &edits[1].1),
        "DIM SHARED score AS LONG\n'$INCLUDE: 'lib.bm'\nscore = 1\nbump\n"
    );
    assert_eq!(apply(lib_text, &edits[0].1), "SUB bump\nscore = score + 1\nEND SUB\n");
    c.shutdown();
}

/// `STATIC a(5)` in a SUB beside a shared static array of the name and type is the SUB's own array (`studies\39` row 4,
/// `DIVERGENCES-QB64PE.md` D-041), and hover follows that one answer: the SUB's uses name its array, the main
/// module's the shared one.
#[test]
fn hover_static_beside_shared() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let p = dir.path().join("p.bas");
    let text = "DIM SHARED a(3) AS LONG\na(1) = 7\ns\nSUB s\n    STATIC a(5) AS LONG\n    a(2) = 1\nEND SUB\n";
    c.open(&p, text);
    let inner = c.hover(&p, text, "a(2)", 0).unwrap();
    assert_eq!(inner, "```qb64\na() AS LONG\n```\nStatic in `SUB s`.");
    let outer = c.hover(&p, text, "a(1)", 0).unwrap();
    assert!(outer.contains("main module") && !outer.contains("SUB s"), "{outer}");
    c.shutdown();
}

/// "Across an include" and "Variable declared in an include": a variable declared in an included file on disk.
#[test]
fn across_an_include() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("lib.bi"),
        "' the library\r\nDIM SHARED total AS LONG\r\n",
    )
    .unwrap();
    let mut c = Client::start(dir.path());
    let main = dir.path().join("main.bas");
    let text = "'$INCLUDE:'lib.bi'\ntotal = 1\nPRINT total\n";
    c.open(&main, text);
    // By file (the main file first, then each included file as it was loaded) and offset.
    let with = c.references(&main, text, "total", 0, true);
    assert_eq!(with, [p("main.bas", 1, 0), p("main.bas", 2, 6), p("lib.bi", 1, 11)]);
    let without = c.references(&main, text, "total", 1, false);
    assert_eq!(without, [p("main.bas", 1, 0), p("main.bas", 2, 6)]);
    assert_eq!(c.definition(&main, text, "total", 1), Some(p("lib.bi", 1, 11)));
    c.shutdown();
}

/// "Two variables that differ by suffix", and "Local variable": `n` of the main module and of `SUB a` are apart.
#[test]
fn symbols_kept_apart() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "s$ = \"x\"\ns% = 1\nPRINT s$; s%\nn = 1\nt\nSUB t\n    n = 2\n    PRINT n\nEND SUB\n";
    c.open(&f, text);
    let refs = c.references(&f, text, "s$", 1, true);
    assert_eq!(refs, [p("p.bas", 0, 0), p("p.bas", 2, 6)]);
    assert_eq!(c.definition(&f, text, "n", 2), Some(p("p.bas", 6, 4)));
    assert_eq!(c.definition(&f, text, "n", 0), Some(p("p.bas", 3, 0)));
    // A procedure still from the parser, a name with no symbol nowhere.
    assert_eq!(c.definition(&f, text, "t\nSUB", 0), Some(p("p.bas", 5, 4)));
    assert_eq!(c.definition(&f, text, "PRINT", 0), None);
    c.shutdown();
}

/// A variable declared with its value, and two loops that declare a counter of the same name and type (OpenSpec
/// change `declare-with-value`): each counter is its own symbol, so its definition, references and rename stay in
/// its loop.
#[test]
fn declared_counters_kept_apart() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "$EXTENSIONS:DIMINIT\nDIM n AS LONG = 5\nFOR i AS INTEGER = 1 TO n\n    PRINT i\nNEXT\nFOR i AS INTEGER = 2 TO 3\n    PRINT i\nNEXT\n";
    c.open(&f, text);
    assert_eq!(c.definition(&f, text, "n\n", 0), Some(p("p.bas", 1, 4)));
    let n = c.hover(&f, text, "n AS", 0).unwrap();
    assert!(n.contains("n AS LONG"), "{n}");
    assert_eq!(c.definition(&f, text, "i\n", 0), Some(p("p.bas", 2, 4)));
    assert_eq!(c.definition(&f, text, "i\n", 1), Some(p("p.bas", 5, 4)));
    let i = c.hover(&f, text, "i\n", 1).unwrap();
    assert!(i.contains("i AS INTEGER"), "{i}");
    let refs = c.references(&f, text, "i\n", 1, true);
    assert_eq!(refs, [p("p.bas", 5, 4), p("p.bas", 6, 10)], "{refs:?}");
    let edits = c.rename(&f, text, "i\n", 0, "army").unwrap();
    let renamed = apply(text, &edits[0].1);
    assert!(
        renamed.contains("FOR army AS INTEGER = 1 TO n\n    PRINT army\n") && renamed.contains("FOR i AS INTEGER = 2"),
        "{renamed}"
    );
    c.shutdown();
}

/// A name in the braces of an interpolated string (OpenSpec change `string-interpolation`): its definition, its
/// references and a rename reach it as they reach the same name outside the string.
#[test]
fn name_in_an_interpolated_string() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "$EXTENSIONS:INTERPOLATION\ncount = 3\nPRINT $\"{count} items, {count * 2} \"\"{{count}}\"\"\"\n";
    c.open(&f, text);
    assert_eq!(c.definition(&f, text, "count}", 0), Some(p("p.bas", 1, 0)));
    let refs = c.references(&f, text, "count", 0, true);
    assert_eq!(
        refs,
        [p("p.bas", 1, 0), p("p.bas", 2, 9), p("p.bas", 2, 24)],
        "{refs:?}"
    );
    let edits = c.rename(&f, text, "count}", 0, "total").unwrap();
    let renamed = apply(text, &edits[0].1);
    assert!(
        renamed.ends_with("PRINT $\"{total} items, {total * 2} \"\"{{count}}\"\"\"\n"),
        "{renamed}"
    );
    c.shutdown();
}

/// "A FUNCTION and its result": the references of a FUNCTION, from its call or its result, are the header, the
/// assignment and the call, as a rename edits them.
#[test]
fn references_of_a_function() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "PRINT twice(2)\nFUNCTION twice (n)\n    twice = n * 2\nEND FUNCTION\n";
    c.open(&f, text);
    let all = [p("p.bas", 0, 6), p("p.bas", 1, 9), p("p.bas", 2, 4)];
    assert_eq!(c.references(&f, text, "twice", 0, true), all);
    assert_eq!(c.references(&f, text, "twice", 2, true), all);
    let without = c.references(&f, text, "twice", 0, false);
    assert_eq!(without, [p("p.bas", 0, 6), p("p.bas", 2, 4)]);
    c.shutdown();
}

/// The programs `tests/corpus/slice.list` names, each once (as `inputs.rs` reads the list).
fn slice_programs() -> Vec<String> {
    #[expect(clippy::disallowed_methods, reason = "a list of file names, not BASIC source")]
    let list = std::fs::read_to_string(repo().join("tests/corpus/slice.list")).unwrap();
    // Off Windows, the programs the corpus's Linux list marks as needing Windows (`m7-linux`, design D6).
    #[expect(clippy::disallowed_methods, reason = "a list of file names, not BASIC source")]
    let linux = std::fs::read_to_string(repo().join("tests/corpus/known.linux.list")).unwrap_or_default();
    let windows_only: Vec<&str> = linux
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(_, reason)| reason.starts_with("windows"))
        .map(|(name, _)| name.trim())
        .collect();
    let mut out: Vec<String> = Vec::new();
    for line in list.lines() {
        let line = line.split('#').next().unwrap().trim();
        if line.is_empty() {
            continue;
        }
        let (folder, file) = line.rsplit_once('/').unwrap_or(("", line));
        let program = match file.split_once('.') {
            Some((name, _script)) if folder.is_empty() => name.to_string(),
            Some((name, _script)) => format!("{folder}/{name}"),
            None => line.to_string(),
        };
        let skipped = !cfg!(windows) && windows_only.contains(&program.as_str());
        if !skipped && !out.contains(&program) {
            out.push(program);
        }
    }
    out
}

/// A slice program parsed as the server parses a document (its files beside it in `<name>.files\` when it has
/// some), with its index.
fn slice_indexed(program: &str) -> (Analysis, SymbolIndex) {
    let path = repo().join("tests/corpus").join(format!("{program}.bas"));
    let files = path.with_extension("files");
    let base = if files.is_dir() {
        files.join(path.file_name().unwrap())
    } else {
        path.clone()
    };
    let root = repo().join("tests/upstream/root");
    let main = OpenFile {
        uri: from_path(&base),
        bytes: std::fs::read(&path).unwrap().into(),
        encoding: Encoding::DEFAULT,
    };
    let a = analyze(
        "main",
        &main,
        &HashMap::new(),
        &root,
        Encoding::DEFAULT,
        no_project_defaults,
    );
    let index = index_for_server(&a.map, &a.parsed, Some(&base), &root);
    (a, index)
}

/// Design D4: for every use of a procedure or label in the main file of each slice program, the parser's definition,
/// where it finds one, is the index's. (Where it finds none, the server takes the index's: a procedure of a `DECLARE
/// LIBRARY` block, the target of `RESTORE` in a procedure or of `ON TIMER … GOSUB`.)
#[test]
fn parser_and_index_definitions_agree() {
    let mut differ = Vec::new();
    let mut n = 0;
    for program in slice_programs() {
        let (a, index) = slice_indexed(&program);
        let main = a.parsed.main().file;
        for e in &index.entries {
            if !matches!(e.kind, EntryKind::Procedure | EntryKind::Label) {
                continue;
            }
            for s in e.uses().filter(|s| s.file == main) {
                n += 1;
                let parser = definition::definition(&a, s.start);
                if parser.is_some_and(|d| d != e.def) {
                    let (l, c) = a.map.file(main).line_col(s.start);
                    differ.push(format!(
                        "{program}:{l}:{c} {}: parser {parser:?}, index {:?}",
                        e.name, e.def
                    ));
                }
            }
        }
    }
    assert!(n > 100, "only {n} uses");
    assert!(
        differ.is_empty(),
        "{} of {n} differ:\n{}",
        differ.len(),
        differ.join("\n")
    );
}

/// "Rename a variable": every use keeps its suffix and letter case aside, and nothing else changes; prepare gives
/// the name without its suffix.
#[test]
fn rename_a_variable() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "count% = 1\ncount% = count% + 1\nPRINT COUNT%; \"count%\"\n";
    c.open(&f, text);
    let r = c.request("textDocument/prepareRename", Client::at(&f, text, "count%", 1, 0));
    let range = r.response_result.unwrap();
    assert_eq!(range["start"], json!({ "line": 1, "character": 0 }));
    assert_eq!(range["end"], json!({ "line": 1, "character": 5 }));
    let edits = c.rename(&f, text, "count%", 2, "total").unwrap();
    assert_eq!(edits.len(), 1);
    assert_eq!(
        apply(text, &edits[0].1),
        "total% = 1\ntotal% = total% + 1\nPRINT total%; \"count%\"\n"
    );
    c.shutdown();
}

/// "Rename a procedure across files": the header in the included file and each call (and its `DECLARE`) in the
/// main file.
#[test]
fn rename_a_procedure_across_files() {
    let dir = tempfile::tempdir().unwrap();
    let lib = "SUB bump (n)\n    PRINT n\nEND SUB\n";
    std::fs::write(dir.path().join("lib.bm"), lib).unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("main.bas");
    let text = "DECLARE SUB bump (n)\nbump 1\nCALL bump(2)\n'$INCLUDE:'lib.bm'\n";
    c.open(&f, text);
    let edits = c.rename(&f, text, "bump", 1, "step_up").unwrap();
    assert_eq!(edits.len(), 2);
    assert_eq!(edits[0].0, "lib.bm");
    assert_eq!(apply(lib, &edits[0].1), "SUB step_up (n)\n    PRINT n\nEND SUB\n");
    assert_eq!(edits[1].0, "main.bas");
    assert_eq!(
        apply(text, &edits[1].1),
        "DECLARE SUB step_up (n)\nstep_up 1\nCALL step_up(2)\n'$INCLUDE:'lib.bm'\n"
    );
    c.shutdown();
}

/// "Rename refused": each case of the spec, with its message, and no edit.
#[test]
fn rename_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let refused = |r: Result<Edits, (i32, String)>| {
        let (code, msg) = r.expect_err("refused");
        assert_eq!(code, -32803, "RequestFailed: {msg}");
        msg
    };
    // "Program with an error".
    let f = dir.path().join("error.bas");
    let text = "y = 2\nPRINT y\nx$ = 1\n";
    c.open(&f, text);
    let msg = refused(c.rename(&f, text, "y", 1, "z"));
    assert!(msg.contains("error.bas, line 3"), "{msg}");
    // "Clash".
    let f = dir.path().join("clash.bas");
    let text = "a\nSUB a\n    i = 1: j = 2\n    PRINT i; j\nEND SUB\n";
    c.open(&f, text);
    let msg = refused(c.rename(&f, text, "i", 1, "j"));
    assert!(msg.contains("`j`"), "{msg}");
    // "Reserved word", a suffix, a built-in, a line number, no symbol.
    assert!(refused(c.rename(&f, text, "i", 1, "print")).contains("reserved"));
    assert!(refused(c.rename(&f, text, "i", 1, "k%")).contains("suffix"));
    assert!(refused(c.rename(&f, text, "i", 1, "chr")).contains("built-in"));
    assert!(refused(c.rename(&f, text, "PRINT", 0, "k")).contains("no name"));
    let f = dir.path().join("number.bas");
    let text = "10 PRINT 1\nGOTO 10\n";
    c.open(&f, text);
    assert!(refused(c.rename(&f, text, "10", 1, "k")).contains("line number"));
    c.shutdown();
}

/// A use in a file that `[project]` `exclude` matches refuses the whole rename, with a message naming the file; a
/// rename that changes no excluded file is made.
#[test]
fn rename_refused_in_an_excluded_file() {
    let root = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("qb64rust.toml"), "[project]\nexclude = [\"web\"]\n").unwrap();
    std::fs::create_dir(dir.path().join("web")).unwrap();
    std::fs::write(dir.path().join("web").join("lib.bi"), "DIM SHARED total AS LONG\n").unwrap();
    let mut c = Client::start(root.path());
    let f = dir.path().join("main.bas");
    let text = "'$INCLUDE:'web/lib.bi'\ntotal = 1\nx = 2\n";
    c.open(&f, text);
    let mut params = Client::at(&f, text, "total", 0, 0);
    params["newName"] = json!("sum");
    let msg = c
        .request("textDocument/rename", params)
        .response_result
        .unwrap_err()
        .message;
    assert_eq!(
        msg,
        "`lib.bi` is excluded by `qb64rust.toml`, and the rename would change it"
    );
    let edits = c.rename(&f, text, "x", 0, "y").unwrap();
    assert_eq!(edits.len(), 1, "{edits:?}");
    c.shutdown();
}

/// A use in a file under the compiler root refuses the rename; on Windows also when the root is spelled in another
/// letter case than the files' paths.
#[test]
fn rename_refused_under_the_root() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("lib.bi"), "DIM SHARED total AS LONG\n").unwrap();
    std::fs::create_dir(dir.path().join("prog")).unwrap();
    let mut roots = vec![dir.path().to_path_buf()];
    if cfg!(windows) {
        roots.push(PathBuf::from(dir.path().to_string_lossy().to_uppercase()));
    }
    for root in roots {
        let mut c = Client::start(&root);
        let f = dir.path().join("prog").join("main.bas");
        // Found from the main file's folder, so that its path is spelled as the main file's, not as the root.
        let text = "'$INCLUDE:'../lib.bi'\ntotal = 1\n";
        c.open(&f, text);
        let mut params = Client::at(&f, text, "total", 0, 0);
        params["newName"] = json!("sum");
        let r = c.request("textDocument/rename", params);
        let msg = r.response_result.unwrap_err().message;
        assert!(
            msg.contains("lib.bi, a file of the compiler's own"),
            "{}: {msg}",
            root.display()
        );
        c.shutdown();
    }
}

/// The driver's index, with the last use of the first symbol that has one dropped in a program with `dropped` in
/// it: a renamed program whose index misses a use.
fn dropping_index(map: &SourceMap, parsed: &ParsedProgram, main: Option<&Path>, root: &Path) -> SymbolIndex {
    let index = index_for_server(map, parsed, main, root);
    let bytes = &map.file(parsed.main().file).bytes;
    if !bytes.windows(7).any(|w| w.eq_ignore_ascii_case(b"dropped")) {
        return index;
    }
    let mut entries = index.entries.clone();
    if let Some(e) = entries.iter_mut().find(|e| !e.refs.is_empty()) {
        e.refs.pop();
    }
    SymbolIndex::new(entries, index.bodies.clone(), index.error.clone())
}

/// The check of the edit (design D5): a renamed program whose index differs refuses the rename.
#[test]
fn rename_refused_by_the_check_of_the_edit() {
    let dir = tempfile::tempdir().unwrap();
    let hooks = Hooks {
        index: dropping_index,
        ..qb64rust_driver::server_hooks()
    };
    let mut c = Client::start_with(dir.path(), hooks);
    let f = dir.path().join("p.bas");
    let text = "x = 1\nPRINT x\n";
    c.open(&f, text);
    let (_, msg) = c.rename(&f, text, "x", 0, "dropped").unwrap_err();
    assert!(msg.contains("would change the program"), "{msg}");
    assert!(c.rename(&f, text, "x", 0, "kept").is_ok());
    c.shutdown();
}

/// A program with a `$IF` branch that is not compiled: the rename is made, and a message says that branch was not
/// renamed. The server reads the program as compiled on the host, so the test names the host's branch (`m7-linux`).
#[test]
fn rename_with_an_inactive_branch() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let host = if cfg!(windows) { "WIN" } else { "LINUX" };
    let text = format!("x = 1\n$IF {host} THEN\nPRINT x\n$ELSE\nPRINT x + 1\n$END IF\n");
    let text = text.as_str();
    c.open(&f, text);
    let edits = c.rename(&f, text, "x", 0, "y").unwrap();
    assert_eq!(
        apply(text, &edits[0].1),
        format!("y = 1\n$IF {host} THEN\nPRINT y\n$ELSE\nPRINT x + 1\n$END IF\n")
    );
    let note = c.note("window/showMessage");
    assert!(note["message"].as_str().unwrap().contains("not compiled"), "{note}");
    c.shutdown();
}

/// The LSP numbers of the completion item kinds the tests look for.
const VARIABLE: u64 = 6;
const FUNCTION: u64 = 3;
const FIELD: u64 = 5;
const KEYWORD: u64 = 14;
const MODULE: u64 = 9;

/// "Local names in a SUB" and "Built-in spelling"; the procedures, constants and shared names seen in a SUB.
#[test]
fn completion_scenarios() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "CONST LIMIT = 3\nDIM SHARED total AS LONG\nouter = 1\na\nSUB a\n    inner = 2\n    x = _rg\nEND SUB\n";
    c.open(&f, text);
    // The first request finds no index and starts one; the hover waits for it.
    c.complete(&f, text, "_rg", 0, 3);
    assert!(c.hover(&f, text, "inner", 0).is_some());
    let items = c.complete(&f, text, "_rg", 0, 3);
    let has = |name: &str, kind: u64| items.iter().any(|(l, k)| l == name && *k == kind);
    assert!(has("inner", VARIABLE), "{items:?}");
    assert!(!items.iter().any(|(l, _)| l == "outer"), "outer is the main module's");
    assert!(has("total", VARIABLE) && has("a", FUNCTION));
    assert!(items.iter().any(|(l, _)| l == "LIMIT"));
    assert!(has("_RGB32", FUNCTION) && has("FOR", KEYWORD));
    // In the main module: `outer`, not `inner`.
    let items = c.complete(&f, text, "outer", 0, 0);
    assert!(items.iter().any(|(l, _)| l == "outer"));
    assert!(!items.iter().any(|(l, _)| l == "inner"));
    c.shutdown();
}

/// "A block's variables in completion" (OpenSpec change `next-declarations`), and definition, references and rename of
/// two variables of one name in two blocks.
#[test]
fn block_variables() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("qb64rust.toml"), "[project]\nedition = \"next\"\n").unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "FOR i AS LONG = 1 TO 3\n    DIM first AS LONG\n    DIM both AS LONG\n    both = first\nNEXT\nDO\n    \
                DIM second AS LONG\n    DIM both AS STRING\n    both = \"b\": second = 1\nLOOP\nPRINT 5\n";
    c.open(&f, text);
    // The hover waits for the index that the first request starts.
    c.complete(&f, text, "second = 1", 0, 0);
    assert!(c.hover(&f, text, "both", 0).unwrap().contains("LONG"));
    assert!(c.hover(&f, text, "both", 3).unwrap().contains("STRING"));
    let mut seen = |needle: &str| {
        let items = c.complete(&f, text, needle, 0, 0);
        ["i", "first", "second", "both"].map(|n| items.iter().any(|(l, _)| l == n))
    };
    assert_eq!(seen("both = first"), [true, true, false, true]);
    assert_eq!(seen("second = 1"), [false, false, true, true]);
    assert_eq!(seen("PRINT 5"), [false, false, false, false]);

    assert_eq!(c.definition(&f, text, "both", 3), Some(p("p.bas", 7, 8)));
    let ours = [p("p.bas", 2, 8), p("p.bas", 3, 4)];
    assert_eq!(c.references(&f, text, "both", 1, true), ours);
    // To a name that only the other block has, and to one of its own block.
    let edits = c.rename(&f, text, "both", 0, "second").unwrap();
    assert_eq!(edits[0].1.len(), 2, "{edits:?}");
    assert!(c.rename(&f, text, "both", 0, "first").is_err());
    c.shutdown();
}

/// Spec `editor/language-server`, the enums (OpenSpec change `extensions-switch-enum`, task 4.2): the outline and
/// folding, hover on a member, references and definition of a member named in another member's value and of an
/// enum from every place its name is written, the renames, and completion.
#[test]
fn enum_scenarios() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "$EXTENSIONS:ENUM\nENUM Level\n    Low\n    High = Low + 16\n    Top = High * 2\nEND ENUM\n\
                ENUM Side\n    None\n    Union\nEND ENUM\nDIM s AS Side, n AS LONG, x AS Level\nDIM cash(Side) AS LONG\n\
                x = Level.Low\ns = Side.Union\ns = Side(n)\nIF ENUMVALID(Side, n) THEN PRINT\n\
                FOR EACH s IN Side: NEXT\nSELECT CASE s\n    CASE Side.None\n    CASE ELSE\nEND SELECT\n\
                SUB Total (a(Side) AS LONG)\nEND SUB\nFUNCTION Other (y AS Side) RETURNS Side\n    Other = y\nEND FUNCTION\n";
    c.open(&f, text);
    // "Hover on a member" (here `Top = 32`) and on an enum.
    let top = c.hover(&f, text, "Top", 0).unwrap();
    assert_eq!(top, "```qb64\nLevel.Top = 32\n```\nMember of `ENUM Level`.");
    let side = c.hover(&f, text, "Side", 0).unwrap();
    assert!(
        side.contains("ENUM Side\n    None = 0\n    Union = 1\nEND ENUM"),
        "{side}"
    );
    let var = c.hover(&f, text, "s AS", 0).unwrap();
    assert!(var.contains("s AS Side"), "{var}");
    // "A member named in another member's value".
    let refs = c.references(&f, text, "Low", 0, true);
    assert_eq!(
        refs,
        [p("p.bas", 2, 4), p("p.bas", 3, 11), p("p.bas", 12, 10)],
        "{refs:?}"
    );
    assert_eq!(c.definition(&f, text, "Low +", 0), Some(p("p.bas", 2, 4)));
    // "Every place an enum's name is written": the block, AS, a dimension, `Side.Union`, `Side(n)`, `ENUMVALID`, `FOR
    // EACH`, `SELECT`'s `CASE`, a parameter's dimension, and both of the FUNCTION line.
    let refs = c.references(&f, text, "Side", 0, true);
    assert_eq!(refs.len(), 11, "{refs:?}");
    assert_eq!(c.definition(&f, text, "Side", 5), Some(p("p.bas", 6, 5)));
    // Rename: a member, a member in a value, an enum that declares arrays.
    let edits = c.rename(&f, text, "Low", 0, "Base").unwrap();
    let renamed = apply(text, &edits[0].1);
    assert!(
        renamed.contains("    Base\n    High = Base + 16\n") && renamed.contains("x = Level.Base\n"),
        "{renamed}"
    );
    let edits = c.rename(&f, text, "Side", 0, "Army").unwrap();
    let renamed = apply(text, &edits[0].1);
    assert!(
        renamed.contains("DIM cash(Army) AS LONG") && renamed.contains("SUB Total (a(Army) AS LONG)"),
        "{renamed}"
    );
    assert!(
        renamed.contains("FUNCTION Other (y AS Army) RETURNS Army") && renamed.contains("s = Army.Union"),
        "{renamed}"
    );
    // The outline: each enum with its members.
    let r = c.request(
        "textDocument/documentSymbol",
        json!({ "textDocument": { "uri": from_path(&f) } }),
    );
    let symbols = r.response_result.unwrap();
    let level = symbols
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == "Level")
        .unwrap();
    let children: Vec<&str> = level["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert_eq!(children, ["Low", "High", "Top"]);
    // Folding: the two blocks and the `FOR EACH` loop... which stands on one line, so the `SELECT` block.
    let r = c.request(
        "textDocument/foldingRange",
        json!({ "textDocument": { "uri": from_path(&f) } }),
    );
    let folds: Vec<(u64, u64)> = r
        .response_result
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["startLine"].as_u64().unwrap(), r["endLine"].as_u64().unwrap()))
        .collect();
    assert!(folds.contains(&(1, 4)) && folds.contains(&(6, 8)), "{folds:?}");
    c.shutdown();
}

/// Spec `editor/language-server`, "Enums in completion": the members after an enum's name and a dot, an enum's
/// members first in a `CASE` of a `SELECT CASE` over it, and the extension's words in the document's spelling only.
#[test]
fn enum_completion() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "$EXTENSIONS:ENUM\nENUM Hue\n    Red\n    Green\nEND ENUM\nDIM c AS Hue\nc = Hue.Red\n\
                SELECT CASE c\n    CASE Hue.Red\n    CASE ELSE\nEND SELECT\n";
    c.open(&f, text);
    assert!(c.hover(&f, text, "Hue.Red", 0).is_some());
    let mut items = c.complete(&f, text, "Hue.Red", 0, 4);
    items.sort();
    assert_eq!(items, [("Green".to_string(), 20), ("Red".to_string(), 20)]);
    let items = c.complete(&f, text, "CASE Hue", 0, 5);
    let first: Vec<&str> = items.iter().take(2).map(|(l, _)| l.as_str()).collect();
    assert_eq!(first, ["Hue.Red", "Hue.Green"], "{items:?}");
    let items = c.complete(&f, text, "c = Hue", 0, 4);
    assert_eq!(items[0].0, "Hue.Red", "after `=` of a variable of the enum: {items:?}");
    assert!(items.iter().any(|(l, k)| l == "ENUM" && *k == KEYWORD), "{items:?}");
    assert!(items.iter().any(|(l, _)| l == "ENUMNAME$"), "{items:?}");
    // The underscore spelling, and none with the extension off.
    let g = dir.path().join("q.bas");
    let text = "$EXTENSIONS:_ENUM\nx = 1\n";
    c.open(&g, text);
    assert!(c.hover(&g, text, "x", 0).is_some());
    let items = c.complete(&g, text, "x", 0, 0);
    assert!(
        items.iter().any(|(l, _)| l == "_ENUM") && items.iter().any(|(l, _)| l == "_ENUMVALID"),
        "{items:?}"
    );
    assert!(!items.iter().any(|(l, k)| l == "ENUM" && *k == KEYWORD), "{items:?}");
    let h = dir.path().join("r.bas");
    let text = "y = 1\n";
    c.open(&h, text);
    assert!(c.hover(&h, text, "y", 0).is_some());
    let items = c.complete(&h, text, "y", 0, 0);
    assert!(!items.iter().any(|(l, _)| l == "ENUM" || l == "_ENUM"), "{items:?}");
    c.shutdown();
}

/// A `TRY` block in the editor (OpenSpec change `try-catch`, design D9): the hover of its words, and the words among
/// the completions in the document's spelling only.
#[test]
fn a_try_block_in_the_editor() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "$EXTENSIONS:TRYCATCH\nTRY\n    x = 1\nCATCH\n    PRINT ERR\nFINALLY\n    CLOSE\nEND TRY\n";
    c.open(&f, text);
    let hover = c.hover(&f, text, "TRY\n    x", 0).expect("a hover of TRY");
    assert!(hover.contains("runs statements that may fail"), "{hover}");
    let hover = c.hover(&f, text, "CATCH\n    P", 0).expect("a hover of CATCH");
    assert!(hover.contains("starts the second part"), "{hover}");
    let hover = c.hover(&f, text, "FINALLY\n    C", 0).expect("a hover of FINALLY");
    assert!(hover.contains("starts the last part"), "{hover}");
    let items = c.complete(&f, text, "x = 1", 0, 0);
    for word in ["TRY", "CATCH", "FINALLY"] {
        assert!(
            items.iter().any(|(l, k)| l == word && *k == KEYWORD),
            "{word}: {items:?}"
        );
    }
    let g = dir.path().join("q.bas");
    let text = "$EXTENSIONS:_TRYCATCH\ny = 1\n";
    c.open(&g, text);
    assert!(c.hover(&g, text, "y", 0).is_some());
    let items = c.complete(&g, text, "y", 0, 0);
    for word in ["_TRY", "_CATCH", "_FINALLY"] {
        assert!(items.iter().any(|(l, _)| l == word), "{word}: {items:?}");
        assert!(!items.iter().any(|(l, _)| l == &word[1..]), "{word}: {items:?}");
    }
    c.shutdown();
}

/// Shared records in the editor (OpenSpec change `ref-type`, design D11): the hover of a `REF TYPE`, of a `TYPE`
/// beside it, of a field and of a variable; definition, references and rename of a field and of a type, `NEW`'s
/// names among them; the fields offered inside `NEW Side(` and after a variable's dot, and the words.
#[test]
fn shared_records_in_the_editor() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "$EXTENSIONS:REFTYPES, COLLECTIONS, DIMINIT\nREF TYPE Side\n    cash AS LONG\n    ally AS Side OR NOTHING\nEND TYPE\n\
                TYPE Spot\n    x AS LONG\nEND TYPE\nDIM s AS Side = NEW Side(cash = 5)\nDIM t AS Side OR NOTHING, l AS LIST OF Side\nDIM p AS Spot\n\
                s.ally = NEW Side(cash = 7)\nPRINT s.cash; p.x\nt = s\n";
    c.open(&f, text);
    assert_eq!(
        c.hover(&f, text, "Side", 0).unwrap(),
        "```qb64\nREF TYPE Side\n    cash AS LONG\n    ally AS Side OR NOTHING\nEND TYPE\n```\n\
         Shared record: after `b = a`, `a` and `b` refer to the same one."
    );
    assert_eq!(
        c.hover(&f, text, "Spot", 0).unwrap(),
        "```qb64\nTYPE Spot\n    x AS LONG\nEND TYPE\n```\nRecord, copied: `b = a` gives `b` a copy of its own."
    );
    let field = "```qb64\nSide.cash AS LONG\n```\nField of `REF TYPE Side`.";
    assert_eq!(c.hover(&f, text, "cash = 5", 0).unwrap(), field);
    let var = c.hover(&f, text, "t AS Side", 0).unwrap();
    assert!(var.contains("t AS Side OR NOTHING"), "{var}");

    assert_eq!(c.definition(&f, text, "cash; p", 0), Some(p("p.bas", 2, 4)));
    let refs = c.references(&f, text, "cash", 0, true);
    assert_eq!(
        refs,
        [
            p("p.bas", 2, 4),
            p("p.bas", 8, 25),
            p("p.bas", 11, 18),
            p("p.bas", 12, 8)
        ],
        "{refs:?}"
    );
    let edits = c.rename(&f, text, "cash", 0, "gold").unwrap();
    let renamed = apply(text, &edits[0].1);
    assert!(
        renamed.contains("NEW Side(gold = 5)") && renamed.contains("PRINT s.gold; p.x"),
        "{renamed}"
    );
    let edits = c.rename(&f, text, "Side", 0, "Army").unwrap();
    let renamed = apply(text, &edits[0].1);
    assert!(
        !renamed.contains("Side") && renamed.contains("DIM s AS Army = NEW Army(cash = 5)"),
        "{renamed}"
    );

    let fields = [("ally".to_string(), FIELD), ("cash".to_string(), FIELD)];
    let mut items = c.complete(&f, text, "cash = 5", 0, 0);
    items.sort();
    assert_eq!(items, fields);
    let mut items = c.complete(&f, text, "s.cash", 0, 2);
    items.sort();
    assert_eq!(items, fields);
    let items = c.complete(&f, text, "t = s", 0, 4);
    for word in ["REF TYPE", "NEW", "NOTHING"] {
        assert!(
            items.iter().any(|(l, k)| l == word && *k == KEYWORD),
            "{word}: {items:?}"
        );
    }
    c.shutdown();
}

/// Design D7: after `p.` for a variable of a user type, that type's members alone; after a dot on anything else,
/// nothing.
#[test]
fn completion_of_members() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "TYPE pt\n    x AS LONG\n    y AS LONG\nEND TYPE\nTYPE other\n    z AS LONG\nEND TYPE\nDIM p AS pt\nn = 1\np.x = 1\nPRINT n.\n";
    c.open(&f, text);
    assert!(c.hover(&f, text, "p.x", 0).is_some());
    let mut items = c.complete(&f, text, "p.x", 0, 2);
    items.sort();
    assert_eq!(items, [("x".to_string(), FIELD), ("y".to_string(), FIELD)]);
    assert_eq!(c.complete(&f, text, "n.", 0, 2), []);
    c.shutdown();
}

/// "Completion" with no index for the current text: the last index's names; the next index has the new ones.
#[test]
fn completion_from_the_last_index() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "first = 1\nPRINT fi\n";
    c.open(&f, text);
    assert!(c.hover(&f, text, "first", 0).is_some());
    let text = "first = 1\nsecond = 2\nPRINT fi\n";
    c.change(&f, text);
    let items = c.complete(&f, text, "fi\n", 0, 2);
    assert!(items.iter().any(|(l, _)| l == "first"));
    assert!(!items.iter().any(|(l, _)| l == "second"));
    assert!(c.hover(&f, text, "second", 0).is_some());
    let items = c.complete(&f, text, "fi\n", 0, 2);
    assert!(items.iter().any(|(l, _)| l == "second"));
    c.shutdown();
}

/// Symbols of the slice programs a rename misses or refuses wrongly, each with its reason (task 4.3): none.
const KNOWN_RENAME_MISSES: &[(&str, &str)] = &[];

/// The refusals a rename of every symbol meets on purpose: a line number, a procedure of a `DECLARE LIBRARY` block,
/// a name used in QB64pe's own files, one of QB64pe's constants.
fn refused_on_purpose(msg: &str) -> bool {
    [
        "line number",
        "DECLARE LIBRARY",
        "compiler's own",
        "QB64pe's own constants",
    ]
    .iter()
    .any(|m| msg.contains(m))
}

/// Task 4.3: each symbol of each slice program renamed to a fresh name is accepted by the index's checks (design
/// D5), and the program with every symbol renamed at once has no error and the same typed dump, names aside: no
/// use is missing from the table. About 3 s in a debug build (2026-10-25).
#[test]
fn rename_every_symbol_of_the_slice_programs() {
    let root = repo().join("tests/upstream/root");
    let bare = |name: &str| {
        let b = name.as_bytes();
        let end = b
            .iter()
            .position(|c| !(c.is_ascii_alphanumeric() || *c == b'_' || *c == b'.'))
            .unwrap_or(b.len());
        name[..end].to_ascii_uppercase()
    };
    let mut failures = Vec::new();
    let mut renamed = 0;
    for program in slice_programs() {
        let (analysis, index) = slice_indexed(&program);
        let ix = Indexed { analysis, index };
        let mut edits: Vec<(Span, String)> = Vec::new();
        let mut back: Vec<(String, String)> = Vec::new();
        let mut done = Vec::new();
        for (i, e) in ix.index.entries.iter().enumerate() {
            // The first letter kept, which a `DEFtype` may give a type, with the `_`s before it.
            let lead = e.name.bytes().take_while(|&b| b == b'_').count() + 1;
            let fresh = format!("{}zq{i:05}z", &e.name[..lead]);
            if done.contains(&i) || KNOWN_RENAME_MISSES.iter().any(|(p, n)| *p == program && *n == e.name) {
                continue;
            }
            done.extend(e.twin);
            match rename::plan_entry(&ix, i, &fresh, &root) {
                Ok(plan) => {
                    edits.extend(plan.edits.iter().map(|&s| (s, fresh.clone())));
                    back.push((fresh.to_ascii_uppercase(), bare(&e.name)));
                    renamed += 1;
                }
                Err(msg) if refused_on_purpose(&msg) => {}
                Err(msg) => failures.push(format!("{program} {}: refused: {msg}", e.name)),
            }
        }
        // The program with every rename at once.
        edits.sort_by_key(|(s, _)| (s.file, s.start));
        if let Some(w) = edits
            .windows(2)
            .find(|w| w[0].0.file == w[1].0.file && w[0].0.end > w[1].0.start)
        {
            failures.push(format!("{program}: two renames overlap at {:?}", w[1].0));
            continue;
        }
        let a = &ix.analysis;
        let mut open: HashMap<String, OpenFile> = HashMap::new();
        for (file, f) in a.map.files() {
            let mine: Vec<&(Span, String)> = edits.iter().filter(|(s, _)| s.file == file).collect();
            if mine.is_empty() {
                continue;
            }
            let mut bytes = Vec::with_capacity(f.bytes.len());
            let mut at = 0;
            for (s, name) in mine {
                bytes.extend_from_slice(&f.bytes[at..s.start as usize]);
                bytes.extend_from_slice(name.as_bytes());
                at = s.end as usize;
            }
            bytes.extend_from_slice(&f.bytes[at..]);
            let info = a.info(file);
            let file = OpenFile {
                uri: info.uri.clone(),
                bytes: bytes.into(),
                encoding: Encoding::DEFAULT,
            };
            open.insert(info.key.clone(), file);
        }
        let main_info = a.info(a.parsed.main().file);
        let main = open.get(&main_info.key).cloned().unwrap_or_else(|| OpenFile {
            uri: main_info.uri.clone(),
            bytes: a.map.file(a.parsed.main().file).bytes.clone(),
            encoding: Encoding::DEFAULT,
        });
        let new = analyze(
            &main_info.key,
            &main,
            &open,
            &root,
            Encoding::DEFAULT,
            no_project_defaults,
        );
        let path = qb64rust_lsp::uri::to_path(&main_info.uri).unwrap();
        let disk = Some((path.as_path(), root.as_path()));
        let off = qb64rust_base::fixes::Fixes::OFF;
        let (before, _) = check_program(&a.map, &a.parsed, disk, off);
        let (after, diagnostics) = check_program(&new.map, &new.parsed, disk, off);
        if diagnostics.has_errors() {
            let first = diagnostics.errors().next().unwrap();
            failures.push(format!(
                "{program}: the renamed program has an error: {}",
                first.render(&new.map)
            ));
            continue;
        }
        let mut dump = qb64rust_sema::dump_typed(&after);
        // The longest fresh names first cannot matter: they all have the same length.
        for (fresh, old) in &back {
            dump = dump.replace(fresh.as_str(), old);
        }
        let expected = qb64rust_sema::dump_typed(&before);
        if dump != expected {
            let (old, new) = expected
                .lines()
                .zip(dump.lines())
                .find(|(a, b)| a != b)
                .unwrap_or(("(end)", "(end)"));
            failures.push(format!("{program}: the typed dump differs: `{old}` became `{new}`"));
        }
    }
    assert!(renamed > 1000, "only {renamed} renames");
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The module `words.bas` of the module tests: it exports `Tidy` and `Pad` and hides `Strip`.
const WORDS_MODULE: &str = "$EXTENSIONS:MODULES\nMODULE Words\nEXPORT Tidy, Pad\nFUNCTION Strip$ (s AS STRING)\n    Strip$ = LTRIM$(RTRIM$(s))\nEND FUNCTION\nFUNCTION Tidy$ (s AS STRING)\n    Tidy$ = \"[\" + Strip$(s) + \"]\"\nEND FUNCTION\nFUNCTION Pad$ (s AS STRING)\n    Pad$ = \" \" + s\nEND FUNCTION\n";

/// The program of the module tests: it imports `Words`, calls `Words.Tidy$` twice and `Tidy$` bare.
const WORDS_MAIN: &str = "$EXTENSIONS:MODULES\nIMPORT Words\nIMPORT Tidy FROM Words\nPRINT Words.Tidy$(\"a\")\nPRINT Words.Tidy$(\"b\")\nPRINT Tidy$(\"c\")\n";

/// The messages of the errors that `qb64rust/check` publishes for `path`.
fn checked_errors(c: &mut Client, path: &Path) -> Vec<String> {
    let uri = from_path(path);
    assert!(
        c.request("qb64rust/check", json!({ "uri": uri }))
            .response_result
            .is_ok()
    );
    let published = c
        .notes
        .iter()
        .rev()
        .find(|n| n.method == "textDocument/publishDiagnostics" && n.params["uri"] == uri.as_str())
        .expect("the check's diagnostics")
        .params["diagnostics"]
        .clone();
    published
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["severity"] == 1)
        .map(|d| {
            format!(
                "{}: {}",
                d["range"]["start"]["line"],
                d["message"].as_str().unwrap_or("")
            )
        })
        .collect()
}

/// "Modules in hover, definition and references" (OpenSpec change `modules`, spec `editor/language-server`).
#[test]
fn module_hover_definition_references() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("words.bas"), WORDS_MODULE).unwrap();
    std::fs::write(dir.path().join("main.bas"), WORDS_MAIN).unwrap();
    let mut c = Client::start(dir.path());
    let main = dir.path().join("main.bas");
    c.open(&main, WORDS_MAIN);
    let h = c.hover(&main, WORDS_MAIN, "Words", 0).expect("a hover on the module");
    assert!(h.contains("MODULE Words") && h.contains("words.bas"), "{h}");
    let h = c.hover(&main, WORDS_MAIN, "Tidy$", 0).expect("a hover on the export");
    assert_eq!(
        h,
        "```qb64\nFUNCTION Tidy$ (s AS STRING) AS STRING\n```\nIn module `Words`."
    );
    // "Definition across files", from a qualified and a bare use, and from the module's name.
    assert_eq!(c.definition(&main, WORDS_MAIN, "Tidy$", 0), Some(p("words.bas", 6, 9)));
    assert_eq!(c.definition(&main, WORDS_MAIN, "Tidy$", 2), Some(p("words.bas", 6, 9)));
    assert_eq!(c.definition(&main, WORDS_MAIN, "Words", 0), Some(p("words.bas", 1, 7)));
    // "References from the module".
    let words = dir.path().join("words.bas");
    c.open(&words, WORDS_MODULE);
    let refs = c.references(&words, WORDS_MODULE, "Tidy$", 0, true);
    assert!(refs.contains(&p("words.bas", 6, 9)), "{refs:?}");
    assert!(refs.contains(&p("main.bas", 3, 12)), "{refs:?}");
    assert!(refs.contains(&p("main.bas", 4, 12)), "{refs:?}");
    c.shutdown();
}

/// "The program of a module file": a module opened alone gets no diagnostic, and an error in it is reported.
#[test]
fn module_opened_alone() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("words.bas"), WORDS_MODULE).unwrap();
    let mut c = Client::start(dir.path());
    let words = dir.path().join("words.bas");
    c.open(&words, WORDS_MODULE);
    let errors = checked_errors(&mut c, &words);
    assert!(errors.is_empty(), "{errors:?}");
    // "An error in a module": the module cannot see the program's `SUB Note`, with or without the program open.
    let broken = WORDS_MODULE.replace("    Pad$ = \" \" + s\n", "    Note\n    Pad$ = \" \" + s\n");
    let main_text = format!("{WORDS_MAIN}SUB Note\nEND SUB\n");
    std::fs::write(dir.path().join("main.bas"), &main_text).unwrap();
    c.change(&words, &broken);
    let errors = checked_errors(&mut c, &words);
    assert!(errors.len() == 1 && errors[0].starts_with("10: "), "{errors:?}");
    let main = dir.path().join("main.bas");
    c.open(&main, &main_text);
    let errors = checked_errors(&mut c, &words);
    assert!(errors.len() == 1 && errors[0].starts_with("10: "), "{errors:?}");
    c.shutdown();
}

/// The standard module `Text` in the editor (OpenSpec change `utf8-strings`, task 5.2), which no folder holds:
/// completion after `Text.` gives its eleven exports and not its hidden `Bytes$`, hover on `Text.Count` names the
/// function and its module, and signature help in `Text.Left$(` gives its parameters, as for a module of the user's.
#[test]
fn standard_module_features() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let main = dir.path().join("main.bas");
    let text = "$EXTENSIONS:MODULES\nIMPORT Text\nn = Text.Count(\"ab\")\nPRINT Text.Left$(\"ab\", 1)\nPRINT Text.\n";
    c.open(&main, text);
    let h = c.hover(&main, text, "Count", 0).expect("a hover on the export");
    assert!(h.contains("FUNCTION Count") && h.contains("In module `Text`"), "{h}");
    // Go to definition has no file to open (a `SOMEDAY.md` row); references give only the program's own uses, and a
    // rename is refused.
    assert_eq!(c.definition(&main, text, "Count", 0), None);
    assert_eq!(c.references(&main, text, "Count", 0, true), [p("main.bas", 2, 9)]);
    let whole = "$EXTENSIONS:MODULES\nIMPORT Text\nn = Text.Count(\"ab\")\n";
    c.change(&main, whole);
    assert!(c.hover(&main, whole, "n", 0).is_some());
    let (_, msg) = c.rename(&main, whole, "Count", 0, "Length").expect_err("refused");
    assert_eq!(
        msg,
        "`Count` is a name of the standard module `Text`, which is part of the compiler"
    );
    c.change(&main, text);
    let mut items = c.complete(&main, text, "Text.\n", 0, 5);
    items.sort();
    let labels: Vec<&str> = items.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Char$",
            "Code",
            "Codes",
            "Count",
            "Cp437ToUtf8$",
            "FromCodes$",
            "Left$",
            "Mid$",
            "Right$",
            "Utf8ToCp437$",
            "Valid"
        ]
    );
    let (line, character) = position(text, "\"ab\", 1", 0, 6);
    let params =
        json!({ "textDocument": { "uri": from_path(&main) }, "position": { "line": line, "character": character } });
    // Signature help answers at once from the last parse: the outline waits for it.
    c.request(
        "textDocument/documentSymbol",
        json!({ "textDocument": { "uri": from_path(&main) } }),
    );
    let help = c.request("textDocument/signatureHelp", params).response_result.unwrap();
    assert!(
        help["signatures"][0]["label"].as_str().unwrap().contains("Left$"),
        "{help}"
    );
    assert_eq!(help["activeParameter"], 1, "{help}");
    c.shutdown();
}

/// Spec `language/unicode-strings`, "A character outside code page 437 in the editor": the check of a document whose
/// settings file holds `strings = "utf-8"` gives no error for `PRINT "日"`; without the key it gives one.
#[test]
fn utf8_strings_in_the_editor() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("qb64rust.toml"), "[project]\nstrings = \"utf-8\"\n").unwrap();
    let mut c = Client::start(dir.path());
    let main = dir.path().join("main.bas");
    c.notify(
        "qb64rust/documentEncoding",
        json!({ "uri": from_path(&main), "encoding": "utf8" }),
    );
    c.open(&main, "PRINT \"日\"\n");
    let errors = checked_errors(&mut c, &main);
    assert!(errors.is_empty(), "{errors:?}");
    let other = dir.path().join("sub");
    std::fs::create_dir(&other).unwrap();
    std::fs::write(other.join("qb64rust.toml"), "[project]\n").unwrap();
    let plain = other.join("plain.bas");
    c.notify(
        "qb64rust/documentEncoding",
        json!({ "uri": from_path(&plain), "encoding": "utf8" }),
    );
    c.open(&plain, "'$ENCODING:UTF8\nPRINT \"日\"\n");
    let errors = checked_errors(&mut c, &plain);
    assert_eq!(errors.len(), 1, "{errors:?}");
    c.shutdown();
}

/// "Renaming across modules" (OpenSpec change `modules`, spec `editor/language-server`).
#[test]
fn module_rename() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("words.bas"), WORDS_MODULE).unwrap();
    let mut c = Client::start(dir.path());
    let main = dir.path().join("main.bas");
    c.open(&main, WORDS_MAIN);
    // "An exported FUNCTION".
    let edits = c.rename(&main, WORDS_MAIN, "Tidy$", 0, "Clean").unwrap();
    let files: Vec<&str> = edits.iter().map(|(f, _)| f.as_str()).collect();
    assert_eq!(files, ["main.bas", "words.bas"]);
    assert_eq!(
        apply(WORDS_MAIN, &edits[0].1),
        "$EXTENSIONS:MODULES\nIMPORT Words\nIMPORT Clean FROM Words\nPRINT Words.Clean$(\"a\")\nPRINT Words.Clean$(\"b\")\nPRINT Clean$(\"c\")\n"
    );
    let module = apply(WORDS_MODULE, &edits[1].1);
    assert!(module.contains("EXPORT Clean, Pad\n"), "{module}");
    assert!(
        module.contains("FUNCTION Clean$ (s AS STRING)\n    Clean$ = "),
        "{module}"
    );
    // "A module's name".
    let (code, msg) = c.rename(&main, WORDS_MAIN, "Words", 0, "Texts").expect_err("refused");
    assert_eq!(code, -32803, "{msg}");
    assert!(msg.contains("also its file's name"), "{msg}");
    // An alias is not a file's name, and is renamed with each use.
    let text = "$EXTENSIONS:MODULES\nIMPORT Words AS W\nPRINT W.Tidy$(\"a\"); W.Pad$(\"b\")\n";
    c.change(&main, text);
    let edits = c.rename(&main, text, "W.Tidy", 0, "T").unwrap();
    assert_eq!(edits.len(), 1);
    assert_eq!(
        apply(text, &edits[0].1),
        "$EXTENSIONS:MODULES\nIMPORT Words AS T\nPRINT T.Tidy$(\"a\"); T.Pad$(\"b\")\n"
    );
    c.shutdown();
}

/// "Modules in completion" (OpenSpec change `modules`, spec `editor/language-server`).
#[test]
fn module_completion() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("words.bas"), WORDS_MODULE).unwrap();
    std::fs::write(dir.path().join("lists.bas"), "$EXTENSIONS:MODULES\nMODULE Lists\n").unwrap();
    let mut c = Client::start(dir.path());
    let main = dir.path().join("main.bas");
    // "After the module's name".
    let text = format!("{WORDS_MAIN}PRINT Words.\n");
    c.open(&main, &text);
    assert!(c.hover(&main, &text, "Words", 0).is_some());
    let mut items = c.complete(&main, &text, "Words.\n", 0, 6);
    items.sort();
    assert_eq!(items, [("Pad$".to_string(), FUNCTION), ("Tidy$".to_string(), FUNCTION)]);
    // Elsewhere: the module's name, the export imported bare, the feature's words; not the module's other names.
    let items = c.complete(&main, &text, "PRINT Tidy", 0, 6);
    let labels: Vec<&str> = items.iter().map(|(l, _)| l.as_str()).collect();
    for want in ["Words", "Tidy$", "MODULE", "EXPORT", "IMPORT", "FROM"] {
        assert!(labels.contains(&want), "{want}: {labels:?}");
    }
    assert!(
        !labels.iter().any(|l| l.starts_with("Strip") || l.starts_with("Pad")),
        "{labels:?}"
    );
    // In an `EXPORT` line, the module's own names.
    let words = dir.path().join("words.bas");
    c.open(&words, WORDS_MODULE);
    assert!(c.hover(&words, WORDS_MODULE, "Tidy$", 0).is_some());
    let mut items = c.complete(&words, WORDS_MODULE, "Tidy, Pad", 0, 6);
    items.sort();
    let want = ["Pad", "Strip", "Tidy"].map(|l| (l.to_string(), FUNCTION));
    assert_eq!(items, want);
    // "After IMPORT", and after `FROM`.
    let text = "$EXTENSIONS:MODULES\nIMPORT \nIMPORT Tidy FROM \n";
    c.change(&main, text);
    let _ = c.hover(&main, text, "Tidy", 0);
    for (needle, offset) in [("IMPORT \n", 7), ("FROM \n", 5)] {
        let mut items = c.complete(&main, text, needle, 0, offset);
        items.sort();
        assert_eq!(items, [("Lists".to_string(), MODULE), ("Words".to_string(), MODULE)]);
    }
    // No module words without the feature.
    let plain = dir.path().join("plain.bas");
    let text = "y = 1\n";
    c.open(&plain, text);
    assert!(c.hover(&plain, text, "y", 0).is_some());
    let items = c.complete(&plain, text, "y", 0, 0);
    assert!(!items.iter().any(|(l, _)| l == "MODULE" || l == "IMPORT"), "{items:?}");
    c.shutdown();
}

const METHOD: u64 = 2;

/// Spec `editor/language-server`, "Collections in completion", "Collections in hover" and "Collection variables in
/// definition, references and rename" (OpenSpec change `lists-and-maps`, task 6.2).
#[test]
fn collection_features() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "$EXTENSIONS:COLLECTIONS\nTYPE Team\n    members AS LIST OF STRING\nEND TYPE\n\
                TYPE Club\n    members AS LONG\nEND TYPE\n\
                DIM names AS LIST OF STRING, ages AS MAP OF STRING TO LONG, t AS Team, k AS Club\n\
                DIM ts(2) AS Team\n\
                names.Add \"x\"\nnames.Insert 0, \"a\"\nPRINT names[0]; ages.Count\nt.members.Add \"y\"\n\
                ts(1).members.Add \"z\"\nk.members = 2 ' k.members. and t.members.\nn = 1\n";
    c.open(&f, text);
    // Hover on a variable (which waits for the index) and on an operation.
    let h = c.hover(&f, text, "ages.Count", 0).expect("a hover on the map");
    assert!(h.contains("ages AS MAP OF STRING TO LONG"), "{h}");
    let h = c.hover(&f, text, "Insert", 0).expect("a hover on the operation");
    assert!(h.contains("Insert index, value AS STRING"), "{h}");
    assert!(h.contains("before the item at the index"), "{h}");
    // Completion after a list, a map and a member that is a list, and the type words where the feature is on.
    let items = c.complete(&f, text, "names.Add", 0, 6);
    let labels: Vec<&str> = items.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Add",
            "Insert",
            "Remove",
            "Clear",
            "Count",
            "Find",
            "Has",
            "Sort",
            "Reverse",
            "ToArray",
            "FromArray"
        ]
    );
    assert!(items.iter().all(|(_, k)| *k == METHOD), "{items:?}");
    let items = c.complete(&f, text, "ages.Count", 0, 5);
    let labels: Vec<&str> = items.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(labels, ["Has", "Remove", "Clear", "Count", "Keys", "Values"]);
    let items = c.complete(&f, text, "t.members.Add", 0, 10);
    assert_eq!(items.len(), 11, "{items:?}");
    // After an element's member; not after a member of the same name in another type, which is no list. Both
    // checks in the comment run where `t.members.` completes too.
    let items = c.complete(&f, text, "ts(1).members.Add", 0, 14);
    assert_eq!(items.len(), 11, "{items:?}");
    let items = c.complete(&f, text, "and t.members.", 0, 14);
    assert_eq!(items.len(), 11, "{items:?}");
    let items = c.complete(&f, text, "k.members.", 0, 10);
    assert!(!items.iter().any(|(_, k)| *k == METHOD), "{items:?}");
    let items = c.complete(&f, text, "n = 1", 0, 0);
    assert!(items.iter().any(|(l, k)| l == "LIST OF" && *k == KEYWORD), "{items:?}");
    assert!(items.iter().any(|(l, _)| l == "MAP OF"), "{items:?}");
    // An operation has no definition, and is not renamed.
    assert_eq!(c.definition(&f, text, "Insert", 0), None);
    let (code, msg) = c.rename(&f, text, "Insert", 0, "Put").expect_err("refused");
    assert_eq!(code, -32803, "{msg}");
    assert!(msg.contains("`Insert` is an operation of the language"), "{msg}");
    // A list variable renamed: the part before each dot, and the item's base.
    let edits = c.rename(&f, text, "names.Add", 0, "people").unwrap();
    let renamed = apply(text, &edits[0].1);
    assert!(
        renamed.contains("people.Add \"x\"\npeople.Insert 0, \"a\"\nPRINT people[0];"),
        "{renamed}"
    );
    assert!(renamed.contains("DIM people AS LIST OF STRING"), "{renamed}");
    // `list` is a name where the feature is on.
    let edits = c.rename(&f, text, "n = 1", 0, "list").unwrap();
    assert!(apply(text, &edits[0].1).ends_with("list = 1\n"), "{edits:?}");
    // The type words where the feature is off.
    let g = dir.path().join("q.bas");
    let plain = "DIM a AS LONG\n";
    c.open(&g, plain);
    assert!(c.hover(&g, plain, "a AS", 0).is_some());
    let items = c.complete(&g, plain, "LONG", 0, 0);
    assert!(!items.iter().any(|(l, _)| l == "LIST OF" || l == "MAP OF"), "{items:?}");
    c.shutdown();
}

/// A FUNCTION with several results in the editor (OpenSpec change `return-value`, task 3.5): the hover shows its
/// results by name after `RETURNS`, not as parameters; a FUNCTION with one result written with `RETURNS` shows
/// that word; signature help in a call gives the written parameters only.
#[test]
fn results_in_hover_and_signature_help() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "$EXTENSIONS:RETURNVALUE\nq& = 0: r& = 0\nq&, r& = DivMod(17, 5)\nPRINT Twice(q&)\n\
                FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)\n    \
                RETURN a \\ b, a MOD b\nEND FUNCTION\nFUNCTION Twice (n AS LONG) RETURNS LONG\n    \
                RETURN n * 2\nEND FUNCTION\n";
    c.open(&f, text);
    let h = c.hover(&f, text, "DivMod(17", 0).expect("a hover on the call");
    assert_eq!(
        h,
        "```qb64\nFUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)\n```"
    );
    let h = c.hover(&f, text, "Twice(q", 0).expect("a hover on the call");
    assert_eq!(h, "```qb64\nFUNCTION Twice (n AS LONG) RETURNS LONG\n```");
    let (line, character) = position(text, "17, 5", 0, 4);
    let params =
        json!({ "textDocument": { "uri": from_path(&f) }, "position": { "line": line, "character": character } });
    // Signature help answers at once from the last parse: the outline waits for it.
    c.request(
        "textDocument/documentSymbol",
        json!({ "textDocument": { "uri": from_path(&f) } }),
    );
    let help = c.request("textDocument/signatureHelp", params).response_result.unwrap();
    let label = help["signatures"][0]["label"]
        .as_str()
        .unwrap_or_else(|| panic!("{help}"));
    assert!(
        label.starts_with("FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS ("),
        "{help}"
    );
    assert_eq!(
        help["signatures"][0]["parameters"].as_array().unwrap().len(),
        2,
        "{help}"
    );
    assert_eq!(help["activeParameter"], 1, "{help}");
    c.shutdown();
}

/// `BYREF` in the editor (OpenSpec change `parameter-passing`, task 4.2): the hover of a SUB shows each parameter
/// with its mark and a copied one by its own name, and the copy inside the SUB is its parameter; signature help
/// shows the header with the mark; completion offers `BYREF` first for an argument whose parameter has it, not
/// for one whose parameter has none, and not in a file with `PARAMS` off.
#[test]
fn byref_in_hover_signature_help_and_completion() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "$EXTENSIONS:PARAMS\nDIM n AS LONG, t AS STRING\nBump BYREF n, t\nBump BYREF n, t\n\
                SUB Bump (BYREF k AS LONG, s AS STRING)\n    k = k + 1\n    s = \"x\"\nEND SUB\n";
    c.open(&f, text);
    let h = c.hover(&f, text, "Bump BYREF", 0).expect("a hover on the call");
    assert_eq!(h, "```qb64\nSUB Bump (BYREF k AS LONG, s AS STRING)\n```");
    let h = c.hover(&f, text, "s = ", 0).expect("a hover on the copy");
    assert!(h.ends_with("Parameter of `SUB Bump`."), "{h}");
    let (line, character) = position(text, "BYREF n, t", 1, 0);
    let params =
        json!({ "textDocument": { "uri": from_path(&f) }, "position": { "line": line, "character": character } });
    c.request(
        "textDocument/documentSymbol",
        json!({ "textDocument": { "uri": from_path(&f) } }),
    );
    let help = c.request("textDocument/signatureHelp", params).response_result.unwrap();
    assert_eq!(
        help["signatures"][0]["label"].as_str(),
        Some("SUB Bump (BYREF k AS LONG, s AS STRING)"),
        "{help}"
    );
    let items = c.complete(&f, text, "BYREF n, t", 1, 0);
    assert_eq!(items[0], ("BYREF".to_string(), KEYWORD), "{items:?}");
    let items = c.complete(&f, text, "t\nSUB", 0, 0);
    assert!(
        !items.iter().any(|(l, _)| l == "BYREF"),
        "the second parameter has no mark: {items:?}"
    );
    // A file with the extension off writes no `BYREF`, so none is offered there.
    let g = dir.path().join("q.bas");
    let text = "DIM n AS LONG\nBump n\nSUB Bump (k AS LONG)\nEND SUB\n";
    c.open(&g, text);
    assert!(c.hover(&g, text, "Bump n", 0).is_some());
    let items = c.complete(&g, text, "n\nSUB", 0, 0);
    assert!(!items.iter().any(|(l, _)| l == "BYREF"), "{items:?}");
    c.shutdown();
}

/// `BYREF REDIM` in the editor (OpenSpec change `next-declarations`): the hover and signature help of a SUB show it.
#[test]
fn byref_redim_in_hover_and_signature_help() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("qb64rust.toml"), "[project]\nedition = \"next\"\n").unwrap();
    let mut c = Client::start(dir.path());
    let f = dir.path().join("p.bas");
    let text = "DIM a() AS LONG\nGrow(BYREF a(), 5)\nSUB Grow (BYREF REDIM x() AS LONG, last AS LONG)\n    \
                REDIM x(last)\nEND SUB\n";
    c.open(&f, text);
    let header = "SUB Grow (BYREF REDIM x() AS LONG, last AS LONG)";
    let h = c.hover(&f, text, "Grow(", 0).expect("a hover on the call");
    assert_eq!(h, format!("```qb64\n{header}\n```"));
    let (line, character) = position(text, "BYREF a()", 0, 0);
    let params =
        json!({ "textDocument": { "uri": from_path(&f) }, "position": { "line": line, "character": character } });
    c.request(
        "textDocument/documentSymbol",
        json!({ "textDocument": { "uri": from_path(&f) } }),
    );
    let help = c.request("textDocument/signatureHelp", params).response_result.unwrap();
    assert_eq!(help["signatures"][0]["label"].as_str(), Some(header), "{help}");
    c.shutdown();
}

/// The index of a FUNCTION whose second result fails (two results of one name, no parameters) builds: its hover
/// claims no more hidden results than the FUNCTION has parameters (OpenSpec change `return-value`).
#[test]
fn index_of_failed_results() {
    let name = "returnvalue_header_errors.bas";
    let bytes = std::fs::read(repo().join("tests/frontend").join(name)).unwrap();
    let fe = frontend(name, bytes);
    let index = hover::symbol_index(&fe.map, &fe.program, &fe.diagnostics);
    assert!(index.dump(&fe.map).contains("FUNCTION Dup"));
}
