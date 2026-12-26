//! The extensions switch's settings file (OpenSpec change `extensions-switch-enum`; spec `compiler/extensions`):
//! which files the `[extensions]` table reaches, a file's lines over it, a bad table and `--no-settings`. Each run
//! stops at a dump or an error, so none builds.

use crate::support::{self, COMPILER_LIMIT, run};
use std::path::Path;
use std::process::{Command, Output};

/// An `ENUM` block and a use of it: it compiles only where `ENUM` is on.
const BLOCK: &str = "ENUM Hue\n    Red\n    Green\nEND ENUM\nDIM c AS Hue\nc = Hue.Green\n";

fn qb64rust(dir: &Path, args: &[&str]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_qb64rust"));
    cmd.env(support::OBJECTS_LOCK_ENV, support::objects_lock());
    run(cmd.current_dir(dir).args(args), None, COMPILER_LIMIT, "compiler")
}

#[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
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
    (o.status.code(), stdout(&o))
}

/// "A project default": `enum = true` turns `ENUM` on in a file with no `$EXTENSIONS` line; without the table the
/// block is the error that names `$EXTENSIONS:ENUM`.
#[test]
fn a_project_default() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("p.bas"), BLOCK);
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("`$EXTENSIONS:ENUM`"), "{out}");
    write(&d.path().join("qb64rust.toml"), "[extensions]\nenum = true\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(0), "{out}");
    write(&d.path().join("qb64rust.toml"), "[extensions]\nqb64rust = true\n");
    assert_eq!(check(d.path(), &[]).0, Some(0));
}

/// "A group with one feature off", in either order: `enum` is a variable.
#[test]
fn a_group_with_one_feature_off() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("p.bas"), "enum = 3: PRINT enum\n");
    for table in ["enum = false\nqb64rust = true\n", "qb64rust = true\nenum = false\n"] {
        write(&d.path().join("qb64rust.toml"), &format!("[extensions]\n{table}"));
        let (code, out) = check(d.path(), &[]);
        assert_eq!(code, Some(0), "{table}: {out}");
    }
    write(&d.path().join("qb64rust.toml"), "[extensions]\nqb64rust = true\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("`$EXTENSIONS:_ENUM`"), "{out}");
}

/// "A file outside the project's folder": a file found under the compiler root gets no default, so `enum` is a
/// variable there though the project turns `ENUM` on.
#[test]
fn a_file_outside_the_projects_folder() {
    let d = tempfile::tempdir().unwrap();
    let project = d.path().join("game");
    write(&project.join("qb64rust.toml"), "[extensions]\nenum = true\n");
    write(&project.join("p.bas"), &format!("'$INCLUDE:'lib.bm'\n{BLOCK}"));
    write(&d.path().join("root/lib.bm"), "enum = 3\n");
    let root = d.path().join("root");
    let (code, out) = check(&project, &["--include-root", root.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{out}");
}

/// "The setting is per file": a file of the project included by one that turns the feature off still gets the
/// project's default, and its own lines go over it.
#[test]
fn the_setting_is_per_file() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("qb64rust.toml"), "[extensions]\nenum = true\n");
    write(
        &d.path().join("p.bas"),
        "$EXTENSIONS:!ENUM\nenum = 3\n'$INCLUDE:'colors.bi'\n",
    );
    write(&d.path().join("colors.bi"), BLOCK);
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(0), "{out}");
}

/// "Turned off for one file": the file's line goes over the project's default.
#[test]
fn turned_off_for_one_file() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("qb64rust.toml"), "[extensions]\nenum = true\n");
    write(&d.path().join("p.bas"), "$EXTENSIONS:!ENUM\nenum = 3\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(0), "{out}");
}

/// "In a project that has the group on" and "A project default with underscores".
#[test]
fn the_underscore_spelling() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("qb64rust.toml"), "[extensions]\nqb64rust = true\n");
    write(&d.path().join("p.bas"), "$EXTENSIONS:_ENUM\nenum = 3\n");
    assert_eq!(check(d.path(), &[]).0, Some(0));
    write(&d.path().join("qb64rust.toml"), "[extensions]\nenum = \"underscore\"\n");
    write(
        &d.path().join("p.bas"),
        "enum = 3\n_ENUM Hue\n    Red\nEND _ENUM\nDIM c AS Hue\n",
    );
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(0), "{out}");
}

/// "A bad extensions table": an unknown name is an error that names the file, its line 2 and the known names, and
/// the program is not compiled.
#[test]
fn a_bad_extensions_table() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("qb64rust.toml"), "[extensions]\nenums = true\n");
    write(&d.path().join("p.bas"), "PRINT 1\n");
    let (code, out) = check(d.path(), &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(
        out.contains(
            "qb64rust.toml:2: unknown extension `enums`; the extensions are `enum`, `modules`, `collections`, `callparens`, `diminit`, `opassign`, `interpolation`, `returnvalue`, `params`, `reftypes`, `trycatch`, `qb64rust`"
        ),
        "{out}"
    );
}

/// "The table is not read": with `--no-settings` the table is not read, and a file's own lines still count.
#[test]
fn no_settings_file_wanted() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("qb64rust.toml"), "[extensions]\nenum = true\n");
    write(&d.path().join("p.bas"), "enum = 3\n");
    let (code, out) = check(d.path(), &["--no-settings"]);
    assert_eq!(code, Some(0), "{out}");
    write(&d.path().join("p.bas"), &format!("$EXTENSIONS:ENUM\n{BLOCK}"));
    let (code, out) = check(d.path(), &["--no-settings"]);
    assert_eq!(code, Some(0), "{out}");
}
