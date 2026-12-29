//! The server driven in-process through `Connection::memory()` (design D7): the scenarios of spec
//! `editor/language-server`.

use lsp_server::{Connection, ErrorCode, Message, Notification, Request, RequestId, Response};
use lsp_types::Uri;
use qb64rust_base::layout::{KeywordStyle, Settings};
use qb64rust_base::{Diagnostics, FileId, SourceMap, Span, to_u32};
use qb64rust_lsp::Check;
use qb64rust_lsp::uri::from_path;
use qb64rust_syntax::ParsedProgram;
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::path::Path;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Long enough for a parse after the debounce on a loaded test machine; a wait for something that must not come
/// lasts this long too.
const WAIT: Duration = Duration::from_secs(2);
/// How long an answer may take. Only a fault waits for it, so it is long enough for a busy machine.
const ANSWER_WAIT: Duration = Duration::from_secs(20);

struct Client {
    conn: Connection,
    server: JoinHandle<Result<(), String>>,
    next_id: i32,
    /// Notifications received while waiting for something else.
    inbox: VecDeque<Notification>,
}

/// The front end of a check in these tests (the real one is the driver's, tested in `crates\driver\tests`): an
/// error at each word `BAD`, a warning at each `WARN`, in every file of the program; a check of a program with
/// `SLOW` in it takes half a second.
fn stand_in(map: &SourceMap, _: &ParsedProgram, _: Option<&Path>, _: &Path) -> Diagnostics {
    let mut d = Diagnostics::new();
    for (id, file) in map.files() {
        let text = &file.bytes;
        for (word, warning) in [(&b"BAD"[..], false), (&b"WARN"[..], true)] {
            for start in (0..text.len()).filter(|&i| text[i..].starts_with(word)) {
                let span = Span::new(id, to_u32(start), to_u32(start + word.len()));
                if warning {
                    d.warning(span, "a WARN word");
                } else {
                    d.error(span, "a BAD word");
                }
            }
        }
        if text.windows(4).any(|w| w == b"SLOW") {
            std::thread::sleep(Duration::from_millis(500));
        }
    }
    d
}

/// A check that must not run: the live parse never calls it.
fn never(_: &SourceMap, _: &ParsedProgram, _: Option<&Path>, _: &Path) -> Diagnostics {
    panic!("the check ran")
}

/// The index for these tests: empty (the language features are tested over the driver's index, in
/// `crates\driver\tests\it\language_features.rs`).
fn stand_in_index(_: &SourceMap, _: &ParsedProgram, _: Option<&Path>, _: &Path) -> qb64rust_lsp::index::SymbolIndex {
    qb64rust_lsp::index::SymbolIndex::default()
}

/// No document is excluded in these tests. Excluded files are tested with the driver's real `settings::excluded`, in
/// `crates\driver\tests\it\format_server.rs`.
fn stand_in_excluded(_: &Path) -> bool {
    false
}

/// The settings file's defaults in these tests (the real one is the driver's `settings::project_defaults`): a line
/// `encoding = "utf-8"`, a line `strings = "utf-8"` and a line `enum = true` of the nearest `qb64rust.toml` at or above the main file's folder.
fn stand_in_project_encoding(main: &Path) -> Option<qb64rust_lsp::Defaults> {
    let settings = main
        .ancestors()
        .skip(1)
        .map(|d| d.join("qb64rust.toml"))
        .find(|f| f.is_file())?;
    #[expect(
        clippy::disallowed_methods,
        reason = "a settings file is TOML, which is UTF-8 by its specification; not BASIC source"
    )]
    let text = std::fs::read_to_string(&settings).ok()?;
    let has = |line: &str| text.lines().any(|l| l.trim() == line);
    let encoding = has("encoding = \"utf-8\"").then_some(qb64rust_base::SourceEncoding::Utf8);
    let extensions = qb64rust_base::extensions::Extensions::OFF.with(
        qb64rust_base::extensions::Feature::Enum,
        has("enum = true").then_some(qb64rust_base::extensions::Spelling::Plain),
    );
    Some(qb64rust_lsp::Defaults {
        folder: settings.parent().unwrap().to_path_buf(),
        encoding,
        extensions,
        strict: qb64rust_base::edition::Strict {
            explicit: has("explicit = true"),
            ..Default::default()
        },
        strings: has("strings = \"utf-8\"").then_some(qb64rust_base::StringEncoding::Utf8),
        dependencies: text
            .lines()
            .filter_map(|l| stand_in_dependency(l, settings.parent().unwrap()))
            .collect(),
    })
}

/// A dependency of a line `<name> = { path = "<folder>" }` (its folder, relative to `folder`) or
/// `<name> = { git = "<url>" }` (never fetched here), as the driver's `dependencies::resolve` gives it.
fn stand_in_dependency(line: &str, folder: &Path) -> Option<qb64rust_syntax::Dependency> {
    let (name, value) = line.split_once(" = { ")?;
    let quoted = |key: &str| value.strip_prefix(key)?.split('"').nth(1).map(str::to_string);
    let folder = match (quoted("path = "), quoted("git = ")) {
        (Some(path), _) => qb64rust_syntax::program::canonical(&folder.join(path)).ok_or("missing".to_string()),
        (None, Some(_)) => Err(format!("the dependency `{name}` is not fetched: run `qb64rust fetch`")),
        (None, None) => return None,
    };
    Some(qb64rust_syntax::Dependency {
        name: name.trim().to_string(),
        folder,
        encoding: None,
        extensions: qb64rust_base::extensions::Extensions::OFF,
    })
}

/// The settings file's main program in these tests (the real one is the driver's `fixes::main_of`): a line
/// `main = "<name>"` of the nearest `qb64rust.toml` at or above the document's folder, when that file exists.
fn stand_in_main_of(doc: &Path) -> Option<std::path::PathBuf> {
    let settings = doc
        .ancestors()
        .skip(1)
        .map(|d| d.join("qb64rust.toml"))
        .find(|f| f.is_file())?;
    #[expect(
        clippy::disallowed_methods,
        reason = "a settings file is TOML, which is UTF-8 by its specification; not BASIC source"
    )]
    let text = std::fs::read_to_string(&settings).ok()?;
    let name = text
        .lines()
        .find_map(|l| l.strip_prefix("main = \"")?.strip_suffix('"'))?;
    let path = settings.parent()?.join(name);
    path.is_file().then_some(path)
}

/// The formatter in these tests (the real one is the driver's, tested in `crates\driver\tests\it\format_server.rs`):
/// the file asked for with each run of blanks made one, and the settings shown: the words in capitals or lower case
/// by the keyword style, and a line that starts with a blank indented by the indent size. With
/// `OneStatementPerLine` and `AutoLayout`, a line is cut at each `: ` (the rewrites of OpenSpec change
/// `format-statement-lines`). A program with `BAD` in it has an error there, which stands for a syntax error; one
/// with `SLOW` takes half a second.
fn stand_in_format(
    map: &SourceMap,
    parsed: &ParsedProgram,
    path: Option<&Path>,
    root: &Path,
    settings: &Settings,
    _: bool,
    file: FileId,
) -> Result<qb64rust_lsp::Formatted, Diagnostics> {
    let check = stand_in(map, parsed, path, root);
    if check.has_errors() {
        return Err(check);
    }
    let text = &map.file(file).bytes;
    let mut lines: Vec<&[u8]> = text.split(|&c| c == b'\n').collect();
    if lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    let mut out = Vec::new();
    for line in lines {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let mut l = Vec::new();
        if line.first() == Some(&b' ') {
            l.extend(std::iter::repeat_n(b' ', settings.indent_size as usize));
        }
        let mut blank = false;
        for &c in line.iter().skip_while(|c| **c == b' ') {
            if c == b' ' && blank {
                continue;
            }
            blank = c == b' ';
            l.push(match settings.keywords {
                KeywordStyle::Upper => c.to_ascii_uppercase(),
                KeywordStyle::Lower => c.to_ascii_lowercase(),
                KeywordStyle::Camel => c,
            });
        }
        if settings.one_statement_per_line && settings.auto_layout && settings.auto_indent {
            out.push(cut_at_colons(&l));
        } else {
            out.push(vec![l]);
        }
    }
    Ok(qb64rust_lsp::Formatted {
        lines: out,
        settings: *settings,
        diagnostics: check,
    })
}

/// A line cut at each `: `, the stand-in of `OneStatementPerLine`.
fn cut_at_colons(line: &[u8]) -> Vec<Vec<u8>> {
    let mut parts = vec![Vec::new()];
    let mut i = 0;
    while i < line.len() {
        if line[i..].starts_with(b": ") {
            parts.push(Vec::new());
            i += 2;
        } else {
            parts.last_mut().unwrap().push(line[i]);
            i += 1;
        }
    }
    parts
}

/// What the rewrites can do in these tests: a line with `: ` would be cut.
fn stand_in_rewritable(map: &SourceMap, _: &ParsedProgram, file: FileId) -> Vec<qb64rust_base::layout::Rewritable> {
    map.file(file)
        .bytes
        .split(|&c| c == b'\n')
        .map(|l| qb64rust_base::layout::Rewritable {
            split: l.windows(2).any(|w| w == b": "),
            block_if: false,
        })
        .collect()
}

impl Client {
    fn start(root: &Path, options: Value) -> (Client, Value) {
        Client::start_with(root, options, stand_in)
    }

    fn start_with(root: &Path, options: Value, check: Check) -> (Client, Value) {
        Client::start_full(root, options, check, Value::Null)
    }

    /// A server whose client names the workspace folder `folder`.
    fn start_in(root: &Path, folder: &Path) -> Client {
        let folders = json!([{ "uri": from_path(folder), "name": "ws" }]);
        Client::start_full(root, Value::Null, stand_in, folders).0
    }

    fn start_full(root: &Path, options: Value, check: Check, folders: Value) -> (Client, Value) {
        let (server_side, conn) = Connection::memory();
        let root = root.to_path_buf();
        let hooks = qb64rust_lsp::Hooks {
            check,
            format: stand_in_format,
            index: stand_in_index,
            main_of: stand_in_main_of,
            excluded: stand_in_excluded,
            rewritable: stand_in_rewritable,
            project_defaults: stand_in_project_encoding,
        };
        let server = std::thread::Builder::new()
            .stack_size(qb64rust_base::STACK_SIZE)
            .spawn(move || qb64rust_lsp::serve(server_side, root, hooks))
            .unwrap();
        let mut c = Client {
            conn,
            server,
            next_id: 0,
            inbox: VecDeque::new(),
        };
        let params = json!({
            "processId": null,
            "rootUri": null,
            "capabilities": {},
            "initializationOptions": options,
            "workspaceFolders": folders,
        });
        let result = c.request("initialize", params).response_result.unwrap();
        c.notify("initialized", json!({}));
        (c, result)
    }

    fn send_request(&mut self, method: &str, params: Value) -> RequestId {
        self.next_id += 1;
        let id = RequestId::from(self.next_id);
        let req = Request::new(id.clone(), method.into(), params);
        self.conn.sender.send(req.into()).unwrap();
        id
    }

    fn response(&mut self, id: &RequestId) -> Response {
        let deadline = Instant::now() + ANSWER_WAIT;
        loop {
            match self.recv(deadline).expect("no response in time") {
                Message::Response(r) if &r.id == id => return r,
                Message::Notification(n) => self.inbox.push_back(n),
                m => panic!("unexpected message {m:?}"),
            }
        }
    }

