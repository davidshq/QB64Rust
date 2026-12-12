//! What a program's strings hold (OpenSpec change `utf8-strings`; spec `language/unicode-strings` and the
//! `compiler/source-encoding` delta): the `strings` key of `[project]`, the main file's `$STRINGS` line over it,
//! `--no-settings`, the `next` edition, and which files of a UTF-8 program are UTF-8. Each run stops at the IR dump
//! or an error, so none builds; the IR shows each string constant's bytes.

use crate::support::{self, COMPILER_LIMIT, run};
use std::path::Path;
use std::process::{Command, Output};

/// `é` as the IR writes its UTF-8 bytes, and as its code page 437 byte.
const E_UTF8: &str = r#"Const "\xC3\xA9""#;
const E_CP437: &str = r#"Const "\x82""#;

fn qb64rust(dir: &Path, args: &[&str]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_qb64rust"));
    cmd.env(support::OBJECTS_LOCK_ENV, support::objects_lock());
    run(cmd.current_dir(dir).args(args), None, COMPILER_LIMIT, "compiler")
}

#[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}

fn write(path: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

/// The exit status and output of `--dump ir` with `args`, run in `dir`.
fn ir(dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    let mut all = vec!["--dump", "ir"];
    all.extend_from_slice(args);
    let o = qb64rust(dir, &all);
    (o.status.code(), stdout(&o))
}

/// "The project's key", "The main file's line wins", "No settings file wanted", "The next edition" and "The next
/// edition with code page 437 strings" of spec `language/unicode-strings` (as OpenSpec change `utf8-input` changes it). The file is declared UTF-8, so that only the program's strings decide.
#[test]
fn the_key_the_line_and_the_edition() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("p.bas"),
        "'$ENCODING:UTF8\nPRINT LEN(\"é\")\n".as_bytes(),
    );
    let (code, out) = ir(d.path(), &["p.bas"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains(E_CP437), "nothing chosen: {out}");

    write(&d.path().join("qb64rust.toml"), b"[project]\nstrings = \"utf-8\"\n");
    let (code, out) = ir(d.path(), &["p.bas"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains(E_UTF8), "the project's key: {out}");

    let (_, out) = ir(d.path(), &["--no-settings", "p.bas"]);
    assert!(out.contains(E_CP437), "no settings file wanted: {out}");

    write(
        &d.path().join("q.bas"),
        "$STRINGS:CP437\n'$ENCODING:UTF8\nPRINT \"é\"\n".as_bytes(),
    );
    let (code, out) = ir(d.path(), &["q.bas"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains(E_CP437), "the main file's line wins: {out}");

    write(&d.path().join("qb64rust.toml"), b"[project]\nedition = \"next\"\n");
    let (code, out) = ir(d.path(), &["p.bas"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains(E_UTF8), "the next edition: {out}");

    write(
        &d.path().join("qb64rust.toml"),
        b"[project]\nedition = \"next\"\nstrings = \"cp437\"\n",
    );
    let (code, out) = ir(d.path(), &["p.bas"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains(E_CP437),
        "the next edition with code page 437 strings: {out}"
    );
}

/// "A bad value" of spec `language/unicode-strings`: the file, the line and both values.
#[test]
fn a_bad_strings_value() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("p.bas"), b"PRINT 1\n");
    write(&d.path().join("qb64rust.toml"), b"[project]\nstrings = \"utf8\"\n");
    let (code, out) = ir(d.path(), &["p.bas"]);
    assert_ne!(code, Some(0), "{out}");
    assert!(out.contains("qb64rust.toml:2:"), "{out}");
    assert!(out.contains(r#""utf-8""#) && out.contains(r#""cp437""#), "{out}");
}

/// The three scenarios "A UTF-8 program …" of the `compiler/source-encoding` delta, "A file's encoding", and "A code
/// page 437 file in a UTF-8 program" of "A UTF-8 file must be valid".
#[test]
fn which_files_of_a_utf8_program_are_utf8() {
    let d = tempfile::tempdir().unwrap();
    let app = d.path().join("app");
    // No settings file: the main file declares nothing and is UTF-8; a file outside its folder is code page 437.
    write(
        &app.join("main.bas"),
        "$STRINGS:UTF8\n'$INCLUDE:'../lib/box.bi'\nPRINT LEN(\"日\")\n".as_bytes(),
    );
    write(&d.path().join("lib/box.bi"), b"PRINT \"\xC4\"\n");
    let (code, out) = ir(&app, &["main.bas"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains(r#"Const "\xE6\x97\xA5""#), "the main file is UTF-8: {out}");
    assert!(
        out.contains(r#"Const "\xE2\x94\x80""#),
        "box.bi is code page 437, converted: {out}"
    );

    // A code page 437 file in the main file's folder that declares nothing is UTF-8, and not valid.
    write(&app.join("old.bi"), b"PRINT \"\xC4\"\n");
    write(&app.join("main2.bas"), b"$STRINGS:UTF8\n'$INCLUDE:'old.bi'\n");
    let (code, out) = ir(&app, &["main2.bas"]);
    assert_ne!(code, Some(0), "{out}");
    assert!(out.contains("0xC4"), "{out}");
    assert!(
        out.contains("UTF-8 strings") && out.contains("'$ENCODING:CP437"),
        "{out}"
    );

    // A settings file that keeps the old encoding.
    write(
        &app.join("qb64rust.toml"),
        b"[project]\nstrings = \"utf-8\"\nencoding = \"cp437\"\n",
    );
    write(&app.join("main3.bas"), b"PRINT \"\xC4\"\n");
    let (code, out) = ir(&app, &["main3.bas"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains(r#"Const "\xE2\x94\x80""#),
        "the project's files are code page 437: {out}"
    );
}

/// "A Japanese character" of the `compiler/source-encoding` delta: in a code page 437 program the message names
/// the character, its code point and `$STRINGS:UTF8`.
#[test]
fn a_character_outside_code_page_437_names_the_line() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("p.bas"),
        "'$ENCODING:UTF8\nREM\nPRINT \"日本\"\n".as_bytes(),
    );
    let (code, out) = ir(d.path(), &["p.bas"]);
    assert_ne!(code, Some(0), "{out}");
    assert!(out.contains("p.bas:3:8:"), "{out}");
    assert!(
        out.contains("日") && out.contains("U+65E5") && out.contains("$STRINGS:UTF8"),
        "{out}"
    );
}
