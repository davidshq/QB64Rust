//! The transcripts of the guide's topic guides (OpenSpec change `guide-topics`, design 5; spec `testing/guide`, "A
//! transcript is a tested text"). A transcript is `tests\guide\topics\<name>.transcript`, what the commands of
//! `<name>.cmd` print: each command's standard output, then its standard error. A command is a `qb64rust` line, or
//! the name of a program a line before it built, which runs with `QB64PE_NOPROMPT=y`.
//!
//! A line of a `.cmd` that starts with `#` is not shown on the page. Two such lines steer the test:
//! - `# builds`: the commands build a program, so the transcript is compared by the `#[ignore]`d test, which runs
//!   with the CLI tests that build (as those of `call_trace.rs`). Without it, the commands build nothing (a compile
//!   error) and are compared in the ordinary test run.
//! - `# in <program>`: the contents of `<program>.files` are copied into the folder the commands run in, beside
//!   the folder's own files, as the runner copies them for a run of the program.
//!
//! Each `.cmd` runs in a scratch folder of its own. What would differ between machines is written the same way
//! everywhere (the user chose this on 2026-12-11): the scratch folder's path is left out, so that `settings from
//! C:\…\qb64rust.toml` reads `settings from qb64rust.toml`; the folder `qb64rust test` keeps for a failed test is
//! written `<temp>\qb64rust-test\…\tests\<test>\temp`; and a test's time, `(0.18 s)`, is compared masked. A
//! transcript that still holds a drive letter or a path above its folder fails. `QB64RUST_BLESS=1` writes the
//! transcripts in place of comparing them.

use crate::support::{self, COMPILER_LIMIT, PROGRAM_LIMIT, run, unattended};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The environment variable that writes the transcripts in place of comparing them.
const BLESS_ENV: &str = "QB64RUST_BLESS";

/// One `.cmd` file: its commands, whether they build a program, and the program whose `.files` they run beside.
struct Script {
    name: String,
    commands: Vec<Vec<String>>,
    builds: bool,
    within: Option<String>,
}

/// The `.cmd` files of `folder`, in name order.
fn scripts(folder: &Path) -> Vec<Script> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "cmd"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|p| parse(p.file_stem().unwrap().to_str().unwrap(), &read_text(p).unwrap()))
        .collect()
}

/// A `.cmd` or `.transcript` file's text, with CR LF read as LF; None when there is no such file.
#[expect(
    clippy::disallowed_methods,
    reason = "a transcript and its commands are UTF-8 text, not BASIC source"
)]
fn read_text(p: &Path) -> Option<String> {
    std::fs::read_to_string(p).ok().map(|s| s.replace("\r\n", "\n"))
}

/// A `.cmd` file's text read as a [`Script`].
fn parse(name: &str, text: &str) -> Script {
    let mut script = Script {
        name: name.to_owned(),
        commands: Vec::new(),
        builds: false,
        within: None,
    };
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(comment) = line.strip_prefix('#') {
            let comment = comment.trim();
            if comment == "builds" {
                script.builds = true;
            } else if let Some(p) = comment.strip_prefix("in ") {
                script.within = Some(p.trim().to_owned());
            }
            continue;
        }
        script
            .commands
            .push(line.split_whitespace().map(str::to_owned).collect());
    }
    script
}

/// Copies the files of `folder` (not its subfolders) into `to`, and with `within` the contents of
/// `<within>.files` too.
fn stage(folder: &Path, within: Option<&str>, to: &Path) {
    for e in std::fs::read_dir(folder).unwrap() {
        let p = e.unwrap().path();
        if p.is_file() {
            std::fs::copy(&p, to.join(p.file_name().unwrap())).unwrap();
        }
    }
    if let Some(p) = within {
        let files = folder.join(format!("{p}.files"));
        assert!(files.is_dir(), "`# in {p}`: no folder {}", files.display());
        copy_tree(&files, to);
    }
}

