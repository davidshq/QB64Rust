//! The edition of a project (OpenSpec change `edition-next`; spec `compiler/editions`): what `edition = "next"`
//! turns on, the keys that go over it, `--edition`, `--no-settings` and `--list-editions`. Each run stops at a dump
//! or an error, so none builds.

use crate::support::{self, COMPILER_LIMIT, run};
use std::path::Path;
use std::process::{Command, Output};

/// An `ENUM` block and a use of it: it compiles only where `ENUM` is on.
const BLOCK: &str = "ENUM Hue\n    Red\n    Green\nEND ENUM\nDIM c AS Hue\nc = Hue.Green\n";

/// The error `OPTION _EXPLICIT` gives for `x`.
const UNDECLARED: &str = "variable `x` (SINGLE) is not declared (`OPTION _EXPLICIT`)";

fn qb64rust(dir: &Path, args: &[&str]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_qb64rust"));
    cmd.env(support::OBJECTS_LOCK_ENV, support::objects_lock());
    run(cmd.current_dir(dir).args(args), None, COMPILER_LIMIT, "compiler")
}

#[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The check of `p.bas` in `dir` with `args` before it: its exit status and its output.
fn check(dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    let mut all = vec!["--dump", "ir"];
    all.extend_from_slice(args);
    all.push("p.bas");
    let o = qb64rust(dir, &all);
    (o.status.code(), text(&o))
}

/// "What the next edition turns on": an `ENUM` with no `$EXTENSIONS` line compiles, and an undeclared variable is
/// the error of `OPTION _EXPLICIT`, also in an included file. With no edition, both are as QB64pe has them.
#[test]
fn the_next_edition() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("p.bas"), BLOCK);
    assert_eq!(check(d.path(), &[]).0, Some(1));
    write(&d.path().join("qb64rust.toml"), "[project]\nedition = \"next\"\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(0), "{out}");

    write(&d.path().join("p.bas"), "x = 1\nPRINT x\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains(&format!("p.bas:1:1: error: {UNDECLARED}")), "{out}");

    write(&d.path().join("p.bas"), "'$INCLUDE: 'lib.bm'\n");
    write(&d.path().join("lib.bm"), "y = 2\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("lib.bm:1:1: error: variable `y`"), "{out}");

    write(&d.path().join("qb64rust.toml"), "[project]\nedition = \"qb64pe\"\n");
    assert_eq!(check(d.path(), &[]).0, Some(0));
}

/// "Settings go over the edition": `explicit = false` in a `next` project, and `explicit = true` alone.
#[test]
fn explicit_goes_over_the_edition() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("p.bas"), "x = 1\nPRINT x\n");
    write(
        &d.path().join("qb64rust.toml"),
        "[project]\nedition = \"next\"\nexplicit = false\n",
    );
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(0), "{out}");
    write(&d.path().join("qb64rust.toml"), "[project]\nexplicit = true\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains(UNDECLARED), "{out}");
}

/// "The edition key" and "A bad explicit key": the file and its line are named.
#[test]
fn a_bad_edition_or_explicit() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("p.bas"), "PRINT 1\n");
    write(&d.path().join("qb64rust.toml"), "[project]\nedition = \"2027\"\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("qb64rust.toml:2:"), "{out}");
    assert!(out.contains("\"next\" or \"qb64pe\""), "{out}");
    write(&d.path().join("qb64rust.toml"), "[project]\nexplicit = \"yes\"\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("qb64rust.toml:2:"), "{out}");
}

/// "Edition option": `--edition next` with no settings file, `--no-settings` over a `next` file, and a bad value.
#[test]
fn the_edition_option() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("p.bas"), "x = 1\nPRINT x\n");
    assert_eq!(check(d.path(), &[]).0, Some(0));
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains(UNDECLARED), "{out}");

    write(&d.path().join("qb64rust.toml"), "[project]\nedition = \"next\"\n");
    assert_eq!(check(d.path(), &[]).0, Some(1));
    let (code, out) = check(d.path(), &["--no-settings"]);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(0), "{out}");

    let (code, out) = check(d.path(), &["--edition", "modern"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("\"next\" or \"qb64pe\""), "{out}");
}

/// "The group turns declarations with a value on" (OpenSpec change `declare-with-value`): in the edition `next`,
/// with no `$EXTENSIONS` line, a `DIM` with a value and a `FOR` line that declares its counter compile, and each
/// declares its name for `OPTION _EXPLICIT`, which `next` turns on. In the edition `qb64pe` the same file fails.
#[test]
fn the_next_edition_declares_with_a_value() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("p.bas"),
        "DIM n AS LONG = 3\nFOR i AS INTEGER = 1 TO n\n    PRINT i * n\nNEXT\n",
    );
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(1), "{out}");
}