    /// The next response, whatever request it answers.
    fn next_response(&mut self) -> Response {
        let deadline = Instant::now() + ANSWER_WAIT;
        loop {
            match self.recv(deadline).expect("no response in time") {
                Message::Response(r) => return r,
                Message::Notification(n) => self.inbox.push_back(n),
                m => panic!("unexpected message {m:?}"),
            }
        }
    }

    fn request(&mut self, method: &str, params: Value) -> Response {
        let id = self.send_request(method, params);
        self.response(&id)
    }

    fn notify(&self, method: &str, params: Value) {
        self.conn
            .sender
            .send(Notification::new(method.into(), params).into())
            .unwrap();
    }

    fn recv(&self, deadline: Instant) -> Option<Message> {
        self.conn
            .receiver
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .ok()
    }

    /// The next diagnostics published for `uri`, or `None` when none come within [`WAIT`].
    fn diagnostics(&mut self, uri: &Uri) -> Option<Vec<Value>> {
        let is_for = |n: &Notification| {
            n.method == "textDocument/publishDiagnostics" && n.params["uri"].as_str() == Some(uri.as_str())
        };
        if let Some(i) = self.inbox.iter().position(is_for) {
            let n = self.inbox.remove(i).unwrap();
            return Some(n.params["diagnostics"].as_array().unwrap().clone());
        }
        let deadline = Instant::now() + WAIT;
        loop {
            match self.recv(deadline)? {
                Message::Notification(n) if is_for(&n) => {
                    return Some(n.params["diagnostics"].as_array().unwrap().clone());
                }
                Message::Notification(n) => self.inbox.push_back(n),
                m => panic!("unexpected message {m:?}"),
            }
        }
    }

    /// The next `qb64rust/program` for `uri`, as (program, source); `None` when none comes within [`WAIT`].
    fn program(&mut self, uri: &Uri) -> Option<(Option<String>, String)> {
        let is_for =
            |n: &Notification| n.method == "qb64rust/program" && n.params["uri"].as_str() == Some(uri.as_str());
        let take = |n: Notification| {
            let program = n.params["program"].as_str().map(str::to_string);
            (program, n.params["source"].as_str().unwrap().to_string())
        };
        if let Some(i) = self.inbox.iter().position(is_for) {
            return Some(take(self.inbox.remove(i).unwrap()));
        }
        let deadline = Instant::now() + WAIT;
        loop {
            match self.recv(deadline)? {
                Message::Notification(n) if is_for(&n) => return Some(take(n)),
                Message::Notification(n) => self.inbox.push_back(n),
                m => panic!("unexpected message {m:?}"),
            }
        }
    }

    /// The last diagnostics published for `uri` until none come within [`WAIT`].
    fn last_diagnostics(&mut self, uri: &Uri) -> Option<Vec<Value>> {
        let mut last = None;
        while let Some(d) = self.diagnostics(uri) {
            last = Some(d);
        }
        last
    }

    fn close(&self, uri: &Uri) {
        self.notify("textDocument/didClose", json!({ "textDocument": { "uri": uri } }));
    }

    fn open(&self, uri: &Uri, text: &str) {
        let doc = json!({ "uri": uri, "languageId": "qb64rust", "version": 1, "text": text });
        self.notify("textDocument/didOpen", json!({ "textDocument": doc }));
    }

    fn change(&self, uri: &Uri, version: i32, text: &str) {
        let params = json!({
            "textDocument": { "uri": uri, "version": version },
            "contentChanges": [{ "text": text }],
        });
        self.notify("textDocument/didChange", params);
    }

    fn shutdown(mut self) -> Result<(), String> {
        let r = self.request("shutdown", Value::Null);
        assert!(r.response_result.is_ok());
        self.notify("exit", Value::Null);
        self.server.join().unwrap()
    }
}

fn temp() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn uri(dir: &Path, name: &str) -> Uri {
    from_path(&dir.join(name))
}

/// (line, character) of a diagnostic's start, and its message.
fn at(d: &Value) -> (u64, u64, String) {
    let s = &d["range"]["start"];
    let msg = d["message"].as_str().unwrap().to_string();
    (s["line"].as_u64().unwrap(), s["character"].as_u64().unwrap(), msg)
}

#[test]
fn initialize_and_exit() {
    let dir = temp();
    let (c, result) = Client::start(dir.path(), Value::Null);
    let caps = result["capabilities"].as_object().unwrap();
    let mut names: Vec<_> = caps.keys().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "codeActionProvider",
            "completionProvider",
            "definitionProvider",
            "documentFormattingProvider",
            "documentLinkProvider",
            "documentOnTypeFormattingProvider",
            "documentRangeFormattingProvider",
            "documentSymbolProvider",
            "foldingRangeProvider",
            "hoverProvider",
            "referencesProvider",
            "renameProvider",
            "selectionRangeProvider",
            "semanticTokensProvider",
            "signatureHelpProvider",
            "textDocumentSync",
            "workspace",
            "workspaceSymbolProvider"
        ]
    );
    assert_eq!(caps["textDocumentSync"], json!(1));
    assert_eq!(result["serverInfo"]["name"], "qb64rust");
    c.shutdown().unwrap();
}

#[test]
fn exit_without_shutdown_is_an_error() {
    let dir = temp();
    let (c, _) = Client::start(dir.path(), Value::Null);
    c.notify("exit", Value::Null);
    assert!(c.server.join().unwrap().is_err());
}

#[test]
fn error_appears_and_goes() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "PRINT 1\r\nx = 1 +\r\n");
    let d = c.diagnostics(&u).unwrap();
    assert_eq!(d.len(), 1);
    assert_eq!(at(&d[0]).0, 1);
    assert_eq!(d[0]["source"], "qb64rust");
    assert_eq!(d[0]["severity"], 1);
    c.change(&u, 2, "PRINT 1\r\nx = 1 + 2\r\n");
    assert_eq!(c.diagnostics(&u).unwrap(), Vec::<Value>::new());
    c.shutdown().unwrap();
}

/// A document that imports the standard module `Text` has no diagnostic, though no folder holds `text.bas`; a module
/// that no folder holds and that is no standard module has one (OpenSpec change `utf8-strings`, design D6).
#[test]
fn a_standard_module_is_found() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "$EXTENSIONS:MODULES\nIMPORT Text\nPRINT Text.Count(\"ab\")\n");
    assert_eq!(c.diagnostics(&u).unwrap(), Vec::<Value>::new());
    c.change(&u, 2, "$EXTENSIONS:MODULES\nIMPORT Textt\n");
    let d = c.diagnostics(&u).unwrap();
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(
        d[0]["message"].as_str().unwrap().contains("is no standard module"),
        "{d:?}"
    );
    c.shutdown().unwrap();
}

#[test]
fn unsupported_statement_is_no_diagnostic() {
    // `x$ = 1` is a type error of `sema`, but parses: the live parse publishes nothing for it, and never runs the
    // check (which would panic, and publish nothing at all).
    let dir = temp();
    let (mut c, _) = Client::start_with(dir.path(), Value::Null, never);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "PRINT 1\nx$ = 1\n");
    assert_eq!(c.diagnostics(&u).unwrap(), Vec::<Value>::new());
    c.change(&u, 2, "PRINT 2\nx$ = 1\n");
    assert_eq!(c.diagnostics(&u).unwrap(), Vec::<Value>::new());
    c.shutdown().unwrap();
}

fn check_params(u: &Uri) -> Value {
    json!({ "uri": u })
}

/// The error code of a response that failed.
fn error_code(r: Response) -> i32 {
    r.response_result.unwrap_err().code
}

#[test]
fn check_publishes_and_counts() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "PRINT 1 ' WARN\r\nx = BAD\r\ny = BAD\r\n");
    // The live parse: nothing.
    assert_eq!(c.diagnostics(&u).unwrap(), Vec::<Value>::new());
    let r = c.request(qb64rust_lsp::CHECK, check_params(&u));
    assert_eq!(r.response_result.unwrap(), json!({ "errors": 2, "warnings": 1 }));
    let d = c.diagnostics(&u).unwrap();
    let found: Vec<_> = d.iter().map(|d| (at(d), d["severity"].as_u64().unwrap())).collect();
    assert_eq!(
        found,
        [
            ((0, 10, "a WARN word".to_string()), 2),
            ((1, 4, "a BAD word".to_string()), 1),
            ((2, 4, "a BAD word".to_string()), 1),
        ]
    );
    assert!(d.iter().all(|d| d["source"] == "qb64rust"));
    c.shutdown().unwrap();
}

#[test]
fn check_of_a_document_not_open() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let r = c.request(qb64rust_lsp::CHECK, check_params(&uri(dir.path(), "none.bas")));
    assert_eq!(error_code(r), ErrorCode::InvalidParams as i32);
    let r = c.request(qb64rust_lsp::CHECK, json!({}));
    assert_eq!(error_code(r), ErrorCode::InvalidParams as i32);
    assert!(c.inbox.is_empty(), "published: {:?}", c.inbox);
    assert!(c.recv(Instant::now() + WAIT).is_none());
    c.shutdown().unwrap();
}

#[test]
fn check_error_in_an_included_file() {
    let dir = temp();
    std::fs::write(dir.path().join("lib.bi"), "' lib\r\nDIM a\r\nb = 1\r\ny$ = BAD\r\n").unwrap();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let main = uri(dir.path(), "main.bas");
    let lib = uri(dir.path(), "lib.bi");
    c.open(&main, "'$INCLUDE: 'lib.bi'\r\nPRINT 1\r\n");
    assert_eq!(c.diagnostics(&main).unwrap(), Vec::<Value>::new());
    assert_eq!(c.diagnostics(&lib).unwrap(), Vec::<Value>::new());
    let r = c.request(qb64rust_lsp::CHECK, check_params(&main));
    assert_eq!(r.response_result.unwrap()["errors"], 1);
    assert_eq!(c.diagnostics(&main).unwrap(), Vec::<Value>::new());
    let d = c.diagnostics(&lib).unwrap();
    assert_eq!(d.len(), 1);
    assert_eq!(at(&d[0]).0, 3);
    c.shutdown().unwrap();
}

#[test]
fn edit_after_a_check() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "x = BAD\n");
    assert_eq!(c.diagnostics(&u).unwrap(), Vec::<Value>::new());
    c.request(qb64rust_lsp::CHECK, check_params(&u));
    assert_eq!(c.diagnostics(&u).unwrap().len(), 1);
    // The parse after the edit publishes the parser's diagnostics alone.
    c.change(&u, 2, "x = BAD + 1\n");
    assert_eq!(c.diagnostics(&u).unwrap(), Vec::<Value>::new());
    c.shutdown().unwrap();
}

/// "Diagnostics while typing", scenario "Off": a parse publishes nothing, a check does, and an edit after it leaves
/// the check's diagnostics until the next check.
#[test]
fn diagnostics_only_from_a_check_when_typing_is_off() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), json!({ "checkWhileTyping": false }));
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "x = BAD\nx = 1 +\n");
    assert_eq!(c.diagnostics(&u), None, "the parse published");
    let r = c.request(qb64rust_lsp::CHECK, check_params(&u));
    assert_eq!(r.response_result.unwrap()["errors"], 1);
    assert_eq!(c.diagnostics(&u).unwrap().len(), 1);
    c.change(&u, 2, "x = BAD + 1\nx = 1 +\n");
    assert_eq!(c.diagnostics(&u), None, "the parse after the edit published");
    c.shutdown().unwrap();
}

