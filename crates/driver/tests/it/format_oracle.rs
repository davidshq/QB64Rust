//! Tier 1 check of the format oracle (spec `testing/format-oracle`, "Tier 1 checks"; design D6 of `m5b-formatter`):
//! every recording under `tests\format\` against the formatter, in process, with QB64pe's default layout settings,
//! and each recording under `tests\format\settings\<variant>\` with the defaults and that variant's setting
//! (`m5b-format-settings`, design D1: the folder name is the `-f:` setting, read by `Settings::set`). The programs
//! under each variant must be those `tests\format\settings.list` names.
//!
//! For each recorded program:
//! - the source checks without errors and is formatted; the text must equal the recording with line endings taken
//!   as LF, unless `tests\format\known_differences.list` names the program (shrink-only: a listed program that
//!   comes to equal its recording fails until it is taken off), or the recording's `<name>.divergences` names a row
//!   of `DIVERGENCES-QB64PE.md` (design D8);
//! - the formatted text is the same program: its typed dump equals the source's (the dump names no source position
//!   and writes names in capitals, and formatting keeps every line where it is);
//! - formatting the formatted text again changes nothing.
//!
//! The sources are loaded as `inputs.rs` loads them: includes from the program's folder (a corpus program's from its
//! `<name>.files`), the compiler root `tests\upstream\root`; the upstream programs of QB64pe's own code
//! (`upstream/qb64pe/`) from the clone's copy of their folder, and skipped with a note when the clone is missing.
//!
//! The test prints the statement forms of the parser (node kinds, and built-in statements by name) that no recorded
//! program reaches, for the close of the change (design D6).
//!
//! Time: measured at the close of each group of `m5b-formatter` and of `m5b-format-settings` (debug build, all
//! cores), in the lines below.
//! 2026-10-25, layout not built yet (every line written as read): 0.84 s for 1,180 programs.
//! 2026-10-25, layout built (group 4): 1.0 s for 1,180 programs, 1,179 equal to their recording.
//! 2026-10-25, with the other settings (`m5b-format-settings` group 3): 1.5 s for 1,345 programs, 162 of them
//! under the six variants; all but one of the 1,345 equal to their recording or covered by a divergence.
//! 2026-11-13, with the three rewrites of each default recording (`format-statement-lines` task 5.1): 1.6 s before,
//! 2.7 s after, and 375 s with their C++ compared too, which [`rewrites_give_the_same_cpp`] does for `just full`.

use crate::support::repo;
use qb64rust_base::layout::Settings;
use qb64rust_base::show_bytes;
use qb64rust_driver::{FileLoader, Frontend, build, format_program, frontend_with};
use qb64rust_syntax::SyntaxKind;
use qb64rust_syntax::tree::{Element, Node};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The set of the oracle and the folder of its sources.
const SETS: [(&str, &str); 4] = [
    ("corpus", "tests/corpus"),
    ("upstream", "tests/upstream/compile_tests"),
    ("snippets", "tests/snippets"),
    ("programs", "tests/programs"),
];

/// The upstream programs that include QB64pe's own sources relative to their place in the clone: their path within
/// the `upstream` set starts with this.
const UPSTREAM_QB64PE: &str = "qb64pe/";

/// The folder of the recordings under the other settings: `settings/<variant>/<set>/<path>`, the variant named by
/// its `-f:` setting (`autoindentsize=2`).
const SETTINGS: &str = "settings";

/// One recorded program.
struct Program {
    /// `<set>/<path within the set without .bas>`, with `/`; under another setting
    /// `settings/<variant>/<set>/<path without .bas>`.
    name: String,
    source: PathBuf,
    recording: PathBuf,
    /// Where its includes are looked up from (as the program standing in that folder).
    base: PathBuf,
    /// The defaults, or the defaults with the variant's setting.
    settings: Settings,
    /// It includes QB64pe's own sources, so it checks only with the reference clone.
    needs_clone: bool,
}

/// The recordings of each set under `dir` (the defaults' folder, or a variant's), named with `prefix`.
fn recordings_in(dir: &Path, prefix: &str, settings: Settings, out: &mut Vec<Program>) {
    for (set, folder) in SETS {
        let mut found = Vec::new();
        walk(&dir.join(set), &mut found);
        found.sort();
        for rec in found {
            let rel = rec.strip_prefix(dir.join(set)).unwrap().to_path_buf();
            let rel_name = rel.with_extension("").to_string_lossy().replace('\\', "/");
            let name = format!("{prefix}{set}/{rel_name}");
            let source = repo().join(folder).join(&rel);
            let needs_clone = set == "upstream" && rel_name.starts_with(UPSTREAM_QB64PE);
            let base = match build::clone_root() {
                Some(clone) if needs_clone => clone.join("tests/compile_tests").join(&rel),
                _ => beside_files(&source),
            };
            out.push(Program {
                name,
                source,
                recording: rec,
                base,
                settings,
                needs_clone,
            });
        }
    }
}

