//! `qb64rust --report unsupported`: what the programs of an input set still need (`studies\archive\29` §4).
//!
//! Every program goes through the front end with the error cap lifted; each message marked "not supported yet" is
//! counted over the set. The report is for choosing what comes in next; it is no test and has no expected output.
//!
//! `qb64rust --report warnings`: the lint warnings of an input set, counted by code (spec `compiler/cli`, "Warning
//! report"; design D9 of `lints`), to measure how noisy each lint is.

use crate::{FileLoader, Frontend, frontend_strict};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The programs under `inputs`: a file as given; of a folder every `.bas` file below it (any letter case), sorted,
/// each program once however often the inputs reach it.
/// A program with an `.err` file beside it is left out and counted in the second value: the old compiler rejects
/// it, so what it uses is no demand.
pub fn programs(inputs: &[PathBuf]) -> Result<(Vec<PathBuf>, usize), String> {
    let mut found = Vec::new();
    for input in inputs {
        if input.is_dir() {
            walk(input, &mut found)?;
        } else if input.is_file() {
            found.push(input.clone());
        } else {
            return Err(format!("{} is neither a file nor a folder", input.display()));
        }
    }
    found.sort();
    // A program reached under two spellings (`a\p.bas` and `.\a\p.bas`) is one program; the first spelling stays,
    // so the report names it as it was given.
    let mut seen = BTreeSet::new();
    let mut kept = Vec::new();
    for p in found {
        let key = std::path::absolute(&p).map_err(|e| format!("cannot resolve {}: {e}", p.display()))?;
        if seen.insert(key) {
            kept.push(p);
        }
    }
    let mut found = kept;
    let all = found.len();
    found.retain(|p| !p.with_extension("err").is_file());
    let rejected = all - found.len();
    Ok((found, rejected))
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    for entry in entries {
        let p = entry.map_err(|e| format!("cannot read {}: {e}", dir.display()))?.path();
        if p.is_dir() {
            walk(&p, out)?;
        } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("bas")) {
            out.push(p);
        }
    }
    Ok(())
}

/// The errors of one program: the message of each one marked "not supported yet", and how many are not marked.
pub struct Outcome {
    pub unsupported: Vec<String>,
    pub real: usize,
}

/// One program through the front end; included files as in a compile run, with `include_root` as the compiler
/// root.
fn front(path: &Path, include_root: &Path) -> Result<Frontend, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if bytes.len() > qb64rust_base::MAX_SOURCE_LEN {
        return Err(format!("{} is too large", path.display()));
    }
    let name = path.to_string_lossy().to_string();
    // A settings file that cannot be read stops the report, as it stops a build: counted without it, the program
    // would have none of the file's or the edition's extensions, and its counts would differ from a build's.
    let (project, build, _) = crate::settings::load(path, false).map_err(|e| e.to_string())?;
    let fixes = project.fixes;
    // Declared variables from the settings file or the edition, as a build (design D3 of `edition-next`).
    Ok(frontend_strict(
        qb64rust_base::Platform::host(),
        build.strict,
        &name,
        bytes,
        |file| {
            let loader = FileLoader::new(include_root, file, path);
            Box::new(
                loader
                    .with_project(&build.root, build.encoding, build.extensions)
                    .with_strings(build.strings)
                    .with_dependencies(build.dependencies.clone()),
            )
        },
        Some((path, include_root)),
        // The fixes only: the report counts every lint, whatever `[lints]` says (spec `compiler/lints`).
        fixes,
    ))
}

/// The errors of one program ([`front`]).
pub fn outcome(path: &Path, include_root: &Path) -> Result<Outcome, String> {
    let fe = front(path, include_root)?;
    let unsupported = fe
        .diagnostics
        .errors()
        .filter(|d| d.unsupported)
        .map(|d| d.message.clone())
        .collect();
    Ok(Outcome {
        unsupported,
        real: fe.diagnostics.error_count() - fe.diagnostics.unsupported_count(),
    })
}