#[test]
fn check_right_after_an_edit_is_not_overwritten() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "x = 1\n");
    assert_eq!(c.diagnostics(&u).unwrap(), Vec::<Value>::new());
    // A save within the debounce of an edit: the check sees the edit, and no parse publishes after it.
    c.change(&u, 2, "x = BAD\n");
    c.request(qb64rust_lsp::CHECK, check_params(&u));
    assert_eq!(c.diagnostics(&u).unwrap().len(), 1);
    assert_eq!(c.diagnostics(&u), None, "a parse published after the check");
    c.shutdown().unwrap();
}

#[test]
fn two_checks_in_a_row() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "x = BAD ' SLOW\n");
    assert_eq!(c.diagnostics(&u).unwrap(), Vec::<Value>::new());
    // The first check is still running when the second comes.
    let first = c.send_request(qb64rust_lsp::CHECK, check_params(&u));
    let second = c.send_request(qb64rust_lsp::CHECK, check_params(&u));
    assert_eq!(error_code(c.response(&first)), ErrorCode::ContentModified as i32);
    assert_eq!(c.response(&second).response_result.unwrap()["errors"], 1);
    assert_eq!(c.diagnostics(&u).unwrap().len(), 1);
    assert_eq!(c.diagnostics(&u), None, "the first check published too");
    c.shutdown().unwrap();
}

#[test]
fn cancelled_check_publishes_the_parse_only() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "x = BAD ' SLOW\n");
    assert_eq!(c.diagnostics(&u).unwrap(), Vec::<Value>::new());
    let id = c.send_request(qb64rust_lsp::CHECK, check_params(&u));
    let n: i32 = id.to_string().parse().unwrap();
    c.notify("$/cancelRequest", json!({ "id": n }));
    assert_eq!(error_code(c.response(&id)), ErrorCode::RequestCanceled as i32);
    // The parse made in its place publishes the parser's diagnostics (none), not the check's.
    assert_eq!(
        c.diagnostics(&u).unwrap(),
        Vec::<Value>::new(),
        "the cancelled check published"
    );
    assert_eq!(c.diagnostics(&u), None);
    c.shutdown().unwrap();
}

#[test]
fn cancelled_check_after_an_edit_parses_the_edit() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "x = 1 ' SLOW\n");
    assert_eq!(c.diagnostics(&u).unwrap(), Vec::<Value>::new());
    // The check takes the place of the edit's parse; when it is cancelled, the edit is parsed all the same.
    c.change(&u, 2, "x = ( ' SLOW\n");
    let id = c.send_request(qb64rust_lsp::CHECK, check_params(&u));
    let n: i32 = id.to_string().parse().unwrap();
    c.notify("$/cancelRequest", json!({ "id": n }));
    assert_eq!(error_code(c.response(&id)), ErrorCode::RequestCanceled as i32);
    assert_eq!(c.diagnostics(&u).unwrap().len(), 1);
    c.shutdown().unwrap();
}

#[test]
fn failed_check_parses_and_answers_the_waiting_requests() {
    let dir = temp();
    let (mut c, _) = Client::start_with(dir.path(), Value::Null, never);
    let u = uri(dir.path(), "p.bas");
    // A check before the first parse, and an outline request while it runs: the request waits.
    c.open(&u, "SUB s\r\nEND SUB\r\nx = (\r\n");
    let check = c.send_request(qb64rust_lsp::CHECK, check_params(&u));
    let symbols = c.send_request("textDocument/documentSymbol", json!({ "textDocument": { "uri": u } }));
    assert_eq!(error_code(c.response(&check)), ErrorCode::InternalError as i32);
    let names = c.response(&symbols).response_result.unwrap();
    assert_eq!(names.as_array().unwrap().len(), 1, "{names}");
    assert_eq!(c.diagnostics(&u).unwrap().len(), 1);
    c.shutdown().unwrap();
}

#[test]
fn error_in_an_included_file_on_disk() {
    let dir = temp();
    std::fs::write(dir.path().join("lib.bi"), "' lib\r\nDIM a AS INTEGER\r\nx = (1\r\n").unwrap();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let main = uri(dir.path(), "main.bas");
    c.open(&main, "'$INCLUDE: 'lib.bi'\r\nPRINT 1\r\n");
    assert_eq!(c.diagnostics(&main).unwrap(), Vec::<Value>::new());
    let d = c.diagnostics(&uri(dir.path(), "lib.bi")).unwrap();
    assert_eq!(d.len(), 1);
    assert_eq!(at(&d[0]).0, 2);
    c.shutdown().unwrap();
}

#[test]
fn include_after_a_built_in_file() {
    // `$COLOR` adds QB64pe's constants as a file of the map before the include is loaded.
    let dir = temp();
    std::fs::write(dir.path().join("lib.bi"), "x = (\n").unwrap();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let main = uri(dir.path(), "main.bas");
    c.open(&main, "$COLOR:0\n'$INCLUDE: 'lib.bi'\n");
    assert_eq!(c.diagnostics(&main).unwrap(), Vec::<Value>::new());
    assert_eq!(c.diagnostics(&uri(dir.path(), "lib.bi")).unwrap().len(), 1);
    c.shutdown().unwrap();
}

#[test]
fn unsaved_include_and_its_includer() {
    let dir = temp();
    // On disk the include is fine; open in the editor it has an error on line 3.
    std::fs::write(dir.path().join("lib.bi"), "x = 1\n").unwrap();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let lib = uri(dir.path(), "lib.bi");
    let main = uri(dir.path(), "main.bas");
    c.open(&lib, "x = 1\ny = 2\nz = (3\n");
    assert_eq!(at(&c.diagnostics(&lib).unwrap()[0]).0, 2);
    c.open(&main, "'$INCLUDE: 'lib.bi'\nPRINT x\n");
    assert_eq!(c.diagnostics(&main).unwrap(), Vec::<Value>::new());
    // The main program's parse read the open document, not the disk.
    let d = c.diagnostics(&lib).unwrap();
    assert_eq!(at(&d[0]).0, 2);

    // Editing the include parses the includer again; the last parse to cover the include is the includer's.
    c.change(&lib, 2, "x = 1\ny = 2\nz = 3\n");
    assert_eq!(c.diagnostics(&main).unwrap(), Vec::<Value>::new());
    let mut last = None;
    while let Some(d) = c.diagnostics(&lib) {
        last = Some(d);
    }
    assert_eq!(last.unwrap(), Vec::<Value>::new());
    c.shutdown().unwrap();
}

/// A `$USELIBRARY` library under the include root (design D7 of `m4-builtins-remaining`): the line's own error
/// (a library with no descriptor) is reported at the `$USELIBRARY` line; an error in a library's file is reported
/// in that file, as an included file's is.
#[test]
fn library_errors_in_its_file_and_at_its_line() {
    let dir = temp();
    let libs = dir.path().join("libraries");
    std::fs::create_dir_all(libs.join("descriptors").join("test")).unwrap();
    std::fs::create_dir_all(libs.join("includes").join("test").join("a")).unwrap();
    std::fs::write(
        libs.join("descriptors").join("test").join("a.ini"),
        "[LIBRARY INCLUDES]\nIncAtTop=a_top.bi\n",
    )
    .unwrap();
    let top = libs.join("includes").join("test").join("a").join("a_top.bi");
    std::fs::write(&top, "' a\nx = (1\n").unwrap();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let main = uri(dir.path(), "main.bas");
    c.open(
        &main,
        "$CONSOLE:ONLY\n$USELIBRARY:'test/a'\n$USELIBRARY:'test/none'\nPRINT 1\n",
    );
    let d = c.diagnostics(&main).unwrap();
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(at(&d[0]).0, 2);
    assert!(d[0]["message"].as_str().unwrap().contains("test/none"), "{d:?}");
    let d = c
        .diagnostics(&uri(dir.path(), "libraries/includes/test/a/a_top.bi"))
        .unwrap();
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(at(&d[0]).0, 1);
    c.shutdown().unwrap();
}

#[test]
fn include_root_from_the_options() {
    let dir = temp();
    let root = dir.path().join("root");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("lib.bi"), "x = (\n").unwrap();
    let options = json!({ "includeRoot": root.to_string_lossy() });
    let (mut c, _) = Client::start(Path::new("not-used"), options);
    let main = uri(dir.path(), "main.bas");
    c.open(&main, "'$INCLUDE: 'lib.bi'\n");
    assert_eq!(c.diagnostics(&main).unwrap(), Vec::<Value>::new());
    assert_eq!(c.diagnostics(&from_path(&root.join("lib.bi"))).unwrap().len(), 1);
    c.shutdown().unwrap();
}

/// Spec `editor/language-server`, "Include from a dependency" and "A dependency not fetched" (OpenSpec change
/// `project-dependencies`, task 5.1): the dependency's file is parsed with no error at the include, and one not
/// fetched is the compiler's error, which says to run `qb64rust fetch`.
#[test]
fn include_from_a_dependency() {
    let dir = temp();
    std::fs::create_dir_all(dir.path().join("cache/tb/DS")).unwrap();
    std::fs::write(dir.path().join("cache/tb/DS/HashTable.bi"), "x = (\n").unwrap();
    std::fs::create_dir(dir.path().join("game")).unwrap();
    std::fs::write(
        dir.path().join("game/qb64rust.toml"),
        "[dependencies]\ntoolbox64 = { path = \"../cache/tb\" }\nother = { git = \"https://example.invalid/o\" }\n",
    )
    .unwrap();
    let (mut c, _) = Client::start(Path::new("not-used"), Value::Null);
    let main = uri(&dir.path().join("game"), "main.bas");
    c.open(&main, "'$INCLUDE:'toolbox64/DS/HashTable.bi'\n");
    assert_eq!(c.diagnostics(&main).unwrap(), Vec::<Value>::new());
    let lib = qb64rust_syntax::program::canonical(&dir.path().join("cache/tb/DS/HashTable.bi")).unwrap();
    assert_eq!(
        c.diagnostics(&from_path(&lib)).unwrap().len(),
        1,
        "the dependency's file is parsed"
    );
    c.change(&main, 2, "'$INCLUDE:'other/a.bi'\n");
    let d = c.diagnostics(&main).unwrap();
    assert_eq!(d.len(), 1, "{d:?}");
    let message = d[0]["message"].as_str().unwrap();
    assert!(message.contains("run `qb64rust fetch`"), "{message}");
    c.shutdown().unwrap();
}

#[test]
fn cp437_bytes_and_columns() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "box.bas");
    // Three CP437 bytes in the string: no diagnostic.
    c.open(&u, "PRINT \"\u{2551}\u{2550}\u{2557}\"\n");
    assert_eq!(c.diagnostics(&u).unwrap(), Vec::<Value>::new());
    // An error after them: one column per byte, which is one per character.
    c.change(&u, 2, "PRINT \"\u{2551}\u{2550}\u{2557}\" +\n");
    let d = c.diagnostics(&u).unwrap();
    assert_eq!(d.len(), 1);
    // `expected an expression` at the line end: byte (and character) 13; a UTF-8 reading would say 19.
    assert_eq!(at(&d[0]).1, 13, "{:?}", at(&d[0]));
    c.shutdown().unwrap();
}

#[test]
fn utf8_column_after_a_multi_byte_character() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let ascii = uri(dir.path(), "ascii.bas");
    let utf8 = uri(dir.path(), "utf8.bas");
    c.notify("qb64rust/documentEncoding", json!({ "uri": utf8, "encoding": "utf8" }));
    c.open(&ascii, "PRINT \"e\" +\n");
    c.open(&utf8, "PRINT \"\u{e9}\" +\n");
    let a = at(&c.diagnostics(&ascii).unwrap()[0]);
    let u = at(&c.diagnostics(&utf8).unwrap()[0]);
    // `é` is two bytes in UTF-8 and one UTF-16 unit: the same column as with `e`.
    assert_eq!(u, a);
    c.shutdown().unwrap();
}