/// The variants recorded: each folder under `settings/`, with its settings.
fn variants() -> Vec<(String, Settings)> {
    let Ok(entries) = std::fs::read_dir(repo().join("tests/format").join(SETTINGS)) else {
        return Vec::new();
    };
    let mut out: Vec<_> = entries
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .map(|p| {
            let variant = p.file_name().unwrap().to_string_lossy().into_owned();
            let (name, value) = variant
                .split_once('=')
                .unwrap_or_else(|| panic!("{SETTINGS}/{variant}: not a <setting>=<value> folder"));
            let mut settings = Settings::default();
            match settings.set(name, value) {
                Ok(true) => {}
                Ok(false) => panic!("{SETTINGS}/{variant}: not a layout setting"),
                Err(e) => panic!("{SETTINGS}/{variant}: {e}"),
            }
            (variant, settings)
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn recordings() -> Vec<Program> {
    let format = repo().join("tests/format");
    let mut out = Vec::new();
    recordings_in(&format, "", Settings::default(), &mut out);
    for (variant, settings) in variants() {
        recordings_in(
            &format.join(SETTINGS).join(&variant),
            &format!("{SETTINGS}/{variant}/"),
            settings,
            &mut out,
        );
    }
    out
}

/// What `settings.list` names and a variant's folder lacks or holds besides, as messages.
fn settings_list_mismatches(programs: &[Program]) -> Vec<String> {
    let listed: BTreeSet<String> = list_lines(&repo().join("tests/format/settings.list"))
        .into_iter()
        .map(|l| l.trim().trim_end_matches(".bas").trim_end_matches(".BAS").to_string())
        .collect();
    let mut problems = Vec::new();
    for (variant, _) in variants() {
        let prefix = format!("{SETTINGS}/{variant}/");
        let recorded: BTreeSet<String> = programs
            .iter()
            .filter_map(|p| p.name.strip_prefix(&prefix).map(str::to_string))
            .collect();
        for missing in listed.difference(&recorded) {
            problems.push(format!("{prefix}{missing}: listed in settings.list, not recorded"));
        }
        for extra in recorded.difference(&listed) {
            problems.push(format!("{prefix}{extra}: recorded, not in settings.list"));
        }
    }
    problems
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries {
        let p = e.unwrap().path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("bas")) {
            out.push(p);
        }
    }
}

/// A corpus program's included files lie in its `<name>.files` folder (`inputs.rs` `beside_files`).
fn beside_files(path: &Path) -> PathBuf {
    let files = path.with_extension("files");
    match path.file_name() {
        Some(name) if files.is_dir() => files.join(name),
        _ => path.to_path_buf(),
    }
}

fn load(p: &Program, bytes: Vec<u8>) -> Frontend {
    let root = repo().join("tests/upstream/root");
    let display = p.source.to_string_lossy().into_owned();
    frontend_with(&display, bytes, |file| Box::new(FileLoader::new(&root, file, &p.base)))
}

/// The text with each CR LF as LF, byte for byte otherwise.
fn lf(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    for (i, &c) in bytes.iter().enumerate() {
        if !(c == b'\r' && bytes.get(i + 1) == Some(&b'\n')) {
            out.push(c);
        }
    }
    out
}

/// The first line where two texts differ, for a message.
fn first_difference(want: &[u8], got: &[u8]) -> String {
    let (want, got) = (lf(want), lf(got));
    let (a, b): (Vec<_>, Vec<_>) = (
        want.split(|&c| c == b'\n').collect(),
        got.split(|&c| c == b'\n').collect(),
    );
    for (n, (x, y)) in a.iter().zip(&b).enumerate() {
        if x != y {
            return format!("line {}: recorded {:?}, got {:?}", n + 1, show_bytes(x), show_bytes(y));
        }
    }
    format!("line {}: one text goes on", a.len().min(b.len()) + 1)
}

/// The lines of a list file without its comments ('#' to the end of the line) and blank lines, each as text (the
/// lists are ASCII).
fn list_lines(path: &Path) -> Vec<String> {
    let bytes = std::fs::read(path).unwrap_or_default();
    bytes
        .split(|&c| c == b'\n')
        .map(|l| l.split(|&c| c == b'#').next().unwrap_or_default())
        .map(|l| {
            l.iter()
                .map(|&b| char::from(b))
                .collect::<String>()
                .trim_end_matches('\r')
                .to_string()
        })
        .filter(|l| !l.trim().is_empty())
        .collect()
}

fn first_error(fe: &Frontend) -> String {
    let d = fe.diagnostics.errors().next().expect("an error");
    let (line, col) = fe.map.file(d.span.file).line_col(d.span.start);
    format!("{line}:{col}: {}", d.message)
}

/// The rows a `.divergences` sidecar names ('#' starts a comment).
fn divergence_rows(path: &Path) -> Vec<String> {
    list_lines(path).into_iter().map(|l| l.trim().to_string()).collect()
}

/// `known_differences.list`: name -> reason.
fn known_differences() -> BTreeMap<String, String> {
    list_lines(&repo().join("tests/format/known_differences.list"))
        .into_iter()
        .map(|l| {
            let (name, reason) = l.split_once('\t').unwrap_or((&l, ""));
            (name.trim().to_string(), reason.trim().to_string())
        })
        .collect()
}

/// What one program gave.
#[derive(Default)]
struct Outcome {
    name: String,
    /// The output differs from the recording (and no sidecar allows it): the first line that differs.
    differs: Option<String>,
    /// A check that must never fail: the source does not check, the program changed, not idempotent.
    broken: Option<String>,
    skipped: Option<String>,
    /// The statement forms of the source's main file.
    forms: BTreeSet<String>,
    /// Every line that differs from the recording, for `QB64RUST_FORMAT_DIFFS`.
    lines: Vec<String>,
}

/// Each line where two texts differ: `<line>\t<recorded>\t<got>`.
fn differing_lines(want: &[u8], got: &[u8]) -> Vec<String> {
    let (want, got) = (lf(want), lf(got));
    let a: Vec<_> = want.split(|&c| c == b'\n').collect();
    let b: Vec<_> = got.split(|&c| c == b'\n').collect();
    a.iter()
        .zip(&b)
        .enumerate()
        .filter(|(_, (x, y))| x != y)
        .map(|(n, (x, y))| format!("{}\t{}\t{}", n + 1, show_bytes(x), show_bytes(y)))
        .collect()
}

fn run(p: &Program) -> Outcome {
    let mut o = Outcome {
        name: p.name.clone(),
        ..Outcome::default()
    };
    let bytes = std::fs::read(&p.source).unwrap_or_else(|e| panic!("{}: {e}", p.source.display()));
    let fe = load(p, bytes);
    if fe.has_errors() {
        if p.needs_clone && build::clone_root().is_none() {
            o.skipped = Some("needs the QB64pe reference clone".into());
        } else if fe.diagnostics.errors().all(|d| !d.is_real_error()) {
            // Only "not supported yet": the program cannot be formatted until the compiler takes it.
            o.differs = Some(format!("not formatted: {}", first_error(&fe)));
        } else {
            o.broken = Some(format!("the source does not check: {}", first_error(&fe)));
        }
        return o;
    }
    collect_forms(fe.parsed.trees[0].root(), &fe.map.file(fe.file).bytes, &mut o.forms);
    let settings = p.settings;
    let out = format_program(&fe, &settings, true);
    let recorded = std::fs::read(&p.recording).unwrap();
    if lf(&out) != lf(&recorded) && divergence_rows(&p.recording.with_extension("divergences")).is_empty() {
        o.differs = Some(first_difference(&recorded, &out));
        o.lines = differing_lines(&recorded, &out);
    }
    let again = load(p, out.clone());
    if again.has_errors() {
        o.broken = Some(format!("the formatted text does not check: {}", first_error(&again)));
        return o;
    }
    let (before, after) = (
        qb64rust_sema::dump_typed(&fe.program),
        qb64rust_sema::dump_typed(&again.program),
    );
    if before != after {
        let line = before.lines().zip(after.lines()).find(|(a, b)| a != b).map_or_else(
            || "one dump goes on".to_string(),
            |(a, b)| format!("{a:?} became {b:?}"),
        );
        o.broken = Some(format!("the formatted text is another program: {line}"));
        return o;
    }
    let twice = format_program(&again, &settings, true);
    if twice != out {
        o.broken = Some(format!(
            "formatting again changes it: {}",
            first_difference(&out, &twice)
        ));
        return o;
    }
    if !p.name.starts_with(SETTINGS) {
        o.broken = rewrites(p, &fe, &again, false);
    }
    o
}

/// The rewrites tier 1 checks each default recording with (spec `testing/format-oracle`, "The rewrites in tier
/// 1"): the name a failure gives, `OneStatementPerLine`, `BlockIf`.
const REWRITES: [(&str, bool, bool); 3] = [
    ("OneStatementPerLine", true, false),
    ("BlockIf", false, true),
    ("OneStatementPerLine and BlockIf", true, true),
];

/// `text` with the number after each of `words` written `#`: the line numbers of a dump.
fn masked(text: &str, words: &[&str]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((at, w)) = words.iter().filter_map(|w| rest.find(w).map(|at| (at, w))).min() {
        out.push_str(&rest[..at + w.len()]);
        let after = &rest[at + w.len()..];
        let digits = after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if digits > 0 {
            out.push('#');
        }
        rest = &after[digits..];
    }
    out.push_str(rest);
    out
}

/// The typed dump of a program, line numbers masked.
fn typed_dump(fe: &Frontend) -> String {
    masked(&qb64rust_sema::dump_typed(&fe.program), &["line "])
}

/// The C++ of a program, line numbers masked.
fn cpp_dump(fe: &Frontend) -> String {
    let resolved = crate::frontend::fixed_libraries(&fe.program);
    let cpp = qb64rust_driver::dump_cpp(fe, &resolved, qb64rust_driver::Instrument::NONE);
    masked(&cpp, &["#line ", "evnt("])
}

/// The texts of the comments of the main file, in order.
fn comments(fe: &Frontend) -> Vec<Vec<u8>> {
    let bytes = &fe.map.file(fe.file).bytes;
    fe.parsed.trees[0]
        .root()
        .tokens()
        .into_iter()
        .filter(|t| matches!(t.kind, SyntaxKind::Comment | SyntaxKind::MetaComment))
        .map(|t| bytes[t.span.start as usize..t.span.end as usize].to_vec())
        .collect()
}

/// The first line where two texts differ, as `line <n>: <a> became <b>`.
fn first_line_changed(a: &str, b: &str) -> String {
    a.lines()
        .zip(b.lines())
        .enumerate()
        .find(|(_, (x, y))| x != y)
        .map_or_else(
            || "one goes on".to_string(),
            |(n, (x, y))| format!("line {}: {x:?} became {y:?}", n + 1),
        )
}

/// The checks of each rewrite of a default recording (spec `compiler/format`, "A rewritten program is the same
/// program"): `fe` the source, `formatted` its layout with the defaults. The first problem found, naming the rewrite.
/// The C++ is compared only `with_cpp` (design D9 of `format-statement-lines`: it takes minutes, so it is a test of
/// its own, [`rewrites_give_the_same_cpp`]).
fn rewrites(p: &Program, fe: &Frontend, formatted: &Frontend, with_cpp: bool) -> Option<String> {
    let typed = typed_dump(fe);
    let cpp = if with_cpp { cpp_dump(fe) } else { String::new() };
    let want_comments = comments(formatted);
    for (name, split, block_if) in REWRITES {
        let mut settings = p.settings;
        settings.one_statement_per_line = split;
        settings.block_if = block_if;
        let out = format_program(fe, &settings, true);
        let again = load(p, out.clone());
        if again.has_errors() {
            return Some(format!(
                "{name}: the rewritten text does not check: {}",
                first_error(&again)
            ));
        }
        let t = typed_dump(&again);
        if t != typed {
            return Some(format!(
                "{name}: another typed tree, {}",
                first_line_changed(&typed, &t)
            ));
        }
        if with_cpp {
            let c = cpp_dump(&again);
            if c != cpp {
                return Some(format!("{name}: other C++, {}", first_line_changed(&cpp, &c)));
            }
        }
        if comments(&again) != want_comments {
            return Some(format!("{name}: the comments are not the same texts in the same order"));
        }
        let twice = format_program(&again, &settings, true);
        if twice != out {
            return Some(format!(
                "{name}: formatting again changes it: {}",
                first_difference(&out, &twice)
            ));
        }
        let left = qb64rust_format::rewritable(&again.map, &again.parsed, again.file);
        if let Some(line) = left.iter().position(|r| (split && r.split) || (block_if && r.block_if)) {
            let text = lf(&out)
                .split(|&c| c == b'\n')
                .nth(line)
                .map(show_bytes)
                .unwrap_or_default();
            return Some(format!("{name}: line {} is left to rewrite: {text:?}", line + 1));
        }
    }
    None
}

/// The statement kinds of the parser: a node kind that stands for a statement, a block or a line's label.
const STATEMENT_KINDS: &[SyntaxKind] = &[
    SyntaxKind::MetaStmt,
    SyntaxKind::InactiveCode,
    SyntaxKind::MetaCommentStmt,
    SyntaxKind::PrintStmt,
    SyntaxKind::LprintStmt,
    SyntaxKind::WriteStmt,
    SyntaxKind::InputStmt,
    SyntaxKind::LineInputStmt,
    SyntaxKind::CloseStmt,
    SyntaxKind::FieldStmt,
    SyntaxKind::LsetStmt,
    SyntaxKind::SwapStmt,
    SyntaxKind::MemStmt,
    SyntaxKind::ArrayCopyStmt,
    SyntaxKind::BuiltinStmt,
    SyntaxKind::DimStmt,
    SyntaxKind::AssignStmt,
    SyntaxKind::EndStmt,
    SyntaxKind::SystemStmt,
    SyntaxKind::ProcDef,
    SyntaxKind::CallStmt,
    SyntaxKind::OnJumpStmt,
    SyntaxKind::OnEventStmt,
    SyntaxKind::KeyStmt,
    SyntaxKind::StopStmt,
    SyntaxKind::RunStmt,
    SyntaxKind::PaletteUsingStmt,
    SyntaxKind::ExitStmt,
    SyntaxKind::ContinueStmt,
    SyntaxKind::DeclareStmt,
    SyntaxKind::SharedStmt,
    SyntaxKind::StaticStmt,
    SyntaxKind::LabelDef,
    SyntaxKind::OnErrorStmt,
    SyntaxKind::ResumeStmt,
    SyntaxKind::ErrorStmt,
    SyntaxKind::LineNumber,
    SyntaxKind::GotoStmt,
    SyntaxKind::GosubStmt,
    SyntaxKind::ReturnStmt,
    SyntaxKind::DataStmt,
    SyntaxKind::ReadStmt,
    SyntaxKind::RestoreStmt,
    SyntaxKind::ConstStmt,
    SyntaxKind::OptionStmt,
    SyntaxKind::RedimStmt,
    SyntaxKind::CommonStmt,
    SyntaxKind::EraseStmt,
    SyntaxKind::DefTypeStmt,
    SyntaxKind::CrossCloser,
    SyntaxKind::IfBlock,
    SyntaxKind::IfStmt,
    SyntaxKind::ForBlock,
    SyntaxKind::DoBlock,
    SyntaxKind::WhileBlock,
    SyntaxKind::SelectBlock,
    SyntaxKind::TypeBlock,
    SyntaxKind::DeclareLibraryBlock,
    SyntaxKind::DefFnBlock,
    SyntaxKind::DefFnStmt,
];

/// A built-in statement by its name: the first word of a `BuiltinStmt`, or the name a `CallStmt` without `CALL`
/// gives when it is a built-in SUB.
fn builtin_name(n: Node<'_>, source: &[u8]) -> Option<String> {
    let first = n.first_token()?;
    let word = &source[first.span.start as usize..first.span.end as usize];
    let upper = show_bytes(word).to_ascii_uppercase();
    let bare = upper.trim_end_matches(['$', '%', '&', '!', '#', '`', '~']);
    qb64rust_builtins::find_any(bare.as_bytes())
        .any(|b| b.kind == qb64rust_builtins::Kind::Sub)
        .then(|| format!("statement {upper}"))
}

fn collect_forms(n: Node<'_>, source: &[u8], out: &mut BTreeSet<String>) {
    let kind = n.kind();
    if STATEMENT_KINDS.contains(&kind) {
        match kind {
            SyntaxKind::BuiltinStmt | SyntaxKind::CallStmt => {
                out.insert(builtin_name(n, source).unwrap_or_else(|| format!("{kind:?}")));
            }
            _ => {
                out.insert(format!("{kind:?}"));
            }
        }
    }
    for c in n.children() {
        if let Element::Node(child) = c {
            collect_forms(child, source, out);
        }
    }
}

/// The built-in SUBs whose statements the parser reads into a node kind of their own (`PrintStmt`, `CloseStmt`), or
/// as an assignment (`MID$(a$, 2) = …`, `ASC(a$, 1) = …`): counted by that kind, not by name.
const OWN_KIND: &[&str] = &[
    "PRINT",
    "LPRINT",
    "WRITE",
    "INPUT",
    "CLOSE",
    "LSET",
    "RSET",
    "SWAP",
    "END",
    "SYSTEM",
    "ERROR",
    "READ",
    "OPTION",
    "_MEMPUT",
    "_MEMFILL",
    "_CONTINUE",
    "MID$",
    "ASC",
];

/// Every form `collect_forms` can give: the statement kinds, and each built-in SUB by its name (with the suffix it
/// must have).
fn all_forms() -> BTreeSet<String> {
    let mut all: BTreeSet<String> = STATEMENT_KINDS
        .iter()
        .filter(|k| !matches!(k, SyntaxKind::BuiltinStmt))
        .map(|k| format!("{k:?}"))
        .collect();
    for b in qb64rust_builtins::BUILTINS {
        let name = format!("{}{}", b.name.to_ascii_uppercase(), b.musthave.unwrap_or(""));
        if b.kind == qb64rust_builtins::Kind::Sub && !OWN_KIND.contains(&name.as_str()) {
            all.insert(format!(
                "statement {}{}",
                b.name.to_ascii_uppercase(),
                b.musthave.unwrap_or("")
            ));
        }
    }
    all
}

#[test]
fn formatter_equals_the_old_compilers_layout() {
    let programs = recordings();
    assert!(programs.len() > 1000, "found only {} recordings", programs.len());
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads {
            std::thread::Builder::new()
                .stack_size(qb64rust_driver::STACK_SIZE)
                .spawn_scoped(s, || {
                    while let Some(p) = programs.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let o = run(p);
                        done.lock().unwrap().push(o);
                    }
                })
                .unwrap();
        }
    });
    let mut outcomes = done.into_inner().unwrap();
    outcomes.sort_by(|a, b| a.name.cmp(&b.name));

    // For work on the formatter: every differing line of every program, to a file.
    if let Some(path) = std::env::var_os("QB64RUST_FORMAT_DIFFS") {
        let text: String = outcomes
            .iter()
            .flat_map(|o| o.lines.iter().map(move |l| format!("{}:{l}\n", o.name)))
            .collect();
        std::fs::write(path, text).unwrap();
    }
    let known = known_differences();
    let mut failures = Vec::new();
    let mut new_differences = Vec::new();
    let mut now_equal = Vec::new();
    let mut reached = BTreeSet::new();
    for o in &outcomes {
        reached.extend(o.forms.iter().cloned());
        if let Some(why) = &o.skipped {
            eprintln!("skipped {}: {why}", o.name);
            continue;
        }
        if let Some(why) = &o.broken {
            failures.push(format!("{}: {why}", o.name));
        }
        match (&o.differs, known.contains_key(&o.name)) {
            (Some(at), false) => new_differences.push(format!("{}\t{at}", o.name)),
            (None, true) if o.broken.is_none() => now_equal.push(o.name.clone()),
            _ => {}
        }
    }
    let names: BTreeSet<_> = outcomes.iter().map(|o| o.name.as_str()).collect();
    let stale: Vec<_> = known.keys().filter(|k| !names.contains(k.as_str())).collect();
    let mismatches = settings_list_mismatches(&programs);

    let unreached: Vec<_> = all_forms().into_iter().filter(|f| !reached.contains(f)).collect();
    eprintln!(
        "statement forms no recorded program reaches ({} of {}): {}",
        unreached.len(),
        all_forms().len(),
        unreached.join(", ")
    );
    let differing = outcomes.iter().filter(|o| o.differs.is_some()).count();
    let under_variants = outcomes.iter().filter(|o| o.name.starts_with(SETTINGS)).count();
    eprintln!(
        "{} programs ({} of them under the other settings), {} equal their recording, {} differ ({} listed in \
         known_differences.list)",
        outcomes.len(),
        under_variants,
        outcomes.len() - differing - outcomes.iter().filter(|o| o.skipped.is_some()).count(),
        differing,
        known.len()
    );

    let mut message = String::new();
    if !failures.is_empty() {
        message += &format!(
            "\nformatting broke {} programs:\n  {}",
            failures.len(),
            failures.join("\n  ")
        );
    }
    if !new_differences.is_empty() {
        message += &format!(
            "\n{} programs differ from their recording and are not in known_differences.list:\n  {}",
            new_differences.len(),
            new_differences.join("\n  ")
        );
    }
    if !now_equal.is_empty() {
        message += &format!(
            "\n{} programs in known_differences.list now equal their recording; take them off:\n  {}",
            now_equal.len(),
            now_equal.join("\n  ")
        );
    }
    if !stale.is_empty() {
        message += &format!("\nknown_differences.list names programs with no recording: {stale:?}");
    }
    if !mismatches.is_empty() {
        message += &format!(
            "\nthe recordings under the other settings do not match settings.list (record again with qb64pe):\n  {}",
            mismatches.join("\n  ")
        );
    }
    assert!(message.is_empty(), "{message}");
}