/// One line of the table: a message, the programs it occurs in, the programs where it is the only message (and
/// no other error stands in the way: bringing it in makes them compile), and its uses over the set.
#[derive(Debug, PartialEq, Eq)]
pub struct Row {
    pub message: String,
    pub programs: usize,
    pub alone: usize,
    pub uses: usize,
}

/// The table for a set of outcomes, the most wanted first: by programs, then by programs it alone holds back, then
/// by uses, then by message.
pub fn tabulate(outcomes: &[Outcome]) -> Vec<Row> {
    let mut rows: BTreeMap<&str, Row> = BTreeMap::new();
    for o in outcomes {
        let distinct: BTreeSet<&str> = o.unsupported.iter().map(String::as_str).collect();
        for &m in &distinct {
            let row = rows.entry(m).or_insert_with(|| Row {
                message: m.to_string(),
                programs: 0,
                alone: 0,
                uses: 0,
            });
            row.programs += 1;
            if distinct.len() == 1 && o.real == 0 {
                row.alone += 1;
            }
        }
        for m in &o.unsupported {
            if let Some(row) = rows.get_mut(m.as_str()) {
                row.uses += 1;
            }
        }
    }
    let mut rows: Vec<Row> = rows.into_values().collect();
    rows.sort_by(|a, b| {
        (b.programs, b.alone, b.uses)
            .cmp(&(a.programs, a.alone, a.uses))
            .then_with(|| a.message.cmp(&b.message))
    });
    rows
}

/// The report as text: a summary line, then the table.
pub fn render(outcomes: &[Outcome], rejected: usize) -> String {
    let clean = outcomes
        .iter()
        .filter(|o| o.unsupported.is_empty() && o.real == 0)
        .count();
    let real = outcomes.iter().filter(|o| o.real > 0).count();
    let marked = outcomes.len() - clean - real;
    let n = outcomes.len();
    let mut out = format!(
        "{n} program{}: {clean} without errors, {marked} with only \"not supported yet\" errors, {real} with other \
         errors\n",
        if n == 1 { "" } else { "s" }
    );
    if rejected > 0 {
        out.push_str(&format!(
            "{rejected} left out: an .err file beside them (the old compiler rejects them)\n"
        ));
    }
    let rows = tabulate(outcomes);
    if !rows.is_empty() {
        out.push_str("programs  alone   uses  not supported yet\n");
        for r in rows {
            out.push_str(&format!(
                "{:>8} {:>6} {:>6}  {}\n",
                r.programs, r.alone, r.uses, r.message
            ));
        }
    }
    out
}

/// The whole report for `inputs`.
pub fn unsupported(inputs: &[PathBuf], include_root: &Path) -> Result<String, String> {
    let (programs, rejected) = programs(inputs)?;
    let outcomes = programs
        .iter()
        .map(|p| outcome(p, include_root))
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = render(&outcomes, rejected);
    // A program with an error that is not marked is no demand to count on: name it, so that the cause (an included
    // file not found under this compiler root, say) can be looked at.
    let other: Vec<_> = programs.iter().zip(&outcomes).filter(|(_, o)| o.real > 0).collect();
    if !other.is_empty() {
        out.push_str("with other errors:\n");
        for (p, o) in other {
            out.push_str(&format!("{:>8}  {}\n", o.real, p.display()));
        }
    }
    Ok(out)
}

