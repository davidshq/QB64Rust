//! Tier 1 (`studies\archive\19`, specs `testing/compiler-tests` and `testing/upstream-tests`): the front end over every
//! whole-program input set, without C++ (design D2 of `m2-upstream-tests`).
//!
//! | Prefix | Root | Verdict |
//! |---|---|---|
//! | `corpus/` | `tests\corpus` | rejected with an `.err` file, else accepted |
//! | `upstream/` | `tests\upstream\compile_tests` | `.bas` as `corpus/`; `.bi`/`.bm` include only |
//! | `snippets/` | `tests\snippets` | as `corpus/` |
//! | `differential/` | `tests\differential` | as `corpus/` (generated, spec `testing/differential-tests`) |
//! | `programs/` | `tests\programs` | as `corpus/` (real programs taken whole, `tests\programs\README.md`) |
//! | `qbasic/` | clone `tests\qbasic_testcases` | `.bas` accepted; `.bi`/`.bm` include only |
//! | `qb64pe-source/` | clone `source`, `internal\support` | `source\qb64pe.bas` accepted; the rest include only |
//!
//! The clone sets are read from the QB64pe reference clone (found as the driver finds it) and skipped, with a
//! note, when it is missing. Every file gets the no-panic and round-trip check; include-only files nothing else.

use crate::support::repo;
use qb64rust_driver::{FileLoader, build, emit, frontend_with, lower};
use qb64rust_syntax::SyntaxKind;
use qb64rust_syntax::tree::{Node, print};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

/// What the old compiler says about a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Accepted,
    Rejected,
    /// Not a program on its own (an include file).
    IncludeOnly,
}

/// One input file and what the front end made of it.
struct Outcome {
    /// `prefix/relative/path.bas`, with `/`.
    name: String,
    verdict: Verdict,
    /// The panic message, if the front end panicked.
    panic: Option<String>,
    round_trip: bool,
    errors: bool,
    /// The first error without the "not supported yet" marker, as `<line>:<column>: <message>`.
    first_real_error: Option<String>,
    /// The first parser diagnostic, else the first `Error` node, as `<line>:<column>: <message>`; `None` when the
    /// file parses cleanly.
    parse_gap: Option<String>,
    /// Whether the front end accepted the file, so it was lowered, validated and emitted.
    lowered: bool,
    /// The first problem `ir::validate` found in the lowered program.
    invalid_ir: Option<String>,
}