/// The C++ of each rewrite of each default recording equals the source's, line numbers masked (spec
/// `compiler/format`, "A rewritten program is the same program", "Same C++"). The other checks of the rewrites are
/// tier 1's, in [`formatter_equals_the_old_compilers_layout`]. This one is a test of its own because it took 375 s
/// in a debug build on all cores, against 1.6 s for the rest of the oracle (design D9 of `format-statement-lines`),
/// so `just full` runs it and `just quick` does not. Its step is `format-rewrites`, alone on the host: inside `cli` it
/// starved the tests with deadlines beside it (2026-11-14).
#[test]
#[ignore = "minutes: the C++ of three rewrites of 1,180 programs; `just full` runs it"]
fn rewrites_give_the_same_cpp() {
    // `QB64RUST_FORMAT_ONLY`: the programs whose name holds one of its comma-separated texts, for a check of a few.
    let only: Vec<String> = std::env::var("QB64RUST_FORMAT_ONLY")
        .map(|v| v.split(',').map(str::to_string).collect())
        .unwrap_or_default();
    let programs: Vec<Program> = recordings()
        .into_iter()
        .filter(|p| !p.name.starts_with(SETTINGS))
        .filter(|p| only.is_empty() || only.iter().any(|o| p.name.contains(o.as_str())))
        .collect();
    eprintln!("the rewrites of {} programs", programs.len());
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let next = AtomicUsize::new(0);
    let failures = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads {
            std::thread::Builder::new()
                .stack_size(qb64rust_driver::STACK_SIZE)
                .spawn_scoped(s, || {
                    while let Some(p) = programs.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let fe = load(p, std::fs::read(&p.source).unwrap());
                        if fe.has_errors() {
                            continue;
                        }
                        let formatted = load(p, format_program(&fe, &p.settings, true));
                        let why =
                            rewrites(p, &fe, &formatted, true).or_else(|| call_parens_rewrite(p, &fe, &cpp_dump(&fe)));
                        if let Some(why) = why {
                            failures.lock().unwrap().push(format!("{}: {why}", p.name));
                        }
                    }
                })
                .unwrap();
        }
    });
    let mut failures = failures.into_inner().unwrap();
    failures.sort();
    assert!(
        failures.is_empty(),
        "{} programs rewritten to another program:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

/// The check of the rewrite `CallParens` (spec `compiler/format`, "Calls rewritten with parentheses", scenario
/// "The output does what the input does"): the text it writes, read with the extension `CALLPARENS` turned on by a
/// line before the first, checks and compiles to the source's C++, line numbers masked (or to the C++ of the source
/// moved down one line, for a line number the C++ holds as a value). Formatting it again with
/// the rewrite changes nothing. The same with `CallKeyword`. `cpp` is the source's C++.
fn call_parens_rewrite(p: &Program, fe: &Frontend, cpp: &str) -> Option<String> {
    [false, true]
        .into_iter()
        .find_map(|keyword| call_rewrite(p, fe, cpp, keyword))
}

/// [`call_parens_rewrite`] with `CallKeyword` off or on.
fn call_rewrite(p: &Program, fe: &Frontend, cpp: &str, keyword: bool) -> Option<String> {
    let mut settings = p.settings;
    settings.call_parens = true;
    let plain = format_program(fe, &settings, true);
    settings.call_keyword = keyword;
    let out = format_program(fe, &settings, true);
    if keyword && out == plain {
        // No SUB call: the check without `CALL` holds for it.
        return None;
    }
    let mut text = b"$EXTENSIONS:CALLPARENS\r\n".to_vec();
    text.extend_from_slice(&out);
    let again = load(p, text.clone());
    if again.has_errors() {
        return Some(format!(
            "CallParens: the rewritten text does not check: {}",
            first_error(&again)
        ));
    }
    let c = cpp_dump(&again);
    if c != cpp {
        // The line before the first moves each line down one, and a line number the C++ holds as a value
        // (`_LOGTRACE`'s) moves with it: the source with an empty first line is the C++ to compare with then.
        let mut shifted = b"\r\n".to_vec();
        shifted.extend_from_slice(&fe.map.file(fe.file).bytes);
        let source = cpp_dump(&load(p, shifted));
        if c != source {
            return Some(format!("CallParens: other C++, {}", first_line_changed(&source, &c)));
        }
    }
    let twice = format_program(&again, &settings, true);
    if twice != text {
        return Some(format!(
            "CallParens: formatting again changes it: {}",
            first_difference(&text, &twice)
        ));
    }
    None
}

/// The programs of lists and maps (`verification\v85_*.bas` whose first line turns `COLLECTIONS` on), formatted
/// with the defaults, compile to the C++ they compiled to before, line numbers masked (task 6.1 of OpenSpec change
/// `lists-and-maps`). QB64pe rejects them, so no recording of the oracle holds them.
#[test]
fn collections_format_to_the_same_cpp() {
    let dir = repo().join("verification");
    let root = repo().join("tests/upstream/root");
    let mut names: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            let name = p.file_name().unwrap().to_string_lossy();
            name.starts_with("v85_") && name.ends_with(".bas")
        })
        .collect();
    names.sort();
    let mut checked = 0;
    let mut failures = Vec::new();
    for path in names {
        let bytes = std::fs::read(&path).unwrap();
        let first = bytes.split(|&b| b == b'\n').next().unwrap_or_default();
        if !(first.starts_with(b"$EXTENSIONS:") && show_bytes(first).contains("COLLECTIONS")) {
            continue;
        }
        let display = path.to_string_lossy().into_owned();
        let load = |b: Vec<u8>| frontend_with(&display, b, |file| Box::new(FileLoader::new(&root, file, &path)));
        let fe = load(bytes);
        if fe.has_errors() {
            continue;
        }
        let formatted = load(format_program(&fe, &Settings::default(), true));
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        if formatted.has_errors() {
            failures.push(format!(
                "{name}: the formatted text does not compile: {}",
                first_error(&formatted)
            ));
        } else if cpp_dump(&fe) != cpp_dump(&formatted) {
            failures.push(format!(
                "{name}: {}",
                first_line_changed(&cpp_dump(&fe), &cpp_dump(&formatted))
            ));
        }
        checked += 1;
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(checked >= 15, "only {checked} programs of lists and maps were found");
}