#[test]
fn encoding_change_reparses() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), json!({ "encoding": "utf8" }));
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "PRINT \"\u{e9}\" +\n");
    let utf8 = at(&c.diagnostics(&u).unwrap()[0]);
    c.notify("qb64rust/documentEncoding", json!({ "uri": u, "encoding": "cp437" }));
    let cp437 = at(&c.diagnostics(&u).unwrap()[0]);
    assert_eq!(utf8, cp437);
    c.shutdown().unwrap();
}

/// Spec `editor/language-server`, "A UTF-8 file open in another encoding" (OpenSpec change `utf8-source`, task
/// 5.1): a project's file open as `cp437` gets one warning at line 1 that names `qb64rust.toml` and `cp437`, with
/// no code; reopened as UTF-8 it goes. The document's other diagnostics are the same with it and without it.
#[test]
fn a_utf8_file_open_as_cp437() {
    let dir = temp();
    std::fs::write(dir.path().join("qb64rust.toml"), "[project]\nencoding = \"utf-8\"\n").unwrap();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "main.bas");
    c.open(&u, "PRINT 1\nPRINT 2 +\n");
    let cp437 = c.diagnostics(&u).unwrap();
    assert_eq!(cp437.len(), 2, "{cp437:?}");
    let warning = &cp437[0];
    let message = warning["message"].as_str().unwrap();
    assert!(
        message.contains("qb64rust.toml") && message.contains("`cp437`"),
        "{message}"
    );
    assert_eq!(at(warning).0, 0);
    assert!(warning.get("code").is_none_or(Value::is_null), "{warning}");
    c.notify("qb64rust/documentEncoding", json!({ "uri": u, "encoding": "utf8" }));
    let utf8 = c.diagnostics(&u).unwrap();
    assert_eq!(utf8.len(), 1, "{utf8:?}");
    assert_eq!(utf8[0], cp437[1], "the other diagnostics are the same");
    c.shutdown().unwrap();
}

/// Spec `editor/language-server`, "Declared encoding of a file": each way a file is declared, for files that are not
/// open, one of them an include file of a program with UTF-8 strings; and for files that are not there yet.
#[test]
fn the_declared_encoding_of_a_closed_file() {
    let dir = temp();
    let write = |name: &str, text: &str| {
        let path = dir.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write("plain.bas", "PRINT 1\n");
    write("line.bas", "'$ENCODING:UTF8\nPRINT 1\n");
    write("project/qb64rust.toml", "[project]\nencoding = \"utf-8\"\n");
    write("project/main.bas", "PRINT 1\n");
    write("project/old.bas", "'$ENCODING:CP437\nPRINT 1\n");
    write("strings/main.bas", "$STRINGS:UTF8\nGreet\n'$INCLUDE:'greet.bm'\n");
    write("strings/greet.bm", "SUB Greet\nEND SUB\n");
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let mut ask = |name: &str| {
        let uri = uri(dir.path(), name);
        c.request("qb64rust/declaredEncoding", json!({ "uri": uri }))
            .response_result
            .unwrap()
    };
    assert_eq!(
        ask("plain.bas"),
        json!({ "encoding": "cp437", "by": null, "strings": "cp437" })
    );
    assert_eq!(
        ask("line.bas"),
        json!({ "encoding": "utf8", "by": "line", "strings": "cp437" })
    );
    assert_eq!(
        ask("project/main.bas"),
        json!({ "encoding": "utf8", "by": "settings", "strings": "cp437" })
    );
    assert_eq!(
        ask("project/old.bas"),
        json!({ "encoding": "cp437", "by": "line", "strings": "cp437" })
    );
    assert_eq!(
        ask("strings/main.bas"),
        json!({ "encoding": "utf8", "by": "settings", "strings": "utf8" })
    );
    assert_eq!(
        ask("strings/greet.bm"),
        json!({ "encoding": "utf8", "by": "settings", "strings": "utf8" })
    );
    assert_eq!(
        ask("new.bas"),
        json!({ "encoding": "cp437", "by": null, "strings": "cp437" })
    );
    assert_eq!(
        ask("project/new.bas"),
        json!({ "encoding": "utf8", "by": "settings", "strings": "cp437" })
    );
    let answer = c.request("qb64rust/declaredEncoding", json!({ "uri": "untitled:1" }));
    assert_eq!(answer.response_result.unwrap(), Value::Null);
    c.shutdown().unwrap();
}

/// An open file is answered from its text, not from the disk.
#[test]
fn the_declared_encoding_of_an_open_file() {
    let dir = temp();
    std::fs::write(dir.path().join("p.bas"), "PRINT 1\n").unwrap();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "'$ENCODING:UTF8\nPRINT 1\n");
    let answer = c
        .request("qb64rust/declaredEncoding", json!({ "uri": u }))
        .response_result
        .unwrap();
    assert_eq!(answer, json!({ "encoding": "utf8", "by": "line", "strings": "cp437" }));
    c.shutdown().unwrap();
}

/// The same warning for a file declared by its own line, and none for a file that declares nothing.
#[test]
fn the_line_declares_and_nothing_declared() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "'$ENCODING:UTF8\nPRINT 1\n");
    let d = c.diagnostics(&u).unwrap();
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(
        d[0]["message"].as_str().unwrap().contains("`'$ENCODING:UTF8` line"),
        "{d:?}"
    );
    let plain = uri(dir.path(), "q.bas");
    c.open(&plain, "PRINT 1\n");
    assert_eq!(c.diagnostics(&plain).unwrap(), Vec::<Value>::new());
    c.shutdown().unwrap();
}

#[test]
fn burst_of_edits_parses_once() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "x = 1 +\n");
    c.change(&u, 2, "x = 1 + 2 +\n");
    c.change(&u, 3, "x = 1 + 2\ny = (\n");
    let d = c.diagnostics(&u).unwrap();
    assert_eq!(d.len(), 1);
    assert_eq!(at(&d[0]).0, 1);
    assert_eq!(c.diagnostics(&u), None, "a second parse was published");
    c.shutdown().unwrap();
}

#[test]
fn requests_on_a_program() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    let text = "bump 3\r\nDO\r\n  GOTO done\r\nLOOP\r\ndone:\r\nEND\r\nSUB bump (n)\r\n  PRINT n\r\nEND SUB\r\n";
    c.open(&u, text);
    let doc = json!({ "textDocument": { "uri": u } });

    let symbols = c
        .request("textDocument/documentSymbol", doc.clone())
        .response_result
        .unwrap();
    let names: Vec<_> = symbols
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["done", "bump"]);

    let folds = c.request("textDocument/foldingRange", doc).response_result.unwrap();
    let lines: Vec<_> = folds
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["startLine"].as_u64().unwrap(), f["endLine"].as_u64().unwrap()))
        .collect();
    assert!(lines.contains(&(1, 2)), "{lines:?}");
    assert!(lines.contains(&(6, 7)), "{lines:?}");

    let def = |c: &mut Client, line: u32, character: u32| {
        let params = json!({ "textDocument": { "uri": u }, "position": { "line": line, "character": character } });
        c.request("textDocument/definition", params).response_result.unwrap()
    };
    // Spec scenario: the call on line 1 goes to the header on line 7 (0-based 0 and 6).
    let d = def(&mut c, 0, 1);
    assert_eq!(d["uri"].as_str(), Some(u.as_str()));
    assert_eq!(d["range"]["start"], json!({ "line": 6, "character": 4 }));
    assert_eq!(
        def(&mut c, 2, 8)["range"]["start"],
        json!({ "line": 4, "character": 0 })
    );
    // `DO`, and a place without a name: nothing.
    assert_eq!(def(&mut c, 1, 1), Value::Null);
    assert_eq!(def(&mut c, 7, 0), Value::Null);
    c.shutdown().unwrap();
}

/// Over the protocol: the include's link, and the signature help of a built-in and of the program's SUB.
#[test]
fn links_and_signature_help() {
    let dir = temp();
    std::fs::write(dir.path().join("lib.bm"), "SUB hello (n)\r\nEND SUB\r\n").unwrap();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "'$INCLUDE: 'lib.bm'\r\nhello 1, \r\nx$ = LEFT$(\"ab\", \r\n");
    let links = c
        .request("textDocument/documentLink", json!({ "textDocument": { "uri": u } }))
        .response_result
        .unwrap();
    assert_eq!(links[0]["range"]["start"], json!({ "line": 0, "character": 12 }));
    assert!(links[0]["target"].as_str().unwrap().ends_with("/lib.bm"), "{links}");
    let help = |c: &mut Client, line: u32, character: u32| {
        let params = json!({ "textDocument": { "uri": u }, "position": { "line": line, "character": character } });
        c.request("textDocument/signatureHelp", params).response_result.unwrap()
    };
    let sub = help(&mut c, 1, 9);
    assert_eq!(sub["signatures"][0]["label"], "SUB hello (n)");
    assert_eq!(sub["activeParameter"], 1);
    let left = help(&mut c, 2, 17);
    assert_eq!(left["signatures"][0]["label"], "Left$(STRING, LONG) AS STRING");
    assert_eq!(left["activeParameter"], 1);
    assert_eq!(help(&mut c, 0, 3), Value::Null, "in a comment");
    c.shutdown().unwrap();
}

/// "Workspace symbols": the procedures and types of the program's files in the workspace folder, matched by the
/// query's characters in order; not a label, and not a file found only under the include root.
#[test]
fn workspace_symbols() {
    let root = temp();
    std::fs::write(root.path().join("rootlib.bm"), "SUB fromroot\r\nEND SUB\r\n").unwrap();
    let ws = temp();
    std::fs::write(
        ws.path().join("lib.bm"),
        "FUNCTION twice (n)\r\ntwice = n * 2\r\nEND FUNCTION\r\n",
    )
    .unwrap();
    let mut c = Client::start_in(root.path(), ws.path());
    let u = uri(ws.path(), "game.bas");
    let text = "'$INCLUDE: 'lib.bm'\r\n'$INCLUDE: 'rootlib.bm'\r\nTYPE Pt\r\nx AS LONG\r\nEND TYPE\r\ntop:\r\nSUB bump\r\nEND SUB\r\n";
    c.open(&u, text);
    // The parse answers the outline once it is done.
    c.request("textDocument/documentSymbol", json!({ "textDocument": { "uri": u } }));
    let names = |c: &mut Client, query: &str| -> Vec<(String, String)> {
        let r = c
            .request("workspace/symbol", json!({ "query": query }))
            .response_result
            .unwrap();
        let mut out: Vec<(String, String)> = r
            .as_array()
            .unwrap()
            .iter()
            .map(|s| {
                let file = s["location"]["uri"]
                    .as_str()
                    .unwrap()
                    .rsplit('/')
                    .next()
                    .unwrap()
                    .to_string();
                (s["name"].as_str().unwrap().to_string(), file)
            })
            .collect();
        out.sort();
        out
    };
    let pair = |n: &str, f: &str| (n.to_string(), f.to_string());
    assert_eq!(
        names(&mut c, ""),
        [
            pair("Pt", "game.bas"),
            pair("bump", "game.bas"),
            pair("twice", "lib.bm")
        ]
    );
    assert_eq!(names(&mut c, "BMP"), [pair("bump", "game.bas")]);
    assert_eq!(names(&mut c, "top"), Vec::<(String, String)>::new(), "a label");
    c.shutdown().unwrap();
}