/// "The group turns compound assignment on" (OpenSpec change `compound-assign`): in the edition `next`, with no
/// `$EXTENSIONS` line, `+=`, `-=` and `*=` compile. In the edition `qb64pe` the same file fails.
#[test]
fn the_next_edition_has_compound_assignment() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("p.bas"),
        "DIM n AS LONG = 3\nDIM a(2) AS INTEGER\nn += 2\na(1) -= n\nn *= 4\nPRINT n; a(1)\n",
    );
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(1), "{out}");
}

/// "The group turns interpolated strings on" (OpenSpec change `string-interpolation`): in the edition `next`, with
/// no `$EXTENSIONS` line, a `PRINT` of an interpolated string compiles, its number through `_TOSTR$`. In the
/// edition `qb64pe` the same file fails.
#[test]
fn the_next_edition_has_interpolated_strings() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("p.bas"), "DIM n AS LONG = 3\nPRINT $\"{n} items\"\n");
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("_TOSTR"), "{out}");
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(1), "{out}");
}

/// "The group turns RETURNVALUE on" (OpenSpec change `return-value`): in the edition `next`, with no `$EXTENSIONS`
/// line, a FUNCTION with one result and one with two compile, and a `GOSUB` fails with the message that says to
/// write a SUB. In the edition `qb64pe` the file with results fails.
#[test]
fn the_next_edition_has_return_values() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("p.bas"),
        "DIM q AS LONG, r AS LONG\nq, r = DivMod(17, 5)\nPRINT Twice(q); r\n\
         FUNCTION Twice (n AS LONG) RETURNS LONG\n    RETURN n * 2\nEND FUNCTION\n\
         FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)\n    \
         RETURN a \\ b, a MOD b\nEND FUNCTION\n",
    );
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(1), "{out}");
    write(&d.path().join("p.bas"), "GOSUB work\nEND\nwork:\nPRINT \"w\"\nRETURN\n");
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(
        out.contains("p.bas:1:1: error: `GOSUB` is not available where `RETURNVALUE` is on: write a SUB and call it"),
        "{out}"
    );
}

/// "The group turns PARAMS on" (OpenSpec change `parameter-passing`): in the edition `next`, with no `$EXTENSIONS`
/// line, a SUB gets a copy of a plain argument and shares one marked `BYREF`; the IR shows the copy as a `Temp`
/// and the shared one as a `Ref`. In the edition `qb64pe` the same file fails at `BYREF`.
#[test]
fn the_next_edition_has_params() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("p.bas"),
        "DIM a AS LONG, b AS LONG\nBoth(a, BYREF b)\nPRINT a; b\n\
         SUB Both (x AS LONG, BYREF y AS LONG)\n    x = 1: y = 2\nEND SUB\n",
    );
    let (code, out) = check(d.path(), &["--edition", "next"]);
    assert_eq!(code, Some(0), "{out}");
    let o = qb64rust(d.path(), &["--edition", "next", "--dump", "ir", "p.bas"]);
    let ir = text(&o);
    assert!(ir.contains("Call BOTH [Temp(Var A:I32), Ref B:I32]"), "{ir}");
    let (code, out) = check(d.path(), &["--edition", "qb64pe"]);
    assert_eq!(code, Some(1), "{out}");
}

/// Every program of the guide, cookbook and tutorial, compiles in a project of the edition `next` (design D9 of
/// `edition-next`), with the extension `CALLPARENS` turned off: they are QB64pe programs, whose calls have no
/// parentheses, until they are rewritten for `next` (design 10 of `call-parens`; user, 2026-12-08). Each is copied
/// to a folder whose `qb64rust.toml` says so; none reads another file at compile time.
#[test]
fn guide_programs_compile_in_the_next_edition() {
    let guide = support::repo().join("tests").join("guide");
    let mut programs: Vec<_> = ["recipes", "tutorial"]
        .iter()
        .flat_map(|dir| std::fs::read_dir(guide.join(dir)).unwrap())
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "bas"))
        .collect();
    programs.sort();
    assert!(programs.len() > 30, "{programs:?}");
    let d = tempfile::tempdir().unwrap();
    let settings = "[project]\nedition = \"next\"\n[extensions]\ncallparens = false\n";
    write(&d.path().join("qb64rust.toml"), settings);
    let failed: Vec<String> = programs
        .iter()
        .filter_map(|p| {
            let name = p.file_name().unwrap().to_str().unwrap();
            std::fs::copy(p, d.path().join(name)).unwrap();
            let o = qb64rust(d.path(), &["--dump", "ir", name]);
            (!o.status.success()).then(|| format!("{name}:\n{}", text(&o)))
        })
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
    // The line that turns `CALLPARENS` off is what lets them compile: without it a call with no parentheses is
    // refused.
    write(&d.path().join("qb64rust.toml"), "[project]\nedition = \"next\"\n");
    let o = qb64rust(d.path(), &["--dump", "ir", "c08-sub.bas"]);
    assert!(!o.status.success());
    assert!(
        text(&o).contains("a call takes its arguments in parentheses"),
        "{}",
        text(&o)
    );
}

