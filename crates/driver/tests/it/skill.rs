//! The Agent Skill `skills\qb64rust\SKILL.md`, which teaches a coding agent this compiler's language: what it shows
//! must stay true. Each `basic` block is a whole program of the edition `next` that compiles, and
//! each old form it warns against is still an error there.

use crate::support::{qb64rust, repo};

/// The skill's text, with CR LF read as LF.
#[expect(clippy::disallowed_methods, reason = "the skill is UTF-8 text, not BASIC source")]
fn skill() -> String {
    std::fs::read_to_string(repo().join("skills/qb64rust/SKILL.md"))
        .unwrap()
        .replace("\r\n", "\n")
}

/// `qb64rust --check` of `source` in the edition `next`, in a folder of its own.
#[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
fn check(source: &str) -> (bool, String) {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("p.bas"), source).unwrap();
    let o = qb64rust(folder.path(), &["--check", "--edition", "next", "p.bas"]);
    (o.status.success(), String::from_utf8_lossy(&o.stdout).into_owned())
}

#[test]
fn the_skills_programs_compile() {
    let text = skill();
    let blocks: Vec<&str> = text
        .split("```basic\n")
        .skip(1)
        .map(|rest| rest.split("```").next().unwrap())
        .collect();
    assert!(blocks.len() >= 5, "{} blocks", blocks.len());
    for block in blocks {
        let (ok, out) = check(block);
        assert!(ok && out.is_empty(), "{block}\n{out}");
    }
}

/// Each row of the skill's table of old forms, by the text it starts with, and a program that holds the form.
#[test]
fn the_skills_old_forms_are_errors() {
    let rows = [
        ("`x = 5` with no `DIM`", "x = 5\n"),
        ("`DIM a, b AS LONG`", "DIM a, b AS LONG\n"),
        (
            "`Show 3, 4` for a SUB",
            "Show 3, 4\nSUB Show (a AS LONG, b AS LONG)\nPRINT a; b\nEND SUB\n",
        ),
        (
            "`FUNCTION Half (x AS LONG)`",
            "PRINT Half(4)\nFUNCTION Half (x AS LONG)\nRETURN x \\ 2\nEND FUNCTION\n",
        ),
        (
            "`DECLARE SUB Show (n AS LONG)`",
            "DECLARE SUB Show (n AS LONG)\nShow(1)\nSUB Show (n AS LONG)\nPRINT n\nEND SUB\n",
        ),
        ("`ON ERROR GOTO`", "ON ERROR GOTO failed\nSYSTEM\nfailed:\nSYSTEM\n"),
        ("`GOSUB`", "GOSUB part\nSYSTEM\npart:\nRETURN\n"),
        ("`DEFINT A-Z`", "DEFINT A-Z\n"),
        (
            "`n = a / b` with `n` a LONG",
            "DIM a AS LONG = 6, b AS LONG = 4, n AS LONG\nn = a / b\nPRINT n\n",
        ),
        (
            "`c = _RGB32(255, 0, 0)` with `c` a LONG",
            "DIM c AS LONG\nc = _RGB32(255, 0, 0)\nPRINT c\n",
        ),
        (
            "A `DIM` in a loop or an `IF`",
            "IF TIMER > 1 THEN\nDIM n AS LONG\nn = 1\nEND IF\nPRINT n\n",
        ),
    ];
    let text = skill();
    let table: Vec<&str> = text
        .lines()
        .skip_while(|l| !l.starts_with("| Do not write"))
        .skip(2)
        .take_while(|l| l.starts_with('|'))
        .collect();
    assert_eq!(
        table.len(),
        rows.len(),
        "a row without a program here, or the other way round"
    );
    for (line, (form, source)) in table.iter().zip(rows) {
        assert!(line.starts_with(&format!("| {form}")), "{line}");
        let (ok, out) = check(source);
        assert!(!ok && !out.contains("not supported yet"), "{form}\n{out}");
    }
}