/// The programs of Unicode strings and the standard module `Text` (`verification\v88_*.bas` that compile),
/// formatted with the defaults, compile to the C++ they compiled to before, line numbers masked (task 5.1 of
/// OpenSpec change `utf8-strings`). QB64pe rejects them, so no recording of the oracle holds them.
#[test]
fn utf8_strings_format_to_the_same_cpp() {
    let dir = repo().join("verification");
    let root = repo().join("tests/upstream/root");
    let mut names: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            let name = p.file_name().unwrap().to_string_lossy();
            name.starts_with("v88_") && name.ends_with(".bas")
        })
        .collect();
    names.sort();
    let mut checked = 0;
    let mut failures = Vec::new();
    for path in names {
        let display = path.to_string_lossy().into_owned();
        let load = |b: Vec<u8>| frontend_with(&display, b, |file| Box::new(FileLoader::new(&root, file, &path)));
        let fe = load(std::fs::read(&path).unwrap());
        if fe.has_errors() {
            continue;
        }
        let formatted = load(format_program(&fe, &Settings::default(), true));
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        if formatted.has_errors() {
            failures.push(format!(
                "{name}: the formatted text does not compile: {}",
                first_error(&formatted)
            ));
        } else if cpp_dump(&fe) != cpp_dump(&formatted) {
            failures.push(format!(
                "{name}: {}",
                first_line_changed(&cpp_dump(&fe), &cpp_dump(&formatted))
            ));
        }
        checked += 1;
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(checked >= 15, "only {checked} programs of Unicode strings were found");
}