/// Copies the tree `from` into `to`.
fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let p = e.unwrap().path();
        let dest = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_tree(&p, &dest);
        } else {
            std::fs::copy(&p, &dest).unwrap();
        }
    }
}

#[expect(clippy::disallowed_methods, reason = "the compiler's and the program's own messages")]
fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
    .replace("\r\n", "\n")
}

/// Runs the script's commands in `dir`: what they print, as a transcript holds it.
fn perform(script: &Script, dir: &Path) -> String {
    let mut out = String::new();
    for words in &script.commands {
        let o = if words[0] == "qb64rust" {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_qb64rust"));
            cmd.env(support::OBJECTS_LOCK_ENV, support::objects_lock());
            run(cmd.current_dir(dir).args(&words[1..]), None, COMPILER_LIMIT, "compiler")
        } else {
            let exe = dir.join(format!("{}{}", words[0], std::env::consts::EXE_SUFFIX));
            run(
                unattended(&exe).current_dir(dir).args(&words[1..]),
                None,
                PROGRAM_LIMIT,
                "program",
            )
        };
        out.push_str(&text(&o));
    }
    normalize(&out, dir)
}

/// The forms a path may take in what a command prints: as given, canonical without its `\\?\` prefix, and each
/// with forward slashes.
fn spellings(p: &Path) -> Vec<String> {
    let mut out = vec![p.display().to_string()];
    if let Ok(c) = p.canonicalize() {
        out.push(c.display().to_string().trim_start_matches(r"\\?\").to_owned());
    }
    let slashed: Vec<String> = out.iter().map(|s| s.replace('\\', "/")).collect();
    out.extend(slashed);
    out.sort_by_key(|s| std::cmp::Reverse(s.len()));
    out.dedup();
    out
}

/// The printed text with the scratch folder's path left out, and the folder a failed test keeps written as
/// `<temp>\qb64rust-test\…\tests\<test>\temp`.
fn normalize(printed: &str, dir: &Path) -> String {
    let mut s = printed.to_owned();
    for d in spellings(dir) {
        let d = d.trim_end_matches(['\\', '/']);
        s = s
            .replace(&format!("{d}\\"), "")
            .replace(&format!("{d}/"), "")
            .replace(d, ".");
    }
    const KEPT: &str = "its folder is kept: ";
    s.lines()
        .map(|line| match line.strip_prefix(KEPT) {
            Some(path) => {
                let sep = if path.contains('\\') { '\\' } else { '/' };
                match path.find(&format!("{sep}tests{sep}")) {
                    Some(at) => format!("{KEPT}<temp>{sep}qb64rust-test{sep}…{}", &path[at..]),
                    None => line.to_owned(),
                }
            }
            None => line.to_owned(),
        })
        .map(|l| l + "\n")
        .collect()
}

/// The text with each time `(<seconds> s)` written `(… s)`, for the comparison.
fn mask_times(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(end) = rest.find(" s)") {
        let head = &rest[..end];
        let digits = head.len() - head.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.').len();
        let start = end - digits;
        if digits > 0 && start > 0 && head.as_bytes()[start - 1] == b'(' {
            out.push_str(&rest[..start]);
            out.push('…');
        } else {
            out.push_str(&rest[..end]);
        }
        out.push_str(" s)");
        rest = &rest[end + 3..];
    }
    out.push_str(rest);
    out
}

/// Why a transcript's text must not reach the repository: a drive letter or a path above its folder.
fn leak(s: &str) -> Option<String> {
    let b = s.as_bytes();
    for i in 0..b.len().saturating_sub(2) {
        if b[i].is_ascii_alphabetic() && b[i + 1] == b':' && (b[i + 2] == b'\\' || b[i + 2] == b'/') {
            return Some(format!("a drive letter: {}", s[i..].lines().next().unwrap_or("")));
        }
    }
    ["..\\", "../"]
        .iter()
        .find(|p| s.contains(**p))
        .map(|p| format!("a path above its folder ({p})"))
}

/// Runs each script of `folder` that builds (or each that does not) and compares what it prints with its
/// `.transcript`, or with `bless` writes it. The problems, one per transcript.
fn check_folder(folder: &Path, builds: bool, bless: bool) -> Vec<String> {
    let mut problems = Vec::new();
    for script in scripts(folder).into_iter().filter(|s| s.builds == builds) {
        let file = folder.join(format!("{}.transcript", script.name));
        let dir = tempfile::Builder::new()
            .prefix(&format!("qb64rust-tx-{}-", script.name))
            .tempdir()
            .unwrap();
        stage(folder, script.within.as_deref(), dir.path());
        let printed = perform(&script, dir.path());
        if let Some(why) = leak(&printed) {
            problems.push(format!(
                "{}.transcript: what {}.cmd prints holds {why}",
                script.name, script.name
            ));
            continue;
        }
        if bless {
            std::fs::write(&file, &printed).unwrap();
            continue;
        }
        let Some(recorded) = read_text(&file) else {
            problems.push(format!("{}.transcript: missing ({BLESS_ENV}=1 writes it)", script.name));
            continue;
        };
        if let Some(why) = leak(&recorded) {
            problems.push(format!("{}.transcript: holds {why}", script.name));
        } else if mask_times(&recorded) != mask_times(&printed) {
            problems.push(format!(
                "{}.transcript: differs from what {}.cmd prints ({BLESS_ENV}=1 writes it)\n--- recorded\n{recorded}--- printed\n{printed}",
                script.name, script.name
            ));
        }
    }
    problems
}

/// The guide's folder of topic programs.
fn topics() -> PathBuf {
    support::repo().join("tests").join("guide").join("topics")
}

fn bless() -> bool {
    std::env::var_os(BLESS_ENV).is_some_and(|v| v == "1")
}

/// The guide's transcripts whose commands build nothing, such as a compile error.
#[test]
fn the_guide_s_transcripts_that_build_nothing() {
    let problems = check_folder(&topics(), false, bless());
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The guide's transcripts whose commands build a program: a warning, `qb64rust test`, a call stack.
#[test]
#[ignore = "builds programs with the C++ toolchain, as the CLI tests that build"]
fn the_guide_s_transcripts_that_build() {
    let problems = check_folder(&topics(), true, bless());
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The scratch transcript of a compile error: written by a bless, then equal, then different after one word of
/// it is changed.
#[test]
fn a_transcript_is_written_then_compared() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path();
    write(&f.join("typo.bas"), "DIM total AS LONG\ntotal = 5\nPRINT totl\n");
    write(&f.join("qb64rust.toml"), "[project]\nedition = \"next\"\n");
    write(&f.join("typo.cmd"), "qb64rust typo.bas\n");
    assert_eq!(check_folder(f, false, false).len(), 1, "no transcript yet");
    assert_eq!(check_folder(f, false, true), Vec::<String>::new());
    let got = read_text(&f.join("typo.transcript")).unwrap();
    assert!(got.contains("typo.bas:3:7: error: variable `totl`"), "{got}");
    assert_eq!(check_folder(f, false, false), Vec::<String>::new());
    write(&f.join("typo.transcript"), &got.replace("error", "warning"));
    let problems = check_folder(f, false, false);
    assert!(
        problems.len() == 1 && problems[0].contains("typo.transcript: differs"),
        "{problems:?}"
    );
}

/// A program of a folder named by `# in`, a warning beside a settings file, `qb64rust test` failing, and a call
/// stack: each written by a bless with no local path in it, then equal, then different after one word.
#[test]
#[ignore = "builds programs with the C++ toolchain, as the CLI tests that build"]
fn transcripts_that_build_are_written_then_compared() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path();
    write(&f.join("qb64rust.toml"), "[project]\nedition = \"next\"\n");
    write(
        &f.join("game.files/walls.bas"),
        "MODULE Walls\nEXPORT CanWalk\n\nFUNCTION CanWalk (x AS LONG) RETURNS LONG\n    CanWalk = x >= 0\nEND FUNCTION\n",
    );
    write(
        &f.join("game.files/walls_test.bas"),
        "IMPORT Walls\n\nSUB TestInside\n    AssertTrue(Walls.CanWalk(2), \"inside\")\nEND SUB\n\n\
         SUB TestEdge\n    AssertFalse(Walls.CanWalk(0), \"the edge is a wall\")\nEND SUB\n",
    );
    write(
        &f.join("game.bas"),
        "IMPORT Walls\nPRINT Walls.CanWalk(1)\nSUB Spare\nEND SUB\n",
    );
    write(&f.join("game-warn.cmd"), "# builds\n# in game\nqb64rust -w game.bas\n");
    write(
        &f.join("game-test.cmd"),
        "# builds\n# in game\nqb64rust test walls_test.bas --jobs 1\n",
    );
    write(
        &f.join("stack.bas"),
        "$CONSOLE:ONLY\nDIM a(1 TO 3) AS LONG\nFill(a(), 3)\nFill(a(), 4)\n\
         SUB Fill (arr() AS LONG, n AS LONG)\n    arr(n) = 1\nEND SUB\n",
    );
    write(
        &f.join("stack.cmd"),
        "# builds\nqb64rust stack.bas --call-trace\nstack\n",
    );
    assert_eq!(check_folder(f, true, true), Vec::<String>::new());
    let read = |n: &str| read_text(&f.join(format!("{n}.transcript"))).unwrap();
    let warn = read("game-warn");
    assert!(
        warn.contains("settings from qb64rust.toml\n") && warn.contains("SUB `Spare` is never called"),
        "{warn}"
    );
    let test = read("game-test");
    assert!(
        test.contains("FAIL    walls_test.bas:TestEdge (") && test.contains("its folder is kept: <temp>"),
        "{test}"
    );
    let stack = read("stack");
    assert!(
        stack.contains("Subscript out of range (error 9)\nCall stack:\n  SUB Fill (stack.bas:6)"),
        "{stack}"
    );
    // A second run takes other times and another kept folder: still equal.
    assert_eq!(check_folder(f, true, false), Vec::<String>::new());
    write(&f.join("stack.transcript"), &stack.replace("Subscript", "Index"));
    let problems = check_folder(f, true, false);
    assert!(
        problems.len() == 1 && problems[0].contains("stack.transcript: differs"),
        "{problems:?}"
    );
}

/// What differs between machines is written the same way, and what would leak a local path is found.
#[test]
fn what_differs_between_machines() {
    assert_eq!(
        mask_times("ok    a (0.18 s)\nFAIL  b (12 s)\n(s)\n"),
        "ok    a (… s)\nFAIL  b (… s)\n(s)\n"
    );
    let dir = Path::new(r"C:\scratch\qb64rust-tx-a");
    assert_eq!(
        normalize(
            "settings from C:\\scratch\\qb64rust-tx-a\\qb64rust.toml\n\
             its folder is kept: C:\\Users\\x\\Temp\\qb64rust-test\\6ea6\\15304\\tests\\TestEdge\\temp\n",
            dir
        ),
        "settings from qb64rust.toml\nits folder is kept: <temp>\\qb64rust-test\\…\\tests\\TestEdge\\temp\n"
    );
    assert!(leak("building C:\\x\\p.exe\n").is_some());
    assert!(leak("see ..\\lib.bm\n").is_some());
    assert!(leak("p.bas:3:7: error: x\n").is_none());
    let s = parse("t", "# builds\n# in game\n\nqb64rust -w game.bas\ngame\n");
    assert!(s.builds);
    assert_eq!(s.within.as_deref(), Some("game"));
    assert_eq!(s.commands, vec![vec!["qb64rust", "-w", "game.bas"], vec!["game"]]);
}