/// "Colors of a program", "Growing a selection" and "Folding right after an edit": asked at once after an edit, before
/// the parse that follows it, all are of the text as it is now.
#[test]
fn colors_selections_and_folding_are_of_the_newest_text() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "CLS\n");
    let colors = |c: &mut Client| {
        let params = json!({ "textDocument": { "uri": u } });
        let found = c.request("textDocument/semanticTokens/full", params);
        found.response_result.unwrap()["data"].clone()
    };
    assert_eq!(colors(&mut c), json!([0, 0, 3, 0, 0]));
    c.change(&u, 2, "BEEP\nPRINT 12\n");
    assert_eq!(
        colors(&mut c),
        json!([0, 0, 4, 0, 0, 1, 0, 5, 0, 0, 0, 6, 2, 4, 0]),
        "right after an edit"
    );
    c.change(&u, 3, "\n\nPRINT 12\n");
    let at = json!({ "textDocument": { "uri": u }, "positions": [{ "line": 2, "character": 7 }] });
    let found = c.request("textDocument/selectionRange", at).response_result.unwrap();
    assert_eq!(found[0]["range"]["start"], json!({ "line": 2, "character": 6 }));
    c.change(&u, 4, "\nDO\n  CLS\nLOOP\n");
    let whole = json!({ "textDocument": { "uri": u } });
    let found = c.request("textDocument/foldingRange", whole).response_result.unwrap();
    assert_eq!(
        (&found[0]["startLine"], &found[0]["endLine"]),
        (&json!(1), &json!(2)),
        "{found}"
    );
    c.shutdown().unwrap();
}

/// "Reference page of a word": the page of a built-in and of a keyword at the cursor; none for a variable, nor for
/// the word in a comment.
#[test]
fn help_page_of_the_word_at_the_cursor() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(
        &u,
        "x$ = LEFT$(\"ab\", 1)\r\nFOR i = 1 TO 2: NEXT\r\n' CLS\r\n$CONSOLE:ONLY\r\n",
    );
    let page = |c: &mut Client, line: u32, character: u32| {
        let params = json!({ "textDocument": { "uri": u }, "position": { "line": line, "character": character } });
        c.request(qb64rust_lsp::HELP_PAGE, params).response_result.unwrap()
    };
    let site = "https://davidshq.github.io/qb64rust-website/docs/reference/";
    assert_eq!(page(&mut c, 0, 6), json!({ "url": format!("{site}left-str/") }));
    assert_eq!(
        page(&mut c, 0, 10),
        json!({ "url": format!("{site}left-str/") }),
        "just after the word"
    );
    assert_eq!(page(&mut c, 1, 1), json!({ "url": format!("{site}for/") }));
    assert_eq!(
        page(&mut c, 1, 10),
        json!({ "url": format!("{site}for/") }),
        "`TO`, on the page of `FOR`"
    );
    assert_eq!(page(&mut c, 0, 0), Value::Null, "a variable");
    assert_eq!(page(&mut c, 2, 3), Value::Null, "in a comment");
    assert_eq!(page(&mut c, 3, 0), json!({ "url": format!("{site}meta-console/") }));
    assert_eq!(page(&mut c, 3, 11), json!({ "url": format!("{site}meta-console/") }));
    // Asked at once after an edit, before the parse that follows it: the word there now.
    c.change(&u, 2, "x$ = LEFT$(\"ab\", 1)\r\nCLS\r\n");
    assert_eq!(
        page(&mut c, 1, 1),
        json!({ "url": format!("{site}cls/") }),
        "right after an edit"
    );
    c.shutdown().unwrap();
}

/// "Quick fix for a language extension": the error that names an `$EXTENSIONS` line gets an action that inserts
/// it at the top, with the document's line end; another error gets none. The compiler's own error gets one too:
/// `quick_fix_of_the_compilers_error` in the driver's tests.
#[test]
fn quick_fix_adds_the_extensions_line() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "' game\r\nENUM Hue\r\nRed\r\nEND ENUM\r\n");
    let range = json!({ "start": { "line": 1, "character": 0 }, "end": { "line": 1, "character": 4 } });
    let message = "`ENUM` is a language extension of QB64Rust, which this file does not turn on: add the line \
                   `$EXTENSIONS:ENUM` before its first statement";
    let other = json!({ "range": range, "message": "a BAD word", "source": "qb64rust" });
    let params = json!({
        "textDocument": { "uri": u },
        "range": range,
        "context": { "diagnostics": [{ "range": range, "message": message, "source": "qb64rust" }, other] },
    });
    let actions = c.request("textDocument/codeAction", params).response_result.unwrap();
    let fixes: Vec<&Value> = actions
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["kind"] == "quickfix")
        .collect();
    assert_eq!(fixes.len(), 1, "{actions}");
    assert_eq!(fixes[0]["title"], "Add the line `$EXTENSIONS:ENUM`");
    let edit = &fixes[0]["edit"]["changes"][u.as_str()][0];
    assert_eq!(edit["range"]["start"], json!({ "line": 0, "character": 0 }));
    assert_eq!(edit["newText"], "$EXTENSIONS:ENUM\r\n");
    assert_eq!(fixes[0]["diagnostics"][0]["message"], message);
    // A later `$EXTENSIONS:!ENUM` turns `ENUM` off again: a line at the top would change nothing, so no fix.
    let off = uri(dir.path(), "off.bas");
    c.open(&off, "' game\r\n$EXTENSIONS:!ENUM\r\nENUM Hue\r\nRed\r\nEND ENUM\r\n");
    let params = json!({
        "textDocument": { "uri": off },
        "range": range,
        "context": { "diagnostics": [{ "range": range, "message": message, "source": "qb64rust" }] },
    });
    let actions = c.request("textDocument/codeAction", params).response_result.unwrap();
    assert!(
        !actions.as_array().unwrap().iter().any(|a| a["kind"] == "quickfix"),
        "{actions}"
    );
    // Another feature turned off leaves the fix: `$EXTENSIONS:!MODULES` does not undo `$EXTENSIONS:ENUM`.
    let other_off = uri(dir.path(), "other_off.bas");
    c.open(
        &other_off,
        "' game\r\n$EXTENSIONS:!MODULES\r\nENUM Hue\r\nRed\r\nEND ENUM\r\n",
    );
    let params = json!({
        "textDocument": { "uri": other_off },
        "range": range,
        "context": { "diagnostics": [{ "range": range, "message": message, "source": "qb64rust" }] },
    });
    let actions = c.request("textDocument/codeAction", params).response_result.unwrap();
    assert_eq!(
        actions
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["kind"] == "quickfix")
            .count(),
        1,
        "{actions}"
    );
    c.shutdown().unwrap();
}

#[test]
fn request_for_a_document_not_open() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let doc = json!({ "textDocument": { "uri": uri(dir.path(), "none.bas") } });
    assert_eq!(
        c.request("textDocument/documentSymbol", doc).response_result.ok(),
        Some(json!([]))
    );
    c.shutdown().unwrap();
}

/// Enter after a block's first line, as an editor sends it: the text first, then the question.
#[test]
fn enter_adds_the_closing_line() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    let enter = |c: &mut Client, ch: &str| {
        let params = json!({
            "textDocument": { "uri": u },
            "position": { "line": 1, "character": 0 },
            "ch": ch,
            "options": { "tabSize": 2, "insertSpaces": true },
        });
        c.request("textDocument/onTypeFormatting", params)
            .response_result
            .unwrap()
    };
    c.open(&u, "FOR i = 1 TO 3\r\n\r\nPRINT 1\r\n");
    let at = |line: u32| json!({ "line": line, "character": 0 });
    assert_eq!(
        enter(&mut c, "\n"),
        json!([
            { "range": { "start": at(1), "end": at(1) }, "newText": "  " },
            { "range": { "start": at(2), "end": at(2) }, "newText": "NEXT\r\n" },
        ])
    );
    assert_eq!(enter(&mut c, "x"), json!([]), "only Enter");
    c.change(&u, 2, "FOR i = 1 TO 3\r\n\r\nNEXT\r\n");
    assert_eq!(enter(&mut c, "\n"), json!([]), "closed already");
    c.shutdown().unwrap();
}

/// The closing line needs a parse of the whole document, which takes long in a large one. Other requests are answered
/// meanwhile, and of several closing lines asked for at once only the last is worked out.
#[test]
fn a_closing_line_does_not_hold_up_other_requests() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    let mut text = String::from("FOR i = 1 TO 3\n\n");
    for i in 0..3000 {
        text.push_str(&format!("IF x{} = {i} THEN PRINT \"a\"\n", i % 50));
    }
    c.open(&u, &text);
    let params = json!({
        "textDocument": { "uri": u },
        "position": { "line": 1, "character": 0 },
        "ch": "\n",
        "options": { "tabSize": 4, "insertSpaces": true },
    });
    let enters: Vec<_> = (0..3)
        .map(|_| c.send_request("textDocument/onTypeFormatting", params.clone()))
        .collect();
    let snippets = c.send_request("qb64rust/snippets", Value::Null);
    let mut order = Vec::new();
    let mut last = Value::Null;
    while order.len() < 4 {
        let r = c.next_response();
        if r.id == enters[2] {
            last = r.response_result.unwrap();
        }
        order.push(r.id);
    }
    assert_eq!(order.last(), Some(&enters[2]), "the snippets do not wait for it");
    assert!(order.contains(&snippets));
    assert_eq!(last.as_array().unwrap().len(), 2, "the newest is answered in full");
    c.shutdown().unwrap();
}

#[test]
fn the_snippets_are_the_extensions() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let all = c.request("qb64rust/snippets", Value::Null).response_result.unwrap();
    let prefixes: Vec<_> = all
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["prefix"].as_str().unwrap())
        .collect();
    assert_eq!(
        prefixes,
        [
            "do", "dowhile", "for", "function", "if", "ifelse", "select", "sub", "type"
        ]
    );
    c.shutdown().unwrap();
}

#[test]
fn cancelled_request() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "SUB a\nEND SUB\n");
    // Within the debounce no parse has completed, so the request waits; then the client cancels it.
    let id = c.send_request("textDocument/documentSymbol", json!({ "textDocument": { "uri": u } }));
    c.notify("$/cancelRequest", json!({ "id": 1_000_000 }));
    let n: i32 = id.to_string().parse().unwrap();
    c.notify("$/cancelRequest", json!({ "id": n }));
    let r = c.response(&id);
    assert_eq!(
        r.response_result.unwrap_err().code,
        lsp_server::ErrorCode::RequestCanceled as i32
    );
    // A request after the parse is answered.
    assert!(c.diagnostics(&u).is_some());
    let r = c.request("textDocument/documentSymbol", json!({ "textDocument": { "uri": u } }));
    assert_eq!(r.response_result.unwrap().as_array().unwrap().len(), 1);
    c.shutdown().unwrap();
}

#[test]
fn closing_one_includer_keeps_the_others_diagnostics() {
    let dir = temp();
    std::fs::write(dir.path().join("common.bi"), "x = (\n").unwrap();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let common = uri(dir.path(), "common.bi");
    let a = uri(dir.path(), "a.bas");
    let b = uri(dir.path(), "b.bas");
    c.open(&a, "'$INCLUDE: 'common.bi'\n");
    assert_eq!(c.diagnostics(&common).unwrap().len(), 1);
    c.open(&b, "'$INCLUDE: 'common.bi'\n");
    assert_eq!(c.diagnostics(&b).unwrap(), Vec::<Value>::new());
    assert_eq!(c.diagnostics(&common).unwrap().len(), 1);
    // `b` published the include's diagnostics last; closing it leaves `a`, which still includes it.
    c.notify("textDocument/didClose", json!({ "textDocument": { "uri": b } }));
    let mut last = None;
    while let Some(d) = c.diagnostics(&common) {
        last = Some(d);
    }
    assert_eq!(last.map(|d| d.len()), Some(1));
    c.shutdown().unwrap();
}