/// The rewritten forms measured with the old compiler (spec `testing/format-oracle`, "The rewritten forms measured
/// with the old compiler"): each packed program `verification\v72_<form>.bas` formatted with both rewrites is the
/// text of `v72_<form>_r.bas`, and with `BlockIf` alone that of `v72_<form>_b.bas` where there is one. QB64pe prints
/// the same for a program and its forms (their recordings), so this holds the formatter to forms it was shown.
#[test]
fn rewrites_write_the_measured_forms() {
    let dir = repo().join("verification");
    let root = repo().join("tests/upstream/root");
    let mut packed: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            let name = p.file_name().unwrap().to_string_lossy();
            name.starts_with("v72_") && name.ends_with(".bas") && !name.ends_with("_r.bas") && !name.ends_with("_b.bas")
        })
        .collect();
    packed.sort();
    assert!(packed.len() >= 16, "found only {} packed v72 programs", packed.len());
    let mut problems = Vec::new();
    let mut pairs = 0;
    for source in &packed {
        let display = source.to_string_lossy().into_owned();
        let fe = frontend_with(&display, std::fs::read(source).unwrap(), |file| {
            Box::new(FileLoader::new(&root, file, source))
        });
        assert!(!fe.has_errors(), "{display}: {}", first_error(&fe));
        for (suffix, split) in [("_r", true), ("_b", false)] {
            let stem = source.file_stem().unwrap().to_string_lossy();
            let form = source.with_file_name(format!("{stem}{suffix}.bas"));
            let Ok(want) = std::fs::read(&form) else {
                assert_eq!(suffix, "_b", "{} has no _r form", source.display());
                continue;
            };
            pairs += 1;
            let mut settings = Settings::default();
            settings.one_statement_per_line = split;
            settings.block_if = true;
            let got = format_program(&fe, &settings, true);
            if lf(&got) != lf(&want) {
                let name = form.file_name().unwrap().to_string_lossy().into_owned();
                problems.push(format!("{name}: {}", first_difference(&want, &got)));
            }
        }
    }
    assert!(pairs >= 18, "found only {pairs} rewritten forms");
    assert!(
        problems.is_empty(),
        "the formatter writes otherwise than the measured forms:\n  {}",
        problems.join("\n  ")
    );
}