/// Every program of the guide's topic guides compiles in the edition `next` (design 7 of `guide-topics`), as the
/// step `guide-topics` builds it: `--edition next --no-settings`, calls with parentheses and all. Each is copied to
/// a folder of its own with the contents of its `.files` folder, as the runner copies them, so that the modules it
/// imports are found. A program that does not run (`.norun`, such as a sound) is compiled too.
#[test]
fn guide_topic_programs_compile_in_the_next_edition() {
    let topics = support::repo().join("tests").join("guide").join("topics");
    let Ok(entries) = std::fs::read_dir(&topics) else {
        return;
    };
    let mut programs: Vec<_> = entries
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "bas"))
        .collect();
    programs.sort();
    let failed: Vec<String> = programs
        .iter()
        .filter_map(|p| {
            let d = tempfile::tempdir().unwrap();
            let name = p.file_name().unwrap().to_str().unwrap();
            std::fs::copy(p, d.path().join(name)).unwrap();
            let files = p.with_extension("files");
            if files.is_dir() {
                copy_tree(&files, d.path());
            }
            let o = qb64rust(d.path(), &["--edition", "next", "--no-settings", "--dump", "ir", name]);
            (!o.status.success()).then(|| format!("{name}:\n{}", text(&o)))
        })
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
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

/// "What the next edition turns on", "UTF-8 strings", and "Settings go over the edition", "The next edition with
/// code page 437 strings" (OpenSpec change `utf8-input`, design D6). The lint `chr-above-127`, which only a UTF-8
/// program gets, shows which strings the program has: in a `next` project, with `--edition next` and no settings
/// file, and not with `strings = "cp437"` or `$STRINGS:CP437`.
#[test]
fn the_next_edition_has_utf8_strings() {
    let d = tempfile::tempdir().unwrap();
    let lint = "warning: `CHR$(196)`";
    let warns = |args: &[&str]| {
        let mut all = vec!["-w", "-z"];
        all.extend_from_slice(args);
        all.push("p.bas");
        let o = qb64rust(d.path(), &all);
        assert_eq!(o.status.code(), Some(0), "{}", text(&o));
        text(&o).contains(lint)
    };
    write(&d.path().join("p.bas"), "PRINT CHR$(196)\n");
    assert!(!warns(&[]));
    assert!(warns(&["--edition", "next"]));
    write(&d.path().join("qb64rust.toml"), "[project]\nedition = \"next\"\n");
    assert!(warns(&[]));
    write(
        &d.path().join("qb64rust.toml"),
        "[project]\nedition = \"next\"\nstrings = \"cp437\"\n",
    );
    assert!(!warns(&[]));
    write(&d.path().join("qb64rust.toml"), "[project]\nedition = \"next\"\n");
    write(&d.path().join("p.bas"), "$STRINGS:CP437\nPRINT CHR$(196)\n");
    assert!(!warns(&[]));
}

/// "Listing the editions": two lines, `next` first; with another argument it is a usage error.
#[test]
fn editions_list() {
    let d = tempfile::tempdir().unwrap();
    let o = qb64rust(d.path(), &["--list-editions"]);
    assert_eq!(o.status.code(), Some(0));
    let out = text(&o);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    assert!(lines[0].starts_with("next "), "{out}");
    for word in ["fix", "QB64RUST", "UTF-8 source", "UTF-8 strings", "OPTION _EXPLICIT"] {
        assert!(lines[0].contains(word), "{word}: {out}");
    }
    assert!(lines[1].starts_with("qb64pe "), "{out}");
    let o = qb64rust(d.path(), &["--list-editions", "p.bas"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(text(&o).contains("usage: qb64rust"));
    assert!(text(&qb64rust(d.path(), &["--help"])).contains("--list-editions"));
}