fn format_params(u: &Uri) -> Value {
    json!({ "textDocument": { "uri": u }, "options": { "tabSize": 8, "insertSpaces": false } })
}

fn range_params(u: &Uri, start: (u32, u32), end: (u32, u32)) -> Value {
    json!({
        "textDocument": { "uri": u },
        "range": { "start": { "line": start.0, "character": start.1 }, "end": { "line": end.0, "character": end.1 } },
        "options": { "tabSize": 8, "insertSpaces": false },
    })
}

/// The edits of a formatting answer, as (start line, start character, end line, end character, new text).
fn edits(r: Response) -> Vec<(u64, u64, u64, u64, String)> {
    let v = r.response_result.unwrap();
    v.as_array()
        .unwrap()
        .iter()
        .map(|e| {
            let (s, t) = (&e["range"]["start"], &e["range"]["end"]);
            let n = |v: &Value| v.as_u64().unwrap();
            let text = e["newText"].as_str().unwrap().to_string();
            (
                n(&s["line"]),
                n(&s["character"]),
                n(&t["line"]),
                n(&t["character"]),
                text,
            )
        })
        .collect()
}

/// Formatting answers with one edit of the whole document, each line keeping its own line end, and writes nothing
/// (spec `editor/language-server`, "Formatting"); the request's `FormattingOptions` are not read.
#[test]
fn formatting_replaces_the_document() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "a   b\r\n  c  d\nlast");
    let got = edits(c.request("textDocument/formatting", format_params(&u)));
    assert_eq!(got, [(0, 0, 2, 4, "a b\r\n    c d\nlast".to_string())]);
    assert!(
        std::fs::read_dir(dir.path()).unwrap().next().is_none(),
        "no file is written"
    );
    c.shutdown().unwrap();
}

/// A document already formatted gets no edit ("Already formatted").
#[test]
fn formatting_an_unchanged_document() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "a b\r\nc\r\n");
    assert_eq!(edits(c.request("textDocument/formatting", format_params(&u))), []);
    c.shutdown().unwrap();
}

/// The settings come from `initializationOptions.format` ("Upper case keywords"), and a
/// `workspace/didChangeConfiguration` replaces them ("Setting changed").
#[test]
fn format_settings_from_the_client() {
    let dir = temp();
    let options = json!({ "format": { "keywordCase": "upper" } });
    let (mut c, _) = Client::start(dir.path(), options);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "print 1\n x\n");
    let got = edits(c.request("textDocument/formatting", format_params(&u)));
    assert_eq!(got[0].4, "PRINT 1\n    X\n");
    let settings = json!({ "settings": { "format": { "indentSize": 2, "keywordCase": "lower" } } });
    c.notify("workspace/didChangeConfiguration", settings);
    let got = edits(c.request("textDocument/formatting", format_params(&u)));
    assert_eq!(got[0].4, "print 1\n  x\n");
    c.shutdown().unwrap();
}

/// A program with an error: no edits, the diagnostics published, and a message naming the first error's file and
/// line ("Format failure").
#[test]
fn formatting_a_program_with_an_error() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "x = 1\r\ny = BAD\r\n");
    assert_eq!(c.diagnostics(&u).unwrap(), Vec::<Value>::new());
    assert_eq!(edits(c.request("textDocument/formatting", format_params(&u))), []);
    let d = c.diagnostics(&u).unwrap();
    assert_eq!(at(&d[0]), (1, 4, "a BAD word".to_string()));
    let shown = c
        .inbox
        .iter()
        .find(|n| n.method == "window/showMessage")
        .expect("a message");
    assert_eq!(shown.params["type"], 1);
    let text = shown.params["message"].as_str().unwrap();
    assert!(text.contains("p.bas, line 2"), "{text}");
    c.shutdown().unwrap();
}

/// Range formatting edits only the lines the range touches ("One line of a block"); a range that ends at the start of
/// a line leaves that line.
#[test]
fn range_formatting_edits_the_lines_of_the_range() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "a   1\n  b   2\nc   3\n");
    let got = edits(c.request("textDocument/rangeFormatting", range_params(&u, (1, 2), (1, 4))));
    assert_eq!(got, [(1, 0, 1, 7, "    b 2".to_string())]);
    let got = edits(c.request("textDocument/rangeFormatting", range_params(&u, (0, 0), (2, 0))));
    assert_eq!(got.iter().map(|e| e.0).collect::<Vec<_>>(), [0, 1]);
    c.shutdown().unwrap();
}

/// "One statement per line from the client": the setting comes from `initializationOptions.format`, and a line cut
/// in two is one edit of both, joined by the line's own line end, or the document's for a last line without one.
#[test]
fn one_statement_per_line_from_the_client() {
    let dir = temp();
    let options = json!({ "format": { "oneStatementPerLine": true } });
    let (mut c, _) = Client::start(dir.path(), options);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "x = 0: y = 0\r\nz = 1: w = 2");
    let got = edits(c.request("textDocument/formatting", format_params(&u)));
    assert_eq!(got[0].4, "x = 0\r\ny = 0\r\nz = 1\r\nw = 2");
    c.shutdown().unwrap();
}

/// "One packed line of several": a range over line 2 replaces it with its two lines, and line 5, the same text, is
/// not changed.
#[test]
fn range_formatting_of_one_packed_line() {
    let dir = temp();
    let options = json!({ "format": { "oneStatementPerLine": true } });
    let (mut c, _) = Client::start(dir.path(), options);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "a\nx = 0: y = 0\nb\nc\nx = 0: y = 0\n");
    let got = edits(c.request("textDocument/rangeFormatting", range_params(&u, (1, 0), (1, 3))));
    assert_eq!(got, [(1, 0, 1, 12, "x = 0\ny = 0".to_string())]);
    c.shutdown().unwrap();
}

/// The `window/showMessage` notifications in the client's inbox, as (type, text), taken out of it.
fn messages(c: &mut Client) -> Vec<(u64, String)> {
    let (shown, rest): (Vec<_>, Vec<_>) = c.inbox.drain(..).partition(|n| n.method == "window/showMessage");
    c.inbox = rest.into();
    shown
        .into_iter()
        .map(|n| {
            (
                n.params["type"].as_u64().unwrap(),
                n.params["message"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

/// "Format on save" and "After a settings change" (spec `editor/language-server`, "Warning for a rewrite setting
/// without effect"): the warning comes with the first of three answers, and again after the settings change.
#[test]
fn warning_for_a_rewrite_without_effect() {
    let dir = temp();
    let options = json!({ "format": { "blockIf": true, "autoLayout": false } });
    let (mut c, _) = Client::start(dir.path(), options);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "x  = 1\n");
    let want = (2, "`BlockIf` has no effect while `AutoLayout` is off".to_string());
    c.request("textDocument/formatting", format_params(&u));
    assert_eq!(messages(&mut c), [want]);
    for _ in 0..2 {
        c.request("textDocument/formatting", format_params(&u));
        assert_eq!(messages(&mut c), []);
    }
    let settings = json!({ "settings": { "format": { "blockIf": true, "autoIndent": false } } });
    c.notify("workspace/didChangeConfiguration", settings);
    c.request("textDocument/formatting", format_params(&u));
    let want = (2, "`BlockIf` has no effect while `AutoIndent` is off".to_string());
    assert_eq!(messages(&mut c), [want]);
    c.shutdown().unwrap();
}

/// The code actions are listed from the last parse with the stand-in of what the rewrites can do: on a packed line,
/// none on a line with nothing to rewrite or in a program with a syntax error.
#[test]
fn code_actions_from_the_parse() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "x = 0: y = 0\nx = 0\n");
    c.diagnostics(&u);
    let actions = |c: &mut Client, line: u32| -> Vec<String> {
        let params = json!({
            "textDocument": { "uri": u },
            "range": { "start": { "line": line, "character": 0 }, "end": { "line": line, "character": 0 } },
            "context": { "diagnostics": [] },
        });
        let r = c.request("textDocument/codeAction", params).response_result.unwrap();
        r.as_array()
            .unwrap()
            .iter()
            .map(|a| a["title"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(actions(&mut c, 0), ["Put each statement on its own line"]);
    assert_eq!(actions(&mut c, 1), Vec::<String>::new());
    c.change(&u, 2, "x = 0: y = (\n");
    assert_eq!(c.diagnostics(&u).map(|d| d.len()), Some(1));
    assert_eq!(actions(&mut c, 0), Vec::<String>::new(), "a syntax error");
    c.shutdown().unwrap();
}

/// An edit that comes while a document is formatted makes the answer `ContentModified`, so that no edit for an older
/// text is applied.
#[test]
fn formatting_refused_after_an_edit() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "SLOW  1\n");
    let id = c.send_request("textDocument/formatting", format_params(&u));
    c.change(&u, 2, "SLOW  2\n");
    assert_eq!(error_code(c.response(&id)), ErrorCode::ContentModified as i32);
    c.shutdown().unwrap();
}

/// A document closed and opened again with another text while it is formatted is a newer text too: its version is
/// the server's count, not one that starts again at the open.
#[test]
fn formatting_refused_after_close_and_open() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "SLOW  1\n");
    let id = c.send_request("textDocument/formatting", format_params(&u));
    c.notify("textDocument/didClose", json!({ "textDocument": { "uri": u } }));
    c.open(&u, "SLOW  2\n");
    assert_eq!(error_code(c.response(&id)), ErrorCode::ContentModified as i32);
    c.shutdown().unwrap();
}

#[test]
fn closing_clears_the_diagnostics() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let u = uri(dir.path(), "p.bas");
    c.open(&u, "x = (\n");
    assert_eq!(c.diagnostics(&u).unwrap().len(), 1);
    c.notify("textDocument/didClose", json!({ "textDocument": { "uri": u } }));
    assert_eq!(c.diagnostics(&u).unwrap(), Vec::<Value>::new());
    c.shutdown().unwrap();
}

// The program of an included file (OpenSpec change `include-file-program`; spec `editor/language-server`,
// "Program of an included file" and the requirements after it).

/// `(program, source)` of a `qb64rust/program` notification naming the program `u`.
fn owned_by(u: &Uri, source: &str) -> Option<(Option<String>, String)> {
    Some((Some(u.as_str().to_string()), source.to_string()))
}

/// `(program, source)` of a notification that the document is its own program.
fn own() -> Option<(Option<String>, String)> {
    Some((None, "none".to_string()))
}

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// "An open includer", "A .bas file that nothing includes" (its notification: "A .bas file that is its own
/// program").
#[test]
fn program_of_an_open_includer() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let (main, lib) = (uri(dir.path(), "main.bas"), uri(dir.path(), "lib.bm"));
    c.open(&main, "'$INCLUDE: 'lib.bm'\n");
    assert_eq!(c.program(&main), own());
    c.open(&lib, "SUB s\nEND SUB\n");
    assert_eq!(c.program(&lib), owned_by(&main, "open"));
    c.shutdown().unwrap();
}

/// "Through another include": the include of an include on disk.
#[test]
fn program_through_another_include() {
    let dir = temp();
    write(dir.path(), "all.bi", "'$INCLUDE: 'lib.bm'\n");
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let (main, lib) = (uri(dir.path(), "main.bas"), uri(dir.path(), "lib.bm"));
    c.open(&main, "'$INCLUDE: 'all.bi'\n");
    c.open(&lib, "SUB s\nEND SUB\n");
    assert_eq!(c.program(&lib), owned_by(&main, "open"));
    c.shutdown().unwrap();
}