/// The first `Error` node below `n` in source order.
fn first_error_node(n: Node<'_>) -> Option<Node<'_>> {
    if n.kind() == SyntaxKind::Error {
        return Some(n);
    }
    n.child_nodes().find_map(first_error_node)
}

fn clone_root() -> Option<PathBuf> {
    build::clone_root()
}

fn has_ext(p: &Path, exts: &[&str]) -> bool {
    p.extension()
        .and_then(|x| x.to_str())
        .is_some_and(|x| exts.iter().any(|e| x.eq_ignore_ascii_case(e)))
}

/// Files under `dir` (recursively, sorted) with one of the extensions; none if `dir` does not exist.
fn files(dir: &Path, exts: &[&str]) -> Vec<PathBuf> {
    fn walk(dir: &Path, exts: &[&str], out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for e in entries {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, exts, out);
            } else if has_ext(&p, exts) {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, exts, &mut out);
    out.sort();
    out
}

fn rel_name(prefix: &str, root: &Path, p: &Path) -> String {
    let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
    format!("{prefix}/{rel}")
}

/// `.bas` files rejected when they have an `.err` file, accepted otherwise; `.bi`/`.bm` include only.
fn labelled_set(prefix: &str, root: &Path, out: &mut Vec<(String, PathBuf, Verdict)>) {
    for p in files(root, &["bas", "bi", "bm"]) {
        let verdict = if !has_ext(&p, &["bas"]) {
            Verdict::IncludeOnly
        } else if p.with_extension("err").exists() {
            Verdict::Rejected
        } else {
            Verdict::Accepted
        };
        out.push((rel_name(prefix, root, &p), p, verdict));
    }
}

/// Every input file with its verdict. The clone sets are left out when the clone is missing.
fn inputs() -> Vec<(String, PathBuf, Verdict)> {
    let mut out = Vec::new();
    let tests = repo().join("tests");
    labelled_set("corpus", &tests.join("corpus"), &mut out);
    labelled_set("upstream", &tests.join("upstream/compile_tests"), &mut out);
    labelled_set("snippets", &tests.join("snippets"), &mut out);
    labelled_set("differential", &tests.join("differential"), &mut out);
    labelled_set("programs", &tests.join("programs"), &mut out);
    match clone_root() {
        Some(clone) => {
            let qbasic = clone.join("tests/qbasic_testcases");
            for p in files(&qbasic, &["bas", "bi", "bm"]) {
                let verdict = if has_ext(&p, &["bas"]) {
                    Verdict::Accepted
                } else {
                    Verdict::IncludeOnly
                };
                out.push((rel_name("qbasic", &qbasic, &p), p, verdict));
            }
            let main = clone.join("source/qb64pe.bas");
            for dir in ["source", "internal/support"] {
                for p in files(&clone.join(dir), &["bas", "bi", "bm"]) {
                    let verdict = if p == main {
                        Verdict::Accepted
                    } else {
                        Verdict::IncludeOnly
                    };
                    out.push((rel_name("qb64pe-source", &clone, &p), p, verdict));
                }
            }
        }
        None => eprintln!("skipped: no QB64pe clone (sets qbasic/ and qb64pe-source/)"),
    }
    out
}

/// The compiler root for included files of an input (design D9): `tests\upstream\root` for the repo's sets, as
/// the tier-2 runner passes with `--include-root` (it holds `tests/compile_tests/extra`, which two upstream tests
/// include relative to the compiler); the clone for the sets that depend on it.
fn include_root(name: &str) -> PathBuf {
    match clone_root() {
        Some(clone) if CLONE_SETS.iter().any(|s| name.starts_with(s)) => clone,
        _ => repo().join("tests/upstream/root"),
    }
}

/// Where an input's includes are looked up from: its own folder, except for the upstream tests of the old
/// compiler's own code (`upstream/qb64pe/`), which include its sources relative to their place in the clone
/// (`../../../source/…`): those use the clone's copy of their folder, when the clone is present.
fn include_base(name: &str, path: &Path) -> PathBuf {
    match (name.strip_prefix("upstream/"), clone_root()) {
        (Some(rel), Some(clone)) if name.starts_with(UPSTREAM_QB64PE) => clone.join("tests/compile_tests").join(rel),
        _ => beside_files(path),
    }
}

/// A corpus program's files lie in its `<name>.files` folder until it runs, when the runner copies them beside it
/// (`tools\legacy_tests\README.md`): its includes are looked up there, as from a program standing in that folder.
fn beside_files(path: &Path) -> PathBuf {
    let files = path.with_extension("files");
    match path.file_name() {
        Some(name) if files.is_dir() => files.join(name),
        _ => path.to_path_buf(),
    }
}

fn run(name: String, path: &Path, verdict: Verdict) -> Outcome {
    let bytes = std::fs::read(path).unwrap();
    let root = include_root(&name);
    let base = include_base(&name, path);
    let result = catch_unwind(AssertUnwindSafe(|| {
        let mut fe = frontend_with(&name, bytes.clone(), |file| {
            Box::new(FileLoader::new(&root, file, &base))
        });
        // The icon `$EXEICON` names is looked for only for the real programs, which are here whole. The upstream
        // copy holds no binary files, and a corpus program's data files lie in a folder of their own until it runs.
        if name.starts_with("programs/") {
            qb64rust_driver::check_exe_icon(&fe.program, &mut fe.diagnostics, &base, &root);
        }
        // Every tree prints its own file back (spec compiler/pipeline, "Lossless syntax tree").
        let round_trip = fe
            .parsed
            .trees
            .iter()
            .all(|t| print(&t.green, &fe.map.file(t.file).bytes) == *fe.map.file(t.file).bytes);
        let mut list: Vec<_> = fe.diagnostics.list().to_vec();
        if fe.diagnostics.is_capped() {
            list.pop(); // "too many errors; stopping" is not an error of its own
        }
        list.sort_by_key(|d| d.span.start);
        let first_real_error = list.iter().find(|d| d.is_real_error()).map(|d| {
            let (line, col) = fe.map.file(d.span.file).line_col(d.span.start);
            format!("{line}:{col}: {}", d.message)
        });
        // The first parse gap of any tree, the main file's first (an included file's names its file).
        let parse_gap = fe.parsed.trees.iter().find_map(|t| {
            let file = fe.map.file(t.file);
            let at = |start: u32| {
                let (line, col) = file.line_col(start);
                if t.file == fe.file {
                    format!("{line}:{col}")
                } else {
                    let shown = file.name.replace('\\', "/");
                    let shown = shown.rsplit('/').next().unwrap_or(&shown).to_string();
                    format!("{shown}:{line}:{col}")
                }
            };
            t.diagnostics
                .list()
                .iter()
                .min_by_key(|d| d.span.start)
                .map(|d| {
                    let mark = if d.unsupported { "not supported yet: " } else { "" };
                    format!("{}: {mark}{}", at(d.span.start), d.message)
                })
                .or_else(|| {
                    first_error_node(t.root())
                        .map(|n| format!("{}: `Error` node without a parser diagnostic", at(n.span().start)))
                })
        });
        // Everything the front end accepts is lowered, validated and emitted (design D8 of `m2-arrays-and-types`);
        // a panic in either stage is caught below like one in the front end.
        let (lowered, invalid_ir) = if fe.has_errors() {
            (false, None)
        } else {
            let ir = lower(&fe);
            let invalid_ir = qb64rust_ir::validate(&ir).err().map(|p| p.join("; "));
            emit(&fe, &qb64rust_driver::Resolved::default());
            (true, invalid_ir)
        };
        (
            round_trip,
            fe.has_errors(),
            first_real_error,
            parse_gap,
            lowered,
            invalid_ir,
        )
    }));
    match result {
        Ok((round_trip, errors, first_real_error, parse_gap, lowered, invalid_ir)) => Outcome {
            name,
            verdict,
            panic: None,
            round_trip,
            errors,
            first_real_error,
            parse_gap,
            lowered,
            invalid_ir,
        },
        Err(e) => Outcome {
            name,
            verdict,
            panic: Some(
                e.downcast_ref::<String>()
                    .cloned()
                    .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default(),
            ),
            round_trip: false,
            errors: false,
            first_real_error: None,
            parse_gap: None,
            lowered: false,
            invalid_ir: None,
        },
    }
}

/// The front end over every input, once per test binary, on all cores.
fn outcomes() -> &'static [Outcome] {
    static OUTCOMES: OnceLock<Vec<Outcome>> = OnceLock::new();
    OUTCOMES.get_or_init(|| {
        let inputs = inputs();
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        // Each thread takes the next input not yet taken, the largest files first. The run is as long as its
        // busiest thread: the large files stand side by side in the list (the old compiler's sources, at its
        // end), and equal shares of the list gave them all to one thread.
        let mut order: Vec<usize> = (0..inputs.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(std::fs::metadata(&inputs[i].1).map_or(0, |m| m.len())));
        let next = AtomicUsize::new(0);
        let mut done: Vec<(usize, Outcome)> = std::thread::scope(|s| {
            let handles: Vec<_> = (0..threads)
                .map(|_| {
                    s.spawn(|| {
                        let mut part = Vec::new();
                        while let Some(&i) = order.get(next.fetch_add(1, Ordering::Relaxed)) {
                            let (name, path, verdict) = &inputs[i];
                            part.push((i, run(name.clone(), path, *verdict)));
                        }
                        part
                    })
                })
                .collect();
            handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        done.sort_by_key(|d| d.0);
        done.into_iter().map(|d| d.1).collect()
    })
}

fn count(prefix: &str) -> usize {
    outcomes()
        .iter()
        .filter(|o| o.name.starts_with(&format!("{prefix}/")))
        .count()
}

#[test]
fn every_input_goes_through_the_front_end() {
    assert!(count("corpus") >= 270, "found only {} corpus programs", count("corpus"));
    assert!(
        count("upstream") >= 416,
        "found only {} upstream files",
        count("upstream")
    );
    assert!(
        count("differential") >= 59,
        "found only {} differential programs",
        count("differential")
    );
    assert!(count("programs") >= 1, "found no real program (tests\\programs)");
    let bad: Vec<String> = outcomes()
        .iter()
        .filter_map(|o| match &o.panic {
            Some(msg) => Some(format!("{}: panic: {msg}", o.name)),
            None if !o.round_trip => Some(format!("{}: round trip failed", o.name)),
            None => None,
        })
        .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// "Tier 1 corpus checks" (spec `testing/compiler-tests`): every input the front end accepts is lowered, validated
/// and emitted without a panic or an IR problem. The floor catches a set that went missing.
#[test]
fn accepted_inputs_lower_and_emit() {
    let lowered = outcomes().iter().filter(|o| o.lowered).count();
    eprintln!("lowered, validated and emitted: {lowered} inputs");
    assert!(lowered >= 130, "only {lowered} inputs were accepted and lowered");
    let bad: Vec<String> = outcomes()
        .iter()
        .filter_map(|o| o.invalid_ir.as_ref().map(|p| format!("{}: invalid IR: {p}", o.name)))
        .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// "A real program taken whole compiles" (spec `testing/compiler-tests`; design D7 of `m3-sound`): every program of
/// `tests\programs` goes through the front end with no diagnostic at all, a warning included, the icon its
/// `$EXEICON` names is there, and its IR is valid and emitted. Lint warnings are the exception (OpenSpec change
/// `lints`): they point at the program's own code, which is kept as it was written.
#[test]
fn real_programs_have_no_diagnostics() {
    let root = repo().join("tests/programs");
    let inc = repo().join("tests/upstream/root");
    let programs = files(&root, &["bas"]);
    assert!(!programs.is_empty(), "no program under tests/programs");
    for path in programs {
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let mut fe = frontend_with(&name, std::fs::read(&path).unwrap(), |file| {
            Box::new(FileLoader::new(&inc, file, &path))
        });
        qb64rust_driver::check_exe_icon(&fe.program, &mut fe.diagnostics, &path, &inc);
        assert!(
            fe.diagnostics.list().iter().all(|d| d.code.is_some()),
            "{name}:\n{}",
            fe.render_with_warnings()
        );
        let ir = lower(&fe);
        if let Err(problems) = qb64rust_ir::validate(&ir) {
            panic!("{name}: invalid IR: {}", problems.join("; "));
        }
        assert!(!emit(&fe, &qb64rust_driver::Resolved::default()).files.is_empty());
    }
}

/// The programs `tests/corpus/slice.list` names, each once: an entry `<group>/<name>`, or `<group>/<name>.<script>`
/// for a script of a screen program, which runs `<group>/<name>.bas` (`tools/legacy_tests/README.md`, "Scripts of a
/// screen program").
fn slice_programs() -> Vec<String> {
    #[expect(clippy::disallowed_methods, reason = "a list of file names, not BASIC source")]
    let list = std::fs::read_to_string(repo().join("tests/corpus/slice.list")).unwrap();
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
        if !out.contains(&program) {
            out.push(program);
        }
    }
    out
}

#[test]
fn slice_list_programs_have_no_diagnostics() {
    let root = repo().join("tests/corpus");
    let mut n = 0;
    for line in slice_programs() {
        let name = format!("{line}.bas");
        let path = root.join(&name);
        let inc = repo().join("tests/upstream/root");
        let base = beside_files(&path);
        let fe = frontend_with(&name, std::fs::read(&path).unwrap(), |file| {
            Box::new(FileLoader::new(&inc, file, &base))
        });
        // Warnings are allowed (`s18_const` has the chained `^` the constants spec warns about).
        assert!(!fe.has_errors(), "{line}:\n{}", fe.render_diagnostics());
        n += 1;
    }
    assert!(n > 0, "slice.list names no programs");
}

/// A program the old compiler rejects (it has an `.err` file) must get at least one error, so that support for a
/// new construct cannot make the new compiler accept it. No list can excuse this.
#[test]
fn rejected_programs_get_an_error() {
    let rejected: Vec<&Outcome> = outcomes().iter().filter(|o| o.verdict == Verdict::Rejected).collect();
    assert!(!rejected.is_empty(), "found no programs with an .err file");
    let accepted: Vec<&str> = rejected
        .iter()
        .filter(|o| o.panic.is_none() && !o.errors)
        .map(|o| o.name.as_str())
        .collect();
    assert!(
        accepted.is_empty(),
        "accepted, but the old compiler rejects them:\n{}",
        accepted.join("\n")
    );
}

/// The upstream tests of the old compiler's own code, which include its sources from the clone.
const UPSTREAM_QB64PE: &str = "upstream/qb64pe/";

/// Sets read from the clone, or that include files from it: their list entries are checked only when the clone
/// is present.
const CLONE_SETS: &[&str] = &["qbasic/", "qb64pe-source/", UPSTREAM_QB64PE];

/// A shrink-only list (design D4): `prefix/relative/path.bas`, sorted, one per line, `#` comments, optionally a
/// trailing ` # comment`.
struct List {
    file: &'static str,
    header: &'static str,
}

const FALSE_ERRORS: List = List {
    file: "known_false_errors.list",
    header: "# Programs the old compiler accepts that still get an error without the \"not supported yet\" marker \
             (spec\n# testing/upstream-tests, \"No false errors\"). Shrink-only: parser breadth empties it. The comment \
             is the first\n# such error. Regenerate with QB64RUST_UPDATE_LISTS=1 cargo test -p qb64rust-driver --test \
             it inputs::.\n",
};

const UNSUPPORTED_REJECTIONS: List = List {
    file: "known_unsupported_rejections.list",
    header: "# Programs the old compiler rejects that get only errors marked \"not supported yet\" (spec\n# \
             testing/upstream-tests, \"Rejected programs stay rejected\"). Shrink-only: once a program gets a real \
             error it\n# leaves the list. Regenerate with QB64RUST_UPDATE_LISTS=1 cargo test -p qb64rust-driver \
             --test it inputs::.\n",
};

const PARSE_GAPS: List = List {
    file: "known_parse_gaps.list",
    header: "# Programs the old compiler accepts, and every file of its own sources, whose parse reports a diagnostic \
             or\n# leaves an `Error` node (spec testing/upstream-tests, \"Parse gaps\"; design D1 of m2-parser-breadth). \
             Shrink-only:\n# parser breadth empties it. The comment is the first parser diagnostic, else the first \
             `Error` node.\n# Regenerate with QB64RUST_UPDATE_LISTS=1 cargo test -p qb64rust-driver --test it \
             inputs::.\n",
};

/// Entries `want` has and the list `have` lacks (new), and entries of `have` that `want` lacks (stale); a
/// `have` entry is judged only when `checked` says its set was run.
fn list_diff<'a>(have: &'a [String], want: &[&'a str], checked: impl Fn(&str) -> bool) -> (Vec<&'a str>, Vec<&'a str>) {
    // Unchecked entries (a clone-dependent set without the clone: `upstream/qb64pe/` is read from the copy but
    // needs the clone for its includes) are neither new nor stale.
    let new = want
        .iter()
        .copied()
        .filter(|e| checked(e) && !have.iter().any(|h| h == e))
        .collect();
    let stale = have
        .iter()
        .map(String::as_str)
        .filter(|h| checked(h) && !want.contains(h))
        .collect();
    (new, stale)
}

impl List {
    fn path(&self) -> PathBuf {
        repo().join("tests").join(self.file)
    }

    /// The header comment (leading `#` lines) and the entries.
    fn read(&self) -> (String, Vec<String>) {
        #[expect(clippy::disallowed_methods, reason = "a list of file names, not BASIC source")]
        let text = std::fs::read_to_string(self.path()).unwrap_or_default();
        let mut header = String::new();
        let mut entries = Vec::new();
        for line in text.lines() {
            let t = line.trim();
            if t.starts_with('#') && entries.is_empty() {
                header.push_str(line);
                header.push('\n');
            } else if !t.is_empty() && !t.starts_with('#') {
                entries.push(t.split(" #").next().unwrap().trim().to_string());
            }
        }
        if header.is_empty() {
            header = self.header.to_string();
        }
        (header, entries)
    }

    /// Compares the list with `want` (entry, comment). Returns the failure text, or rewrites the list when
    /// `QB64RUST_UPDATE_LISTS=1`. Entries of the clone sets are kept as they are when the clone is missing.
    fn check(&self, want: &[(String, Option<String>)], have_clone: bool) -> Option<String> {
        let (header, have) = self.read();
        let checked = |e: &str| have_clone || !CLONE_SETS.iter().any(|s| e.starts_with(s));
        let want_names: Vec<&str> = want.iter().map(|(e, _)| e.as_str()).collect();
        let (new, stale) = list_diff(&have, &want_names, checked);
        let mut counts: Vec<(String, usize)> = Vec::new();
        for (e, _) in want {
            let set = e.split('/').next().unwrap().to_string();
            match counts.iter_mut().find(|(s, _)| *s == set) {
                Some((_, n)) => *n += 1,
                None => counts.push((set, 1)),
            }
        }
        eprintln!("{}: {} entries {counts:?}", self.file, want.len());
        if new.is_empty() && stale.is_empty() {
            return None;
        }
        if std::env::var_os("QB64RUST_UPDATE_LISTS").is_some_and(|v| v == "1") {
            let mut lines: Vec<String> = want
                .iter()
                .map(|(e, c)| match c {
                    Some(c) => format!("{e}  # {c}"),
                    None => e.clone(),
                })
                .collect();
            // Clone-set entries cannot be recomputed without the clone: keep them.
            #[expect(clippy::disallowed_methods, reason = "a list of file names, not BASIC source")]
            let old = std::fs::read_to_string(self.path()).unwrap_or_default();
            lines.extend(
                old.lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty() && !l.starts_with('#'))
                    .filter(|l| !checked(l.split(" #").next().unwrap().trim()))
                    .map(str::to_string),
            );
            lines.sort();
            let mut text = header;
            for l in lines {
                text.push_str(&l);
                text.push('\n');
            }
            std::fs::write(self.path(), text).unwrap();
            eprintln!("rewrote tests/{}", self.file);
            return None;
        }
        let mut msg = format!("tests/{} is out of date", self.file);
        if !new.is_empty() {
            msg.push_str(&format!(
                "\nnew entries (fix the cause, or add them):\n  {}",
                new.join("\n  ")
            ));
            for (e, c) in want.iter().filter(|(e, _)| new.contains(&e.as_str())) {
                if let Some(c) = c {
                    msg.push_str(&format!("\n  {e}: {c}"));
                }
            }
        }
        if !stale.is_empty() {
            msg.push_str(&format!("\nstale entries (remove them):\n  {}", stale.join("\n  ")));
        }
        msg.push_str("\nRegenerate with QB64RUST_UPDATE_LISTS=1 cargo test -p qb64rust-driver --test it inputs::");
        Some(msg)
    }
}

/// "Parse gaps", scenarios "New parse gap" and "Gap closed" (spec `testing/upstream-tests`): a program that newly
/// fails to parse is reported with its diagnostic, and one that parses cleanly asks for its entry to go.
#[test]
fn parse_gap_list_reports_new_and_closed_gaps() {
    let have = vec!["upstream/a.bas".to_string(), "upstream/closed.bas".to_string()];
    let (new, stale) = list_diff(&have, &["upstream/a.bas", "upstream/regressed.bas"], |_| true);
    assert_eq!(new, ["upstream/regressed.bas"]);
    assert_eq!(stale, ["upstream/closed.bas"]);
    // Without the clone, entries of its sets are kept, never reported stale.
    let have = vec!["qbasic/x.bas".to_string()];
    let checked = |e: &str| !CLONE_SETS.iter().any(|s| e.starts_with(s));
    assert_eq!(list_diff(&have, &[], checked), (vec![], vec![]));
    // The comment is the first parser diagnostic, else the first `Error` node.
    let gap = |src: &[u8]| run("t.bas".into(), write_temp(src).path(), Verdict::Accepted).parse_gap;
    assert_eq!(gap(b"PRINT 1\n"), None);
    assert!(
        gap(b"PRINT (1\n").is_some_and(|g| g.starts_with("1:")),
        "{:?}",
        gap(b"PRINT (1\n")
    );
}

/// A temporary `.bas` file holding `bytes`, deleted when dropped.
fn write_temp(bytes: &[u8]) -> tempfile::NamedTempFile {
    let mut f = tempfile::Builder::new().suffix(".bas").tempfile().unwrap();
    std::io::Write::write_all(&mut f, bytes).unwrap();
    f
}

/// "No false errors", "Rejected programs stay rejected" and "Parse gaps" (spec `testing/upstream-tests`): the
/// three lists name exactly the programs that need an entry.
#[test]
fn known_lists_are_exact() {
    let have_clone = clone_root().is_some();
    let ok = |o: &&Outcome| o.panic.is_none();
    let false_errors: Vec<(String, Option<String>)> = outcomes()
        .iter()
        .filter(ok)
        .filter(|o| o.verdict == Verdict::Accepted && o.first_real_error.is_some())
        .map(|o| (o.name.clone(), o.first_real_error.clone()))
        .collect();
    let unsupported_rejections: Vec<(String, Option<String>)> = outcomes()
        .iter()
        .filter(ok)
        .filter(|o| o.verdict == Verdict::Rejected && o.errors && o.first_real_error.is_none())
        .map(|o| (o.name.clone(), None))
        .collect();
    let parse_gaps: Vec<(String, Option<String>)> = outcomes()
        .iter()
        .filter(ok)
        .filter(|o| o.verdict == Verdict::Accepted || o.name.starts_with("qb64pe-source/"))
        .filter(|o| o.parse_gap.is_some())
        .map(|o| (o.name.clone(), o.parse_gap.clone()))
        .collect();
    let failures: Vec<String> = [
        FALSE_ERRORS.check(&false_errors, have_clone),
        UNSUPPORTED_REJECTIONS.check(&unsupported_rejections, have_clone),
        PARSE_GAPS.check(&parse_gaps, have_clone),
    ]
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// Entries of `tests\upstream\<file>` (`category/name`, `#` comments); none if the file does not exist.
fn upstream_list(file: &str) -> Vec<String> {
    #[expect(clippy::disallowed_methods, reason = "a list of file names, not BASIC source")]
    let text = std::fs::read_to_string(repo().join("tests/upstream").join(file)).unwrap_or_default();
    text.lines()
        .map(|l| l.split('#').next().unwrap().trim())
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

/// "Upstream progress" (spec `testing/upstream-tests`, design D7): `pass.list` and `deferred.list` name existing
/// upstream programs, no program is in both, and progress is the pass list out of the programs not deferred.
#[test]
fn upstream_progress() {
    let root = repo().join("tests/upstream/compile_tests");
    let deferred = upstream_list("deferred.list");
    let pass = upstream_list("pass.list");
    let mut problems = Vec::new();
    for (list, entries) in [("deferred.list", &deferred), ("pass.list", &pass)] {
        for e in entries {
            if !root.join(format!("{e}.bas")).is_file() {
                problems.push(format!("{list}: no upstream program {e}.bas"));
            }
        }
    }
    for e in pass.iter().filter(|e| deferred.contains(e)) {
        problems.push(format!("in both deferred.list and pass.list: {e}"));
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    let programs = files(&root, &["bas"]).len();
    let in_reach = programs - deferred.len();
    eprintln!(
        "upstream progress: {} of {in_reach} ({programs} programs, {} deferred)",
        pass.len(),
        deferred.len()
    );
    assert!(pass.len() <= in_reach);
}

/// The reasons a line of `tests\verification\known.list` may give (spec `testing/verification-suite`): a row of
/// `DIVERGENCES-QB64PE.md`, or one of these words, each optionally followed by `: <more>`; `bug` needs the `: <what>`.
const VERIFICATION_REASONS: &[&str] = &[
    "not supported yet",
    "varies",
    "not recorded",
    "recorded elsewhere",
    "bug",
];

/// Whether `reason` is a reason of [`VERIFICATION_REASONS`] or a row `D-0nn`.
fn verification_reason_ok(reason: &str) -> bool {
    let (word, more) = match reason.split_once(": ") {
        Some((w, m)) => (w, Some(m.trim())),
        None => (reason, None),
    };
    if more == Some("") {
        return false;
    }
    let row = word.len() == 5 && word.starts_with("D-") && word[2..].bytes().all(|b| b.is_ascii_digit());
    (row || VERIFICATION_REASONS.contains(&word)) && (word != "bug" || more.is_some())
}

/// "Every program is accounted for" (spec `testing/verification-suite`): each program of `verification\` is named
/// exactly once across `tests\verification\pass.list` and `known.list`, each name is a program, and each line of
/// `known.list` (`<name><TAB><reason>`) gives a reason of the vocabulary.
#[test]
fn verification_lists_are_exact() {
    let lists = repo().join("tests/verification");
    #[expect(clippy::disallowed_methods, reason = "a list of file names, not BASIC source")]
    let read = |file: &str| std::fs::read_to_string(lists.join(file)).unwrap_or_default();
    let mut named: Vec<(String, &str)> = Vec::new();
    let mut problems = Vec::new();
    let pass_text = read("pass.list");
    for line in pass_text.lines() {
        let name = line.split('#').next().unwrap().trim();
        if !name.is_empty() {
            named.push((name.to_string(), "pass.list"));
        }
    }
    let known_text = read("known.list");
    for line in known_text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let Some((name, reason)) = line.split_once('\t') else {
            problems.push(format!("known.list: no tab between name and reason: {line}"));
            continue;
        };
        if !verification_reason_ok(reason.trim()) {
            problems.push(format!("known.list: {name}: not a reason of the vocabulary: {reason}"));
        }
        named.push((name.trim().to_string(), "known.list"));
    }
    let programs: Vec<String> = std::fs::read_dir(repo().join("verification"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| has_ext(p, &["bas"]))
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    for (name, list) in &named {
        if !programs.contains(name) {
            problems.push(format!("{list}: no program verification/{name}.bas"));
        }
    }
    for p in &programs {
        let lists: Vec<&str> = named.iter().filter(|(n, _)| n == p).map(|(_, l)| *l).collect();
        match lists.len() {
            1 => {}
            0 => problems.push(format!("in neither pass.list nor known.list: {p}")),
            _ => problems.push(format!("named {} times ({}): {p}", lists.len(), lists.join(", "))),
        }
    }
    // A program's output with the fixes on (`fixed\<name>.out.txt`, design D4 of `fixes-switch`) names a program of
    // the suite, and nothing else stands in that folder.
    for entry in std::fs::read_dir(lists.join("fixed")).into_iter().flatten() {
        let file = entry.unwrap().file_name().to_string_lossy().into_owned();
        match file.strip_suffix(".out.txt") {
            Some(name) if programs.iter().any(|p| p == name) => {}
            Some(name) => problems.push(format!("fixed/{file}: no program verification/{name}.bas")),
            None => problems.push(format!("fixed/{file}: not a <name>.out.txt")),
        }
    }
    // Our output for a program that differs from QB64pe on purpose (`diverged\<name>.out.txt`, OpenSpec change
    // `known-output`, design D2): the program is on pass.list, and its `.divergences` names rows of
    // DIVERGENCES-QB64PE.md, which keep the reason its known.list row gave.
    #[expect(clippy::disallowed_methods, reason = "a Markdown table, not BASIC source")]
    let doc = std::fs::read_to_string(repo().join("docs/divergences/DIVERGENCES-QB64PE.md")).unwrap();
    let rows: Vec<String> = doc
        .lines()
        .filter_map(|l| l.strip_prefix("| D-"))
        .filter_map(|l| l.split_once(' ').map(|(n, _)| format!("D-{n}")))
        .collect();
    for entry in std::fs::read_dir(lists.join("diverged")).into_iter().flatten() {
        let file = entry.unwrap().file_name().to_string_lossy().into_owned();
        // `<name>.linux.out.txt` is our output on Linux, where it differs from `<name>.out.txt`; `<name>.macos.out.txt`
        // the same on macOS (design D6 of `m8-macos`).
        let Some((name, kind)) = file
            .strip_suffix(".linux.out.txt")
            .map(|n| (n, "linux"))
            .or_else(|| file.strip_suffix(".macos.out.txt").map(|n| (n, "macos")))
            .or_else(|| file.strip_suffix(".out.txt").map(|n| (n, "out")))
            .or_else(|| file.strip_suffix(".log.txt").map(|n| (n, "log")))
        else {
            problems.push(format!(
                "diverged/{file}: not a <name>.out.txt, <name>.linux.out.txt, <name>.macos.out.txt or <name>.log.txt"
            ));
            continue;
        };
        if !programs.iter().any(|p| p == name) {
            problems.push(format!("diverged/{file}: no program verification/{name}.bas"));
            continue;
        }
        if kind != "out" {
            if !lists.join(format!("diverged/{name}.out.txt")).is_file() {
                problems.push(format!("diverged/{file}: no diverged/{name}.out.txt beside it"));
            }
            continue;
        }
        if !named.iter().any(|(n, l)| n == name && *l == "pass.list") {
            problems.push(format!("diverged/{file}: {name} is not on pass.list"));
        }
        let listed = read(&format!("divergences/{name}.divergences"));
        let taken: Vec<&str> = listed
            .lines()
            .map(|l| l.split('#').next().unwrap().trim())
            .filter(|l| !l.is_empty())
            .collect();
        if taken.is_empty() {
            problems.push(format!("diverged/{file}: divergences/{name}.divergences names no row"));
        }
        for row in taken {
            if !rows.iter().any(|r| r == row) {
                problems.push(format!(
                    "divergences/{name}.divergences: {row} is not a row of DIVERGENCES-QB64PE.md"
                ));
            }
        }
    }
    assert!(
        programs.len() >= 2842,
        "found only {} verification programs",
        programs.len()
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Whether QB64pe's `.compile.txt` names a line of the program, as the runner's `recorded_line` reads it: a first
/// `LINE n:` with n of 1 or more, with no message before it that places the error in an included file.
fn names_a_line(compile_txt: &str) -> bool {
    let mut before = Vec::new();
    for line in compile_txt.lines() {
        if let Some(rest) = line.strip_prefix("LINE ")
            && let Some((n, _)) = rest.split_once(':')
            && let Ok(n) = n.parse::<u32>()
        {
            // "… in line 2 of <file> included", "… auto-included": the runner's INCLUDED_RE.
            let included = before
                .iter()
                .any(|l: &&str| l.contains("in line ") && (l.contains(" included") || l.contains(" auto-included")));
            return !included && n >= 1;
        }
        before.push(line);
    }
    false
}

/// "Exceptions to the line of a rejection" (spec `testing/verification-suite`): each row of
/// `tests\verification\lines.list` is `<name><TAB><line><TAB><reason>`, with a line of 1 or more and a reason, and
/// names, once, a program of `verification\` that QB64pe rejected (`(not compiled)`) on a line of its own file
/// (`names_a_line`), or a diverged rejection (`diverged\<name>.out.txt` holds `(not compiled)`), since a row of any
/// other program is never used.
#[test]
fn verification_lines_list_is_valid() {
    #[expect(
        clippy::disallowed_methods,
        reason = "a list of file names and a recording, not BASIC source"
    )]
    let read = |path: &Path| std::fs::read_to_string(path).unwrap_or_default();
    // QB64pe's recording echoes the source after `LINE n:`, in the program's own code page (`v44_x29`): read as the
    // runner does, not as UTF-8, so that such a file still names its line.
    #[expect(
        clippy::disallowed_methods,
        reason = "QB64pe's recording, read lossily as the runner reads it"
    )]
    let read_lossy = |path: &Path| String::from_utf8_lossy(&std::fs::read(path).unwrap_or_default()).into_owned();
    let text = read(&repo().join("tests/verification/lines.list"));
    let mut seen = Vec::new();
    let mut problems = Vec::new();
    for row in text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let fields: Vec<&str> = row.split('\t').collect();
        let [name, line, reason] = fields[..] else {
            problems.push(format!("lines.list: not <name><TAB><line><TAB><reason>: {row}"));
            continue;
        };
        if !line.parse::<u32>().is_ok_and(|n| n >= 1) {
            problems.push(format!("lines.list: {name}: not a line number: {line}"));
        }
        if reason.trim().is_empty() {
            problems.push(format!("lines.list: {name}: no reason"));
        }
        let out = read(&repo().join("verification").join(format!("{name}.out.txt")));
        // A diverged rejection (OpenSpec change `known-output`, design D3): QB64pe built the program, and its
        // `diverged\` sidecar holds `(not compiled)`, so the row is the only line compared.
        let diverged = read(&repo().join(format!("tests/verification/diverged/{name}.out.txt")));
        if !repo().join("verification").join(format!("{name}.bas")).is_file() {
            problems.push(format!("lines.list: no program verification/{name}.bas"));
        } else if diverged.trim_end() == "(not compiled)" {
            if out.trim_end() == "(not compiled)" {
                problems.push(format!("lines.list: {name}: a diverged rejection QB64pe rejected too"));
            }
        } else if out.trim_end() != "(not compiled)" {
            problems.push(format!("lines.list: {name}: not recorded (not compiled)"));
        } else if !names_a_line(&read_lossy(
            &repo().join("verification").join(format!("{name}.compile.txt")),
        )) {
            problems.push(format!(
                "lines.list: {name}: QB64pe's recording names no line of the program, so none is compared"
            ));
        }
        if seen.contains(&name) {
            problems.push(format!("lines.list: {name} named twice"));
        }
        seen.push(name);
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn verification_reasons() {
    for ok in [
        "D-026",
        "D-004: the index",
        "not supported yet",
        "varies: TIMER",
        "not recorded",
        "bug: PRINT USING",
    ] {
        assert!(verification_reason_ok(ok), "{ok}");
    }
    for bad in ["bug", "bug: ", "D-26", "D-0261", "flaky", "", "varies:"] {
        assert!(!verification_reason_ok(bad), "{bad}");
    }
}

/// Programs that compile cleanly but are known not to pass tier 2, each with its reason (`studies\archive\26` §3).
const CLEAN_NOT_PASSING: &str = "known_clean_not_passing.list";

/// Entries of `tests\differential\pass.list` (`group/name`, `#` comments) as input names (`differential/<group>/<name>.bas`).
fn differential_pass_list() -> Vec<String> {
    #[expect(clippy::disallowed_methods, reason = "a list of file names, not BASIC source")]
    let text =
        std::fs::read_to_string(repo().join("tests/differential/pass.list")).expect("tests/differential/pass.list");
    text.lines()
        .map(|l| l.split('#').next().unwrap().trim())
        .filter(|l| !l.is_empty())
        .map(|e| format!("differential/{e}.bas"))
        .collect()
}

/// "Clean programs are listed" (spec `testing/compiler-tests`, `studies\archive\26` §3): every corpus, upstream or
/// differential program the old compiler accepts and the new one compiles without an error is in `slice.list`, a
/// `pass.list` or `known_clean_not_passing.list`, so "never wrong code" covers every program that gets an
/// executable. The last list is shrink-only and hand-kept: an entry that no longer compiles cleanly, or that a pass
/// list names, must go.
#[test]
fn clean_programs_are_listed() {
    let have_clone = clone_root().is_some();
    let checked = |e: &str| have_clone || !CLONE_SETS.iter().any(|s| e.starts_with(s));
    #[expect(clippy::disallowed_methods, reason = "a list of file names, not BASIC source")]
    let slice = std::fs::read_to_string(repo().join("tests/corpus/slice.list")).unwrap();
    let passing: Vec<String> = slice
        .lines()
        .map(|l| l.split('#').next().unwrap().trim())
        .filter(|l| !l.is_empty())
        .map(|e| format!("corpus/{e}.bas"))
        .chain(upstream_list("pass.list").iter().map(|e| format!("upstream/{e}.bas")))
        .chain(differential_pass_list())
        .collect();
    let known = List {
        file: CLEAN_NOT_PASSING,
        header: "",
    }
    .read()
    .1;
    let clean: Vec<&str> = outcomes()
        .iter()
        .filter(|o| o.panic.is_none() && o.verdict == Verdict::Accepted && !o.errors)
        .map(|o| o.name.as_str())
        .filter(|n| {
            ["corpus/", "upstream/", "differential/"]
                .iter()
                .any(|s| n.starts_with(s))
        })
        .collect();
    eprintln!("clean corpus, upstream and differential programs: {}", clean.len());
    let mut problems = Vec::new();
    for n in clean.iter().filter(|n| !passing.iter().chain(&known).any(|e| e == *n)) {
        problems.push(format!(
            "compiles cleanly but is on no list (run it in tier 2, then add it to a pass list or to tests/{CLEAN_NOT_PASSING} with the reason): {n}"
        ));
    }
    for e in known.iter().filter(|e| checked(e)) {
        if !clean.contains(&e.as_str()) {
            problems.push(format!(
                "tests/{CLEAN_NOT_PASSING}: no longer compiles cleanly, remove it: {e}"
            ));
        } else if passing.contains(e) {
            problems.push(format!("tests/{CLEAN_NOT_PASSING}: on a pass list too, remove it: {e}"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The BASIC code of a source, without comments and string literals (a `'` outside a string starts a comment; a
/// line starting with `REM` is one), so names in them do not count as calls.
fn code_only(source: &[u8]) -> String {
    let mut out = String::new();
    for line in source.split(|&b| b == b'\n') {
        let trimmed = line.trim_ascii_start();
        if trimmed.len() >= 3 && trimmed[..3].eq_ignore_ascii_case(b"REM") {
            out.push('\n');
            continue;
        }
        let mut in_string = false;
        for &b in line {
            match (b, in_string) {
                (b'"', _) => in_string = !in_string,
                (b'\'', false) => break,
                (_, true) => {}
                (_, false) => out.push(char::from(b.to_ascii_uppercase())),
            }
        }
        out.push('\n');
    }
    out
}

/// Whether `code` (from [`code_only`]) uses `name` (upper case, with its suffix) as a word: not part of a longer
/// name, and for a name without suffix not followed by one (`ERR` does not match `ERROR` or `ERR%`).
fn uses_word(code: &str, name: &str) -> bool {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.';
    let suffix = |c: char| matches!(c, '$' | '%' | '&' | '!' | '#' | '~' | '`');
    code.match_indices(name).any(|(at, _)| {
        let before = code[..at].chars().next_back();
        let after = code[at + name.len()..].chars().next();
        !before.is_some_and(ident) && !after.is_some_and(|c| ident(c) || (!name.ends_with('$') && suffix(c)))
    })
}

/// The statements with a syntax node of their own (`qb64rust_sema::builtins::OWN_NODE`). `LPRINT` is also on the list
/// of built-ins no test runs (design D8 of `m3-console-files`).
const OWN_NODE: &[&str] = qb64rust_sema::builtins::OWN_NODE;

/// "Built-in coverage" (spec `testing/compiler-tests`, design D9 of `m2-core-builtins`): every built-in function
/// `sema` compiles is called in a program of `slice.list` (its output is compared with the old compiler's in tier 2)
/// and in a `typed` front-end test (its result type and argument conversions are pinned in tier 1).
#[test]
fn every_supported_builtin_is_covered() {
    let corpus = repo().join("tests/corpus");
    let slice: Vec<String> = slice_programs()
        .iter()
        .map(|l| code_only(&std::fs::read(corpus.join(format!("{l}.bas"))).unwrap()))
        .collect();
    let typed: Vec<String> = files(&repo().join("tests/frontend"), &["bas"])
        .iter()
        .map(|p| std::fs::read(p).unwrap())
        .filter(|b| b.starts_with(b"' TEST: typed"))
        .map(|b| code_only(&b))
        .collect();
    let ir: Vec<String> = files(&repo().join("tests/frontend"), &["bas"])
        .iter()
        .map(|p| std::fs::read(p).unwrap())
        .filter(|b| b.starts_with(b"' TEST: ir"))
        .map(|b| code_only(&b))
        .collect();
    assert!(!slice.is_empty() && !typed.is_empty() && !ir.is_empty());
    let mut missing = Vec::new();
    // A built-in statement: in a slice program, and in an `ir` test that pins its slots, places and items.
    let statements = qb64rust_sema::builtins::STATEMENTS.iter().map(|&(name, _)| name);
    for name in statements.chain(OWN_NODE.iter().copied()) {
        if !slice.iter().any(|c| uses_word(c, name)) {
            missing.push(format!("`{name}` is used in no program of tests/corpus/slice.list"));
        }
        if !ir.iter().any(|c| uses_word(c, name)) {
            missing.push(format!("`{name}` is used in no `ir` test of tests/frontend"));
        }
    }
    for s in qb64rust_sema::builtins::supported() {
        if !slice.iter().any(|c| uses_word(c, s.name)) {
            missing.push(format!(
                "`{}` is called in no program of tests/corpus/slice.list",
                s.name
            ));
        }
        if !typed.iter().any(|c| uses_word(c, s.name)) {
            missing.push(format!("`{}` is called in no `typed` test of tests/frontend", s.name));
        }
    }
    // A built-in no test runs (`tests/never_run.list`) is compiled and never run: its slice program holds it as code
    // that is not reached, so each also has a call-site program, where its call is compared with the old
    // compiler's.
    let callsite: Vec<String> = files(&repo().join("tests/callsite"), &["bas"])
        .iter()
        .map(|p| code_only(&std::fs::read(p).unwrap()))
        .collect();
    assert!(!callsite.is_empty());
    let (listed, problems) = never_run(&never_run_text());
    missing.extend(problems);
    let window: Vec<&str> = listed.iter().map(String::as_str).collect();
    let window = window.as_slice();
    missing.extend(without_callsite(window, &callsite));
    // A name that is a statement and a function (`_SCREENICON`) needs a call-site program for each.
    for &name in window {
        let statement = qb64rust_sema::builtins::STATEMENTS.iter().any(|&(n, _)| n == name);
        let function = qb64rust_sema::builtins::supported().any(|s| s.name == name);
        if statement && function {
            missing.extend(without_both_uses(name, &callsite));
        }
        // A statement with a node of its own must stand as a statement there: `LPRINT` is also a word of another
        // statement (`WIDTH LPRINT`).
        if OWN_NODE.contains(&name) && !used_as_statement(name, &callsite) {
            missing.push(format!(
                "`{name}` (a built-in no test runs) is used as a statement in no program of tests/callsite"
            ));
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

/// The text of `tests/never_run.list`.
#[expect(
    clippy::disallowed_methods,
    reason = "the list is the project's own ASCII file, not BASIC source"
)]
fn never_run_text() -> String {
    std::fs::read_to_string(repo().join("tests/never_run.list")).unwrap()
}

/// The reasons of `tests/never_run.list` (design D4 of `m4-coverage-review`; `sandbox`: design D6 of
/// `desktop-sandbox`).
const NEVER_RUN_REASONS: &[&str] = &["desktop", "printer", "keyboard", "person", "compiler", "sandbox"];

/// The names of `tests/never_run.list` (`text`), and one line per problem: a line that is not `<name>\t<reason>[
/// <note>]`, a reason outside [`NEVER_RUN_REASONS`], a name listed twice, a name that is no built-in `sema` compiles.
fn never_run(text: &str) -> (Vec<String>, Vec<String>) {
    let (mut names, mut problems) = (Vec::new(), Vec::new());
    for (i, line) in text.lines().enumerate() {
        let line = line.trim_end_matches('\r');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, rest)) = line.split_once('\t') else {
            problems.push(format!("tests/never_run.list line {}: no tab after the name", i + 1));
            continue;
        };
        let reason = rest.split(' ').next().unwrap_or("");
        if !NEVER_RUN_REASONS.contains(&reason) {
            problems.push(format!(
                "tests/never_run.list line {}: `{reason}` is no reason of the list",
                i + 1
            ));
        }
        let known = qb64rust_sema::builtins::STATEMENTS.iter().any(|&(n, _)| n == name)
            || qb64rust_sema::builtins::supported().any(|s| s.name == name)
            || OWN_NODE.contains(&name);
        if !known {
            problems.push(format!(
                "`{name}` is listed in tests/never_run.list and is no built-in that sema compiles"
            ));
        }
        if names.iter().any(|n| n == name) {
            problems.push(format!("`{name}` is listed twice in tests/never_run.list"));
        }
        names.push(name.to_string());
    }
    (names, problems)
}

/// The list's check names a listed name that is no built-in, a reason outside the set and a line without its tab
/// (spec `testing/compiler-tests`, "A listed name that is no built-in").
#[test]
fn never_run_list_problems_are_named() {
    let (names, problems) =
        never_run("# a comment\n_TITLE\tdesktop note\n_NOSUCH\tdesktop\nBEEP\tloud\nLPRINT\n_SCREENMOVE\tsandbox\n");
    assert_eq!(names, ["_TITLE", "_NOSUCH", "BEEP", "_SCREENMOVE"]);
    assert_eq!(
        problems,
        [
            "`_NOSUCH` is listed in tests/never_run.list and is no built-in that sema compiles",
            "tests/never_run.list line 4: `loud` is no reason of the list",
            "tests/never_run.list line 5: no tab after the name",
        ]
    );
}

/// `tools/coverage/builtin_runs.py --check` reads `sema`'s tables from the text of `builtins.rs` (design D3 of
/// `m4-coverage-review`): each row of `SUPPORTED` and `STATEMENTS` on a line of its own as `("NAME", Rule::` or
/// `("NAME", StmtRule::`, no other line of that form, and `OWN_NODE` on one line.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the source of sema's tables is the project's own Rust file, not BASIC source"
)]
fn builtin_tables_are_one_row_per_line() {
    use qb64rust_sema::builtins::{OWN_NODE, STATEMENTS, SUPPORTED};
    let text = std::fs::read_to_string(repo().join("crates/sema/src/builtins.rs")).unwrap();
    // The rows as builtin_runs.py's pattern finds them: `^\s*\("([A-Z_$0-9]+)", (?:Rule|StmtRule)::`.
    let mut rows = std::collections::BTreeSet::new();
    let mut count = 0;
    for line in text.lines() {
        let Some(rest) = line.trim_start().strip_prefix("(\"") else {
            continue;
        };
        let Some((name, after)) = rest.split_once('"') else {
            continue;
        };
        let word = name
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_' || b == b'$');
        if word && (after.starts_with(", Rule::") || after.starts_with(", StmtRule::")) {
            rows.insert(name.to_string());
            count += 1;
        }
    }
    assert_eq!(count, SUPPORTED.len() + STATEMENTS.len());
    let names = SUPPORTED.iter().map(|&(n, _)| n);
    for name in names.chain(STATEMENTS.iter().map(|&(n, _)| n)) {
        assert!(rows.contains(name), "`{name}` is no row of builtin_runs.py's form");
    }
    let own = format!(
        "\npub const OWN_NODE: &[&str] = &[{}];\n",
        OWN_NODE
            .iter()
            .map(|n| format!("\"{n}\""))
            .collect::<Vec<_>>()
            .join(", ")
    );
    assert!(text.replace("\r\n", "\n").contains(&own), "OWN_NODE is not on one line");
}

/// One line per name of `names` (as written, with its suffix) that no program of `callsite` (from [`code_only`])
/// uses.
fn without_callsite(names: &[&str], callsite: &[String]) -> Vec<String> {
    names
        .iter()
        .filter(|name| !callsite.iter().any(|c| uses_word(c, name)))
        .map(|name| format!("`{name}` (a built-in no test runs) is used in no program of tests/callsite"))
        .collect()
}

/// Whether `line` (without the blanks before it) starts with the word `name`.
fn first_word(name: &str, line: &str) -> bool {
    let more = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '$' | '%' | '&' | '!' | '#' | '~' | '`');
    line.strip_prefix(name)
        .is_some_and(|rest| !rest.chars().next().is_some_and(more))
}

/// Whether a program of `callsite` (from [`code_only`]) has `name` as the first word of a line: as a statement.
fn used_as_statement(name: &str, callsite: &[String]) -> bool {
    callsite
        .iter()
        .flat_map(|c| c.lines())
        .any(|line| first_word(name, line.trim_start()))
}

/// One line per use of `name` (a statement and a function of one name) that no program of `callsite` has: as a
/// statement (the first word of a line) and as a function (anywhere else).
fn without_both_uses(name: &str, callsite: &[String]) -> Vec<String> {
    let lines = || callsite.iter().flat_map(|c| c.lines()).map(str::trim_start);
    let statement = used_as_statement(name, callsite);
    let function = lines().any(|line| match line.strip_prefix(name) {
        Some(rest) if first_word(name, line) => uses_word(rest, name),
        _ => uses_word(line, name),
    });
    [(statement, "statement"), (function, "function")]
        .iter()
        .filter(|(found, _)| !found)
        .map(|(_, what)| {
            format!("`{name}` (a built-in no test runs) is used as a {what} in no program of tests/callsite")
        })
        .collect()
}

/// The rule for window built-ins names the one that has no call-site program, and tells `_TITLE` from `_TITLE$`
/// and a statement from a function of the same name.
#[test]
fn window_builtin_without_callsite_is_named() {
    let stmt = [code_only(b"$CONSOLE:ONLY\n_SCREENICON\nEND\n")];
    let func = [code_only(b"$CONSOLE:ONLY\nn = _SCREENICON\n_SCREENICONS\nEND\n")];
    assert_eq!(
        without_both_uses("_SCREENICON", &stmt),
        ["`_SCREENICON` (a built-in no test runs) is used as a function in no program of tests/callsite"]
    );
    assert_eq!(
        without_both_uses("_SCREENICON", &func),
        ["`_SCREENICON` (a built-in no test runs) is used as a statement in no program of tests/callsite"]
    );
    let both = [stmt[0].clone(), func[0].clone()];
    assert!(without_both_uses("_SCREENICON", &both).is_empty());
    // A word of another statement is no statement: `WIDTH LPRINT 80` does not stand for `LPRINT`.
    let width = [code_only(b"$CONSOLE:ONLY\nWIDTH LPRINT 80\nEND\n")];
    assert!(!used_as_statement("LPRINT", &width));
    let indented = [code_only(b"$CONSOLE:ONLY\nIF 0 THEN x = 1\n  LPRINT USING f; 1\n")];
    assert!(used_as_statement("LPRINT", &indented));
    let programs = [
        code_only(b"$CONSOLE:ONLY\n' _MOUSEHIDE in a comment\n_TITLE \"_ICON\"\nEND\n"),
        code_only(b"$CONSOLE:ONLY\nn = _SCREENX\nEND\n"),
    ];
    assert!(without_callsite(&["_TITLE", "_SCREENX"], &programs).is_empty());
    assert_eq!(
        without_callsite(&["_TITLE", "_TITLE$", "_MOUSEHIDE", "_ICON", "_SCREENX"], &programs),
        [
            "`_TITLE$` (a built-in no test runs) is used in no program of tests/callsite",
            "`_MOUSEHIDE` (a built-in no test runs) is used in no program of tests/callsite",
            "`_ICON` (a built-in no test runs) is used in no program of tests/callsite",
        ]
    );
}

/// The `.external` sidecars (design D2 of `testing-reset`; `tools\legacy_tests\README.md`): every screen program of
/// the corpus has one (its window is on a desktop, its result not the program's alone), and each sidecar is one line
/// beside a program: `<prog>.external` beside `<prog>.bas`, or for an upstream program, read from the clone,
/// `tests\upstream\external\<category>\<name>.external` beside the copy's `<category>\<name>.bas`.
#[test]
fn external_sidecars_mark_programs() {
    let mut problems = Vec::new();
    let corpus = repo().join("tests/corpus");
    for screen in files(&corpus, &["screen", "keys"]) {
        let name = screen.file_name().unwrap().to_string_lossy().into_owned();
        let prog = name.split('.').next().unwrap();
        if screen.with_file_name(format!("{prog}.bas")).is_file()
            && !screen.with_file_name(format!("{prog}.external")).is_file()
        {
            problems.push(format!(
                "{}: a screen program without {prog}.external",
                rel_name("", &corpus, &screen)
            ));
        }
    }
    let upstream = repo().join("tests/upstream");
    for (root, beside) in [
        (corpus.clone(), corpus.clone()),
        (repo().join("verification"), repo().join("verification")),
        (upstream.join("external"), upstream.join("compile_tests")),
    ] {
        for sidecar in files(&root, &["external"]) {
            let rel = sidecar.strip_prefix(&root).unwrap().with_extension("bas");
            if !beside.join(&rel).is_file() {
                problems.push(format!("{}: names no program", sidecar.display()));
            }
            #[expect(clippy::disallowed_methods, reason = "a one-line reason, not BASIC source")]
            let text = std::fs::read_to_string(&sidecar).unwrap_or_default();
            if text.trim().is_empty() || text.trim().lines().count() != 1 {
                problems.push(format!("{}: not one line saying why", sidecar.display()));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Every program of the corpus, `verification\` and the upstream copy that calls `_OPENHOST` or `_OPENCLIENT` has an
/// `.external` sidecar starting `network:`. The runner skips those programs on a Windows host, because a program
/// that opens a port makes Windows Defender Firewall ask the user (`AGENTS.md` working rule 6, 2026-11-05). A missing
/// sidecar would let one run there.
#[test]
fn network_programs_are_marked() {
    let upstream = repo().join("tests/upstream");
    let mut problems = Vec::new();
    for (root, sidecars) in [
        (repo().join("tests/corpus"), None),
        (repo().join("verification"), None),
        (upstream.join("compile_tests"), Some(upstream.join("external"))),
    ] {
        for bas in files(&root, &["bas"]) {
            let code = code_only(&std::fs::read(&bas).unwrap());
            // Without the underscore under `$NOPREFIX`.
            if !["_OPENHOST", "_OPENCLIENT", "OPENHOST", "OPENCLIENT"]
                .iter()
                .any(|name| uses_word(&code, name))
            {
                continue;
            }
            let sidecar = match &sidecars {
                Some(dir) => dir.join(bas.strip_prefix(&root).unwrap()).with_extension("external"),
                None => bas.with_extension("external"),
            };
            #[expect(clippy::disallowed_methods, reason = "a one-line reason, not BASIC source")]
            let text = std::fs::read_to_string(&sidecar).unwrap_or_default();
            if !text.starts_with("network:") {
                problems.push(format!(
                    "{}: calls _OPENHOST or _OPENCLIENT, and {} does not start with `network:`",
                    rel_name("", &root, &bas),
                    sidecar.file_name().unwrap().to_string_lossy()
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// A verification program of `pass.list` with a `$EXTENSIONS` line is judged by its `diverged\` output and names
/// D-085 in its `divergences\` sidecar: QB64pe rejects the line, so its recording can never be the expected result
/// (`DIVERGENCES-QB64PE.md` D-085). `v85_a1` failed a run on 2026-12-08 without them. A program with a `$STRINGS`
/// line is judged the same way, and names D-094 (OpenSpec change `utf8-strings`, design D9).
#[test]
fn extension_programs_are_judged_by_their_diverged_output() {
    let lists = repo().join("tests/verification");
    #[expect(clippy::disallowed_methods, reason = "a list of names, not BASIC source")]
    let pass = std::fs::read_to_string(lists.join("pass.list")).unwrap();
    let pass: std::collections::HashSet<&str> = pass.lines().map(str::trim).collect();
    let mut problems = Vec::new();
    for bas in files(&repo().join("verification"), &["bas"]) {
        let name = bas.file_stem().unwrap().to_string_lossy().into_owned();
        if !pass.contains(name.as_str()) {
            continue;
        }
        let source = std::fs::read(&bas).unwrap();
        problems.extend(judged_by_diverged_output(&lists, &name, &source));
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The metacommands QB64pe rejects that a program of the new language may hold, with the row that says so.
const REJECTED_LINES: &[(&str, &str)] = &[("$EXTENSIONS", "D-085"), ("$STRINGS", "D-094")];

/// What is missing for the verification program `name`, whose text is `source`, to be judged by its `diverged\`
/// output: for each line of [`REJECTED_LINES`] it holds, the output and the row in its sidecar. `lists` is
/// `tests\verification`.
fn judged_by_diverged_output(lists: &Path, name: &str, source: &[u8]) -> Vec<String> {
    let mut problems = Vec::new();
    for &(word, row) in REJECTED_LINES {
        let has_line = source.split(|&b| b == b'\n').any(|line| {
            let line = line.trim_ascii();
            let line = line.strip_prefix(b"'").map_or(line, <[u8]>::trim_ascii);
            line.len() > word.len()
                && line[..word.len()].eq_ignore_ascii_case(word.as_bytes())
                && matches!(line[word.len()], b':' | b' ' | b'\t')
        });
        if !has_line {
            continue;
        }
        if !lists.join(format!("diverged/{name}.out.txt")).is_file() {
            problems.push(format!("{name}: has a `{word}` line and no diverged\\{name}.out.txt"));
        }
        #[expect(clippy::disallowed_methods, reason = "a list of row ids, not BASIC source")]
        let rows = std::fs::read_to_string(lists.join(format!("divergences/{name}.divergences"))).unwrap_or_default();
        if !rows.lines().any(|l| l.starts_with(row)) {
            problems.push(format!(
                "{name}: has a `{word}` line and its divergences\\{name}.divergences does not name {row}"
            ));
        }
    }
    problems
}

/// The check fails for a `$STRINGS` program whose `diverged\` output or row is missing, and passes with them (task
/// 2.4 of `utf8-strings`).
#[test]
fn a_strings_program_needs_its_diverged_output() {
    let d = tempfile::tempdir().unwrap();
    let lists = d.path();
    std::fs::create_dir_all(lists.join("diverged")).unwrap();
    std::fs::create_dir_all(lists.join("divergences")).unwrap();
    let source = b"$STRINGS:UTF8\r\nPRINT 1\r\n";
    assert_eq!(judged_by_diverged_output(lists, "p", source).len(), 2);
    std::fs::write(lists.join("diverged/p.out.txt"), "1\nexit=0\n").unwrap();
    assert_eq!(judged_by_diverged_output(lists, "p", source).len(), 1);
    std::fs::write(lists.join("divergences/p.divergences"), "D-094  # UTF-8 strings\n").unwrap();
    assert!(judged_by_diverged_output(lists, "p", source).is_empty());
    assert!(judged_by_diverged_output(lists, "q", b"' the $STRINGS line\nPRINT 1\n").is_empty());
    assert!(judged_by_diverged_output(lists, "q", b"$STRINGSX\n").is_empty());
}

#[test]
fn coverage_words() {
    let code = code_only(b"PRINT err; Chr$(1) ' LEN(x)\nx$ = \"INSTR(\"\nREM LEFT$(a, 1)\nERROR 5: e = errx\n");
    assert!(uses_word(&code, "ERR"));
    assert!(uses_word(&code, "CHR$"));
    assert!(!uses_word(&code, "LEN"), "in a comment");
    assert!(!uses_word(&code, "INSTR"), "in a string");
    assert!(!uses_word(&code, "LEFT$"), "in a REM line");
    assert!(!uses_word(&code_only(b"ERROR 1: e = errx: f = err%\n"), "ERR"));
}

/// Extensions `tools\upstream\copy_upstream_tests.py` copies (design D1).
const COPIED: &[&str] = &[
    "bas",
    "bi",
    "bm",
    "h",
    "c",
    "output",
    "err",
    "license",
    "noprompt",
    "compile-from-base",
    "md",
];

/// The copy in `tests\upstream\compile_tests` equals the clone's suite: same files, same bytes. A difference means
/// the clone was updated: rerun the copy script with `--commit-ok`.
#[test]
fn upstream_copy_matches_the_clone() {
    let Some(clone) = clone_root() else {
        eprintln!("skipped: no QB64pe clone (upstream copy not compared)");
        return;
    };
    let theirs_root = clone.join("tests/compile_tests");
    let ours_root = repo().join("tests/upstream/compile_tests");
    let rel = |root: &Path, p: &Path| p.strip_prefix(root).unwrap().to_path_buf();
    let theirs: Vec<PathBuf> = files(&theirs_root, COPIED)
        .iter()
        .map(|p| rel(&theirs_root, p))
        .collect();
    let ours: Vec<PathBuf> = files(&ours_root, COPIED).iter().map(|p| rel(&ours_root, p)).collect();
    let mut diff = Vec::new();
    for p in &theirs {
        if !ours.contains(p) {
            diff.push(format!("missing from the copy: {}", p.display()));
        } else if std::fs::read(theirs_root.join(p)).unwrap() != std::fs::read(ours_root.join(p)).unwrap() {
            diff.push(format!("differs from the clone: {}", p.display()));
        }
    }
    for p in &ours {
        if !theirs.contains(p) {
            diff.push(format!("not in the clone: {}", p.display()));
        }
    }
    assert!(
        diff.is_empty(),
        "{}\nrerun tools/upstream/copy_upstream_tests.py --commit-ok",
        diff.join("\n")
    );
}