/// The tokens of a parse's main file other than blanks and line ends, each without its blanks and in lower case.
/// A `;` before `NOT` is left out: the formatter adds it to `PRINT 15 NOT 7` (D-119).
/// `?` counts as `PRINT`, which the formatter writes for it.
fn plain_tokens(fe: &Frontend) -> Vec<Vec<u8>> {
    let bytes = &fe.map.file(fe.file).bytes;
    let mut tokens: Vec<Vec<u8>> = fe.parsed.trees[0]
        .root()
        .tokens()
        .into_iter()
        .filter(|t| {
            !matches!(
                t.kind,
                SyntaxKind::Whitespace | SyntaxKind::Newline | SyntaxKind::LineContinuation
            )
        })
        .map(|t| {
            bytes[t.span.start as usize..t.span.end as usize]
                .iter()
                .filter(|b| !b.is_ascii_whitespace())
                .map(u8::to_ascii_lowercase)
                .collect()
        })
        .collect();
    for token in tokens.iter_mut().filter(|t| *t == b"?") {
        *token = b"print".to_vec();
    }
    for at in (1..tokens.len()).rev() {
        if tokens[at] == b"not" && tokens[at - 1] == b";" {
            tokens.remove(at - 1);
        }
    }
    tokens
}

/// Formatting a program with an error of a later stage (task 2.6 of `include-file-program`; design "Risks"): every
/// program of `verification\` that QB64pe rejected (recorded `(not compiled)`) and whose parse has no error is
/// formatted without a panic, and the output's tokens are the input's, letter case and blanks aside.
///
/// Measured 2026-11-11: see the count in `openspec\changes\archive\2026-11-11-include-file-program\design.md`.
#[test]
fn programs_with_errors_format_without_a_panic() {
    let dir = repo().join("verification");
    let root = repo().join("tests/upstream/root");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter_map(|n| n.strip_suffix(".out.txt").map(str::to_string))
        .filter(|n| {
            std::fs::read(dir.join(format!("{n}.out.txt"))).is_ok_and(|b| b.trim_ascii_end() == b"(not compiled)")
        })
        .filter(|n| dir.join(format!("{n}.bas")).is_file())
        .collect();
    names.sort();
    let settings = Settings::default();
    // As `-y` loads them: with the checks that read the disk, whose errors make a program incomplete too.
    let load = |name: &str, bytes: Vec<u8>| {
        let main = dir.join(format!("{name}.bas"));
        let display = main.to_string_lossy().into_owned();
        qb64rust_driver::frontend_strict(
            qb64rust_base::Platform::host(),
            qb64rust_base::edition::Strict::default(),
            &display,
            bytes,
            |file| Box::new(FileLoader::new(&root, file, &main)),
            Some((&main, &root)),
            qb64rust_base::fixes::Fixes::OFF,
        )
    };
    let (mut formatted, mut parse_errors) = (0, 0);
    let mut problems = Vec::new();
    for name in &names {
        let bytes = std::fs::read(dir.join(format!("{name}.bas"))).unwrap();
        let fe = load(name, bytes);
        if fe.parsed.diagnostics().has_errors() {
            parse_errors += 1;
            continue;
        }
        let main = dir.join(format!("{name}.bas"));
        let complete = qb64rust_driver::format_complete(&fe.diagnostics, Some(&main));
        let out = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            format_program(&fe, &settings, complete)
        })) {
            Ok(out) => out,
            Err(_) => {
                problems.push(format!("{name}: the formatter panicked"));
                continue;
            }
        };
        formatted += 1;
        let again = load(name, out);
        let (before, after) = (plain_tokens(&fe), plain_tokens(&again));
        if before != after {
            let at = before
                .iter()
                .zip(&after)
                .position(|(a, b)| a != b)
                .unwrap_or(before.len().min(after.len()));
            let show = |t: &[Vec<u8>]| {
                t.iter()
                    .skip(at.saturating_sub(2))
                    .take(5)
                    .map(|w| show_bytes(w))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            problems.push(format!(
                "{name}: the tokens changed: `{}` became `{}`",
                show(&before),
                show(&after)
            ));
        }
    }
    eprintln!(
        "{} programs recorded (not compiled): {formatted} formatted, {parse_errors} with a parse error",
        names.len()
    );
    assert!(formatted > 0, "no program found in {}", dir.display());
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