/// The lint warnings of one program (spec `compiler/cli`, "Warning report"): whether it has an error (then the
/// lints did not run), and each lint warning's code with its text as `-w` prints it, in source order.
pub struct Linted {
    pub errors: bool,
    pub warnings: Vec<(&'static str, String)>,
}

/// One program's [`Linted`].
pub fn linted(path: &Path, include_root: &Path) -> Result<Linted, String> {
    let fe = front(path, include_root)?;
    let mut list: Vec<_> = fe.diagnostics.list().iter().filter(|d| d.code.is_some()).collect();
    list.sort_by_key(|d| (d.span.file.0, d.span.start));
    Ok(Linted {
        errors: fe.diagnostics.has_errors(),
        warnings: list
            .into_iter()
            .map(|d| (d.code.expect("filtered"), d.render(&fe.map)))
            .collect(),
    })
}

/// The warning report as text: a summary line, one line per lint code (the programs it occurs in, the times),
/// then every lint warning.
pub fn render_warnings(linted: &[Linted], rejected: usize) -> String {
    let n = linted.len();
    let with_errors = linted.iter().filter(|l| l.errors).count();
    let mut out = format!(
        "{n} program{}: {with_errors} with errors, which get no lint warnings\n",
        if n == 1 { "" } else { "s" }
    );
    if rejected > 0 {
        out.push_str(&format!(
            "{rejected} left out: an .err file beside them (the old compiler rejects them)\n"
        ));
    }
    out.push_str("programs  times  code\n");
    for &code in qb64rust_sema::lints::CODES {
        let programs = linted.iter().filter(|l| l.warnings.iter().any(|w| w.0 == code)).count();
        let times: usize = linted
            .iter()
            .map(|l| l.warnings.iter().filter(|w| w.0 == code).count())
            .sum();
        out.push_str(&format!("{programs:>8} {times:>6}  {code}\n"));
    }
    for l in linted {
        for (_, text) in &l.warnings {
            out.push_str(text);
            out.push('\n');
        }
    }
    out
}

/// The whole warning report for `inputs`.
pub fn warnings(inputs: &[PathBuf], include_root: &Path) -> Result<String, String> {
    let (programs, rejected) = programs(inputs)?;
    let linted = programs
        .iter()
        .map(|p| linted(p, include_root))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(render_warnings(&linted, rejected))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn o(unsupported: &[&str], real: usize) -> Outcome {
        Outcome {
            unsupported: unsupported.iter().map(|m| m.to_string()).collect(),
            real,
        }
    }

    #[test]
    fn counts_programs_alone_and_uses() {
        let outcomes = [
            o(&["`COLOR`", "`COLOR`", "`LOCATE`"], 0),
            o(&["`COLOR`", "`COLOR`", "`COLOR`"], 0),
            // The only message, but a real error stands in the way too.
            o(&["`LOCATE`"], 1),
            o(&[], 0),
        ];
        let row = |message: &str, programs, alone, uses| Row {
            message: message.to_string(),
            programs,
            alone,
            uses,
        };
        assert_eq!(tabulate(&outcomes), [row("`COLOR`", 2, 1, 5), row("`LOCATE`", 2, 0, 2)]);
        assert_eq!(
            render(&outcomes, 2),
            "4 programs: 1 without errors, 2 with only \"not supported yet\" errors, 1 with other errors\n\
             2 left out: an .err file beside them (the old compiler rejects them)\n\
             programs  alone   uses  not supported yet\n       \
             2      1      5  `COLOR`\n       \
             2      0      2  `LOCATE`\n"
        );
    }

    #[test]
    fn a_settings_file_that_cannot_be_read_stops_the_report() {
        let d = tempfile::tempdir().unwrap();
        let main = d.path().join("main.bas");
        std::fs::write(&main, "ENUM Hue\r\n    Red\r\nEND ENUM\r\nPRINT Hue.Red\r\n").unwrap();
        // The file turns `ENUM` on, and the program has no error.
        let toml = d.path().join("qb64rust.toml");
        std::fs::write(&toml, "[extensions]\r\nenum = true\r\n").unwrap();
        assert_eq!(outcome(&main, d.path()).unwrap().real, 0);
        // One bad key: the report stops, where it counted the program with `ENUM` off.
        std::fs::write(&toml, "[extensions]\r\nenum = true\r\nnonsense = true\r\n").unwrap();
        let err = outcome(&main, d.path()).err().expect("the settings error");
        assert!(err.contains("qb64rust.toml:3: unknown extension `nonsense`"), "{err}");
    }

    #[test]
    fn ties_are_ordered_by_message() {
        let outcomes = [o(&["b"], 0), o(&["a"], 0)];
        let messages: Vec<_> = tabulate(&outcomes).into_iter().map(|r| r.message).collect();
        assert_eq!(messages, ["a", "b"]);
        assert_eq!(
            render(&[o(&[], 0)], 0),
            "1 program: 1 without errors, 0 with only \"not supported yet\" errors, 0 with other errors\n"
        );
    }
}