/// "A .bas file that another program includes" ("A .bas file inside another program"), and "A chain of .bas
/// files": every document of the chain belongs to its top file.
#[test]
fn program_of_a_chain_of_bas_files() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let (main, mid, lib) = (
        uri(dir.path(), "main.bas"),
        uri(dir.path(), "mid.bas"),
        uri(dir.path(), "lib.bm"),
    );
    c.open(&main, "'$INCLUDE: 'mid.bas'\n");
    c.open(&mid, "'$INCLUDE: 'lib.bm'\n");
    c.open(&lib, "SUB s\nEND SUB\n");
    assert_eq!(c.program(&main), own());
    assert_eq!(c.program(&mid), owned_by(&main, "open"));
    let mut last = None;
    while let Some(p) = c.program(&lib) {
        last = Some(p);
    }
    assert_eq!(last, owned_by(&main, "open"));
    c.shutdown().unwrap();
}

/// "The includer opens later" and "The includer no longer includes it"; the owner changes and is told again.
#[test]
fn program_changes_with_its_includer() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let (main, lib) = (uri(dir.path(), "main.bas"), uri(dir.path(), "lib.bm"));
    c.open(&lib, "SUB s\nEND SUB\n");
    assert_eq!(c.program(&lib), own());
    c.open(&main, "'$INCLUDE: 'lib.bm'\nPRINT 1\n");
    assert_eq!(c.program(&lib), owned_by(&main, "open"));
    // The `$INCLUDE` line removed: after the next parse `lib.bm` is its own program.
    c.change(&main, 2, "PRINT 1\n");
    assert_eq!(c.program(&lib), own());
    c.shutdown().unwrap();
}

/// The includer closes: its document goes, so the include file is its own program again (it is not on disk).
#[test]
fn program_after_the_includer_closes() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let (main, lib) = (uri(dir.path(), "main.bas"), uri(dir.path(), "lib.bm"));
    c.open(&main, "'$INCLUDE: 'lib.bm'\n");
    c.open(&lib, "SUB s\nEND SUB\n");
    assert_eq!(c.program(&lib), owned_by(&main, "open"));
    c.close(&main);
    assert_eq!(c.program(&lib), own());
    c.shutdown().unwrap();
}

/// "Two programs include the file": `main` of the settings file before the one opened first.
#[test]
fn settings_main_before_the_first_opened() {
    let dir = temp();
    write(dir.path(), "qb64rust.toml", "[project]\nmain = \"game.bas\"\n");
    write(dir.path(), "game.bas", "'$INCLUDE: 'lib.bm'\n");
    write(dir.path(), "tests/rules_test.bas", "'$INCLUDE: '../lib.bm'\n");
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let (game, rules, lib) = (
        uri(dir.path(), "game.bas"),
        uri(dir.path(), "tests/rules_test.bas"),
        uri(dir.path(), "lib.bm"),
    );
    c.open(&rules, "'$INCLUDE: '../lib.bm'\n");
    c.open(&game, "'$INCLUDE: 'lib.bm'\n");
    c.open(&lib, "SUB s\nEND SUB\n");
    let mut last = None;
    while let Some(p) = c.program(&lib) {
        last = Some(p);
    }
    assert_eq!(last, owned_by(&game, "settings"));
    c.shutdown().unwrap();
}

/// "Main does not include the document": the lookup goes on to the open documents.
#[test]
fn settings_main_that_does_not_include_the_document() {
    let dir = temp();
    write(dir.path(), "qb64rust.toml", "[project]\nmain = \"game.bas\"\n");
    write(dir.path(), "game.bas", "PRINT 1\n");
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let (tool, tools) = (uri(dir.path(), "tool.bas"), uri(dir.path(), "tools.bm"));
    c.open(&tool, "'$INCLUDE: 'tools.bm'\n");
    c.open(&tools, "SUB s\nEND SUB\n");
    let mut last = None;
    while let Some(p) = c.program(&tools) {
        last = Some(p);
    }
    assert_eq!(last, owned_by(&tool, "open"));
    c.shutdown().unwrap();
}

/// "The settings file changes": `main` changed on disk, with no edit of the include file.
#[test]
fn settings_file_changes_the_program() {
    let dir = temp();
    write(dir.path(), "qb64rust.toml", "[project]\nmain = \"game.bas\"\n");
    write(dir.path(), "game.bas", "'$INCLUDE: 'lib.bm'\n");
    write(dir.path(), "editor.bas", "'$INCLUDE: 'lib.bm'\n");
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let lib = uri(dir.path(), "lib.bm");
    c.open(&lib, "SUB s\nEND SUB\n");
    assert_eq!(c.program(&lib), owned_by(&uri(dir.path(), "game.bas"), "settings"));
    write(dir.path(), "qb64rust.toml", "[project]\nmain = \"editor.bas\"\n");
    let change = json!({ "changes": [{ "uri": uri(dir.path(), "qb64rust.toml"), "type": 2 }] });
    c.notify("workspace/didChangeWatchedFiles", change);
    assert_eq!(c.program(&lib), owned_by(&uri(dir.path(), "editor.bas"), "settings"));
    c.shutdown().unwrap();
}

/// "Dependencies fetched": `qb64rust.lock` changed on disk makes the server read the settings again, with no edit. The
/// settings file is changed without a notice of its own, so only the lock file's notice can show it.
#[test]
fn the_lock_file_makes_the_settings_read_again() {
    let dir = temp();
    write(dir.path(), "qb64rust.toml", "[project]\nmain = \"game.bas\"\n");
    write(dir.path(), "game.bas", "'$INCLUDE: 'lib.bm'\n");
    write(dir.path(), "editor.bas", "'$INCLUDE: 'lib.bm'\n");
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let lib = uri(dir.path(), "lib.bm");
    c.open(&lib, "SUB s\nEND SUB\n");
    assert_eq!(c.program(&lib), owned_by(&uri(dir.path(), "game.bas"), "settings"));
    write(dir.path(), "qb64rust.toml", "[project]\nmain = \"editor.bas\"\n");
    let change = json!({ "changes": [{ "uri": uri(dir.path(), "qb64rust.lock"), "type": 1 }] });
    c.notify("workspace/didChangeWatchedFiles", change);
    assert_eq!(c.program(&lib), owned_by(&uri(dir.path(), "editor.bas"), "settings"));
    c.shutdown().unwrap();
}

/// "Main is included by another program": the file `main` names is its own program.
#[test]
fn settings_main_is_its_own_program() {
    let dir = temp();
    write(dir.path(), "qb64rust.toml", "[project]\nmain = \"game.bas\"\n");
    write(dir.path(), "game.bas", "PRINT 1\n");
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let (game, test) = (uri(dir.path(), "game.bas"), uri(dir.path(), "game_test.bas"));
    c.open(&test, "'$INCLUDE: 'game.bas'\n");
    c.open(&game, "PRINT 1\n");
    let mut last = None;
    while let Some(p) = c.program(&game) {
        last = Some(p);
    }
    assert_eq!(last, own());
    c.shutdown().unwrap();
}

/// "The program is not open" ("Found on disk") and "A test file beside the program".
#[test]
fn program_found_on_disk_before_its_test() {
    let dir = temp();
    write(dir.path(), "game_test.bas", "'$INCLUDE: 'lib.bm'\n");
    write(dir.path(), "game.bas", "'$INCLUDE: 'lib.bm'\n");
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let lib = uri(dir.path(), "lib.bm");
    c.open(&lib, "SUB s\nEND SUB\n");
    assert_eq!(c.program(&lib), owned_by(&uri(dir.path(), "game.bas"), "disk"));
    c.shutdown().unwrap();
}

/// "The top of a chain on disk".
#[test]
fn program_at_the_top_of_a_chain_on_disk() {
    let dir = temp();
    write(dir.path(), "main.bas", "'$INCLUDE: 'mid.bas'\n");
    write(dir.path(), "mid.bas", "'$INCLUDE: 'lib.bm'\n");
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let lib = uri(dir.path(), "lib.bm");
    c.open(&lib, "SUB s\nEND SUB\n");
    assert_eq!(c.program(&lib), owned_by(&uri(dir.path(), "main.bas"), "disk"));
    c.shutdown().unwrap();
}

/// The program found on disk opens: the include file's program is the same, now found as an open document, and the
/// client is told so.
#[test]
fn program_on_disk_that_opens() {
    let dir = temp();
    write(dir.path(), "main.bas", "'$INCLUDE: 'lib.bm'\n");
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let (main, lib) = (uri(dir.path(), "main.bas"), uri(dir.path(), "lib.bm"));
    c.open(&lib, "SUB s\nEND SUB\n");
    assert_eq!(c.program(&lib), owned_by(&main, "disk"));
    c.open(&main, "'$INCLUDE: 'lib.bm'\n");
    assert_eq!(c.program(&main), own());
    assert_eq!(c.program(&lib), owned_by(&main, "open"));
    c.shutdown().unwrap();
}

/// "A .bas file whose includer is not open".
#[test]
fn bas_file_whose_includer_is_on_disk() {
    let dir = temp();
    write(dir.path(), "main.bas", "'$INCLUDE: 'other.bas'\n");
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let other = uri(dir.path(), "other.bas");
    c.open(&other, "PRINT 1\n");
    assert_eq!(c.program(&other), owned_by(&uri(dir.path(), "main.bas"), "disk"));
    c.shutdown().unwrap();
}

/// "The program is one folder up", within the workspace folder the client names (task 4.3); without it the
/// search stays in the document's folder ("No program").
#[test]
fn program_one_folder_up_in_the_workspace() {
    let dir = temp();
    write(dir.path(), "src/game.bas", "'$INCLUDE: 'lib/draw.bm'\n");
    let draw = uri(dir.path(), "src/lib/draw.bm");
    let mut c = Client::start_in(dir.path(), dir.path());
    c.open(&draw, "SUB d\nEND SUB\n");
    assert_eq!(c.program(&draw), owned_by(&uri(dir.path(), "src/game.bas"), "disk"));
    c.shutdown().unwrap();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    c.open(&draw, "SUB d\nEND SUB\n");
    assert_eq!(c.program(&draw), own());
    c.shutdown().unwrap();
}

/// "Check of an include file", "Error elsewhere in a program that is not open": the check counts the program's
/// errors and publishes for the open document only; the parse publishes nothing under the main file's uri.
#[test]
fn check_of_an_include_file_of_a_program_on_disk() {
    let dir = temp();
    write(
        dir.path(),
        "main.bas",
        "'$INCLUDE: 'lib.bm'\nSUB draw\nx = BAD\ny = (\nEND SUB\n",
    );
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let (main, lib) = (uri(dir.path(), "main.bas"), uri(dir.path(), "lib.bm"));
    c.open(&lib, "SUB s\ndraw\nEND SUB\n");
    assert_eq!(c.program(&lib), owned_by(&main, "disk"));
    let r = c.request(qb64rust_lsp::CHECK, check_params(&lib));
    // The stand-in check's `BAD` in `main.bas` (the stand-in does not count the parser's error on line 4).
    assert_eq!(r.response_result.unwrap()["errors"], 1);
    assert_eq!(c.last_diagnostics(&lib).unwrap(), Vec::<Value>::new());
    assert!(
        !c.inbox
            .iter()
            .any(|n| n.method == "textDocument/publishDiagnostics" && n.params["uri"] == main.as_str()),
        "published for main.bas: {:?}",
        c.inbox
    );
    c.shutdown().unwrap();
}

/// An include file of a program on disk closes while another of its files stays open: its diagnostics are cleared,
/// since that program publishes for open documents only.
#[test]
fn closing_one_include_file_of_a_program_on_disk() {
    let dir = temp();
    write(dir.path(), "main.bas", "'$INCLUDE: 'a.bm'\n'$INCLUDE: 'b.bm'\n");
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let (main, a, b) = (
        uri(dir.path(), "main.bas"),
        uri(dir.path(), "a.bm"),
        uri(dir.path(), "b.bm"),
    );
    c.open(&a, "x = (\n");
    c.open(&b, "SUB s\nEND SUB\n");
    assert_eq!(c.program(&a), owned_by(&main, "disk"));
    assert_eq!(c.program(&b), owned_by(&main, "disk"));
    assert_eq!(c.last_diagnostics(&a).map(|d| d.len()), Some(1));
    c.close(&a);
    assert_eq!(c.last_diagnostics(&a), Some(Vec::new()));
    c.shutdown().unwrap();
}

/// "Definition in the main file": the parser's definition of a SUB the program's main file defines, not open.
#[test]
fn definition_in_the_main_file_on_disk() {
    let dir = temp();
    let mut text = String::from("'$INCLUDE: 'lib.bm'\n");
    for _ in 0..38 {
        text.push_str("PRINT 1\n");
    }
    text.push_str("SUB draw\nEND SUB\n");
    write(dir.path(), "main.bas", &text);
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let (main, lib) = (uri(dir.path(), "main.bas"), uri(dir.path(), "lib.bm"));
    c.open(&lib, "SUB s\ndraw\nEND SUB\n");
    assert_eq!(c.program(&lib), owned_by(&main, "disk"));
    let params = json!({ "textDocument": { "uri": lib }, "position": { "line": 1, "character": 1 } });
    let d = c.request("textDocument/definition", params).response_result.unwrap();
    assert_eq!(d["uri"].as_str(), Some(main.as_str()));
    assert_eq!(d["range"]["start"]["line"], 39);
    // The outline is the document's own.
    let symbols = c
        .request("textDocument/documentSymbol", json!({ "textDocument": { "uri": lib } }))
        .response_result
        .unwrap();
    let names: Vec<_> = symbols.as_array().unwrap().iter().map(|s| s["name"].clone()).collect();
    assert_eq!(names, [json!("s")]);
    c.shutdown().unwrap();
}

/// "Check of a lone include file" and "Syntax error in a lone include file", and the notification of "No
/// program": the check counts the parser's errors only, and never runs the rest of the front end.
#[test]
fn lone_include_file_checks_its_syntax_only() {
    let dir = temp();
    let (mut c, _) = Client::start_with(dir.path(), Value::Null, never);
    let lib = uri(dir.path(), "lib.bm");
    c.open(&lib, "SUB s\nCALL missing\nEND SUB\n");
    assert_eq!(c.program(&lib), own());
    let r = c.request(qb64rust_lsp::CHECK, check_params(&lib));
    assert_eq!(r.response_result.unwrap(), json!({ "errors": 0, "warnings": 0 }));
    assert_eq!(c.last_diagnostics(&lib).unwrap(), Vec::<Value>::new());
    c.change(&lib, 2, "SUB s\nx = 1 +\nEND SUB\n");
    let r = c.request(qb64rust_lsp::CHECK, check_params(&lib));
    assert_eq!(r.response_result.unwrap()["errors"], 1);
    let d = c.last_diagnostics(&lib).unwrap();
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(at(&d[0]).0, 1);
    c.shutdown().unwrap();
}

/// "Formatting an included file" with the stand-in formatter: the document's own text is laid out, not the
/// program's main file, and the answer edits the document only (range formatting too).
#[test]
fn formatting_an_include_file_of_an_open_program() {
    let dir = temp();
    let (mut c, _) = Client::start(dir.path(), Value::Null);
    let (main, lib) = (uri(dir.path(), "main.bas"), uri(dir.path(), "lib.bm"));
    c.open(&main, "'$INCLUDE: 'lib.bm'\n");
    c.open(&lib, "a   b\nc   d\n");
    assert_eq!(c.program(&lib), owned_by(&main, "open"));
    let got = edits(c.request("textDocument/formatting", format_params(&lib)));
    assert_eq!(got, [(0, 0, 2, 0, "a b\nc d\n".to_string())]);
    let got = edits(c.request("textDocument/rangeFormatting", range_params(&lib, (1, 0), (1, 3))));
    assert_eq!(got, [(1, 0, 1, 5, "c d".to_string())]);
    c.shutdown().unwrap();
}

/// The answer to `workspace/willRenameFiles` for `old` moved to `new`, both in `dir`, with `searchIn` the folder `dir`
/// unless `lone`: each edit as (file's uri, line, new text), sorted, and the messages shown.
fn will_rename(c: &mut Client, dir: &Path, (old, new): (&str, &str), lone: bool) -> (Vec<Edit>, Vec<String>) {
    let mut params = json!({ "files": [{ "oldUri": uri(dir, old), "newUri": uri(dir, new) }] });
    if !lone {
        params["searchIn"] = json!(from_path(dir));
    }
    let answer = c.request("workspace/willRenameFiles", params).response_result.unwrap();
    let mut found = Vec::new();
    for (file, list) in answer["changes"].as_object().into_iter().flatten() {
        for e in list.as_array().unwrap() {
            let line = e["range"]["start"]["line"].as_u64().unwrap();
            found.push((file.clone(), line, e["newText"].as_str().unwrap().to_string()));
        }
    }
    found.sort();
    let is_message = |n: &Notification| n.method == "window/showMessage";
    let messages = c.inbox.iter().filter(|n| is_message(n)).map(|n| {
        let text = n.params["message"].as_str().unwrap();
        text.to_string()
    });
    let messages = messages.collect();
    c.inbox.retain(|n| !is_message(n));
    (found, messages)
}

type Edit = (String, u64, String);

fn edit(dir: &Path, file: &str, line: u64, text: &str) -> Edit {
    (uri(dir, file).as_str().to_string(), line, text.to_string())
}

/// "Two programs that are not open", and "A file that nothing includes".
#[test]
fn will_rename_finds_the_lines_of_closed_programs() {
    let dir = temp();
    let d = dir.path();
    write(d, "rules/army.bm", "");
    write(d, "cws.bas", "PRINT 1\n'$INCLUDE: 'rules/army.bm'\n");
    write(d, "tests/rules_test.bas", "'$INCLUDE: '../rules/army.bm'\n");
    write(d, "notes.txt", "");
    let (mut c, _) = Client::start(d, Value::Null);
    let (found, messages) = will_rename(&mut c, d, ("rules/army.bm", "rules/army_rules.bm"), false);
    assert_eq!(
        found,
        [
            edit(d, "cws.bas", 1, "rules/army_rules.bm"),
            edit(d, "tests/rules_test.bas", 0, "../rules/army_rules.bm"),
        ]
    );
    assert_eq!(messages, [""; 0]);
    let (found, messages) = will_rename(&mut c, d, ("notes.txt", "n.txt"), false);
    assert!(found.is_empty() && messages.is_empty());
    c.shutdown().unwrap();
}

/// "Unsaved text": an open document counts with its text, on the line where the text has it.
#[test]
fn will_rename_reads_unsaved_text() {
    let dir = temp();
    let d = dir.path();
    write(d, "a.bi", "");
    write(d, "main.bas", "'$INCLUDE: 'a.bi'\n");
    let (mut c, _) = Client::start(d, Value::Null);
    c.open(&uri(d, "main.bas"), "PRINT 1\nPRINT 2\n'$INCLUDE: 'a.bi'\n");
    let (found, _) = will_rename(&mut c, d, ("a.bi", "b.bi"), false);
    assert_eq!(found, [edit(d, "main.bas", 2, "b.bi")]);
    c.change(&uri(d, "main.bas"), 2, "PRINT 1\n");
    let (found, _) = will_rename(&mut c, d, ("a.bi", "b.bi"), false);
    assert_eq!(found, []);
    c.shutdown().unwrap();
}

/// "A moved file's own lines", under the file's old place, and "A folder".
#[test]
fn will_rename_of_a_moved_file_and_a_folder() {
    let dir = temp();
    let d = dir.path();
    write(d, "rules/army.bm", "'$INCLUDE: 'leaders.bm'\n");
    write(d, "rules/leaders.bm", "");
    write(d, "cws.bas", "'$INCLUDE: 'rules/army.bm'\n");
    let (mut c, _) = Client::start(d, Value::Null);
    let (found, _) = will_rename(&mut c, d, ("rules/army.bm", "army.bm"), false);
    assert_eq!(
        found,
        [
            edit(d, "cws.bas", 0, "army.bm"),
            edit(d, "rules/army.bm", 0, "rules/leaders.bm"),
        ]
    );
    let (found, _) = will_rename(&mut c, d, ("rules", "law"), false);
    assert_eq!(found, [edit(d, "cws.bas", 0, "law/army.bm")]);
    c.shutdown().unwrap();
}

/// "A module" and "The main file": the server says what it does not change.
#[test]
fn will_rename_says_what_still_names_the_file() {
    let dir = temp();
    let d = dir.path();
    write(d, "words.bas", "$EXTENSIONS:MODULES\nMODULE Words\n");
    write(d, "game.bas", "PRINT 1\n");
    write(d, "qb64rust.toml", "[project]\nmain = \"game.bas\"\n");
    let (mut c, _) = Client::start(d, Value::Null);
    let (found, messages) = will_rename(&mut c, d, ("words.bas", "text.bas"), false);
    assert_eq!(found, []);
    assert!(
        messages.len() == 1 && messages[0].contains("`IMPORT` finds a module") && messages[0].contains("`Words`"),
        "{messages:?}"
    );
    let (_, messages) = will_rename(&mut c, d, ("game.bas", "play.bas"), false);
    assert!(
        messages.len() == 1 && messages[0].starts_with("`qb64rust.toml` still names `game.bas`"),
        "{messages:?}"
    );
    c.shutdown().unwrap();
}

/// "Too many files": the edits found are given, with a message.
#[test]
fn will_rename_stops_at_the_limit() {
    let dir = temp();
    let d = dir.path();
    write(d, "a.bi", "");
    for i in 0..qb64rust_lsp::moved_files::MAX_FILES {
        std::fs::write(d.join(format!("p{i}.bas")), "").unwrap();
    }
    let (mut c, _) = Client::start(d, Value::Null);
    let (_, messages) = will_rename(&mut c, d, ("a.bi", "b.bi"), false);
    assert!(
        messages.len() == 1 && messages[0].contains("first 2000 BASIC files"),
        "{messages:?}"
    );
    c.shutdown().unwrap();
}

/// "A client that names no folder": the workspace folder that holds the file is looked in.
#[test]
fn will_rename_without_search_in() {
    let dir = temp();
    let d = dir.path();
    write(d, "ws/rules/army.bm", "");
    write(d, "ws/cws.bas", "'$INCLUDE: 'rules/army.bm'\n");
    write(d, "other.bas", "'$INCLUDE: 'ws/rules/army.bm'\n");
    let mut c = Client::start_in(d, &d.join("ws"));
    let (found, _) = will_rename(&mut c, d, ("ws/rules/army.bm", "ws/rules/x.bm"), true);
    assert_eq!(found, [edit(d, "ws/cws.bas", 0, "rules/x.bm")]);
    c.shutdown().unwrap();
}
