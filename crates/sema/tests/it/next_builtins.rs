//! The built-ins of the edition `next` (OpenSpec change `next-numbers`, design D6), each as a list that a review reads: the
//! type that every function gives, and which slots of 32 bits take a color.

use qb64rust_base::{Diagnostic, Severity, SourceMap};
use qb64rust_builtins::BuiltinId;
use qb64rust_sema::builtins::{Slot, StmtSlot, slots, statements, stmt_slots, supported, takes_color};
use qb64rust_sema::{PrintItem, StmtKind, Ty, check};
use qb64rust_syntax::{NoLoader, parse_settled};
use std::collections::BTreeSet;
use std::fmt::Write;

/// The type of `call` in the edition `next`, or the check's first error.
fn type_of(call: &str) -> Result<Ty, String> {
    let text = format!(
        "$CONSOLE:ONLY\nDIM s AS STRING, n AS LONG, u AS _UNSIGNED LONG, q AS _INTEGER64, v AS _UNSIGNED _INTEGER64\n\
         DIM sg AS SINGLE, d AS DOUBLE, f AS _FLOAT, m AS _MEM, a(2) AS LONG\nPRINT {call}\n"
    );
    let mut map = SourceMap::new();
    let file = map.add("t.bas", text.into_bytes());
    let mut parsed = parse_settled(&mut map, file, &mut NoLoader);
    parsed.next_forms = true;
    let (p, diags) = check(&map, &parsed);
    let failed = |d: &&Diagnostic| d.severity == Severity::Error;
    if let Some(d) = parsed.diagnostics().list().iter().chain(diags.list()).find(failed) {
        return Err(d.message.clone());
    }
    for s in &p.stmts {
        if let StmtKind::Print { items, .. } = &s.kind {
            return match &items[0] {
                PrintItem::Num(e) | PrintItem::Str(e) => {
                    assert_eq!(e.ty.held_value(), e.qb.held_value(), "{call} has two types");
                    Ok(e.ty)
                }
                PrintItem::Zone => panic!("a zone first"),
            };
        }
    }
    panic!("no PRINT in {call}");
}

/// The calls whose arguments the slots do not say: a place, a type or a string.
const BY_HAND: &[(&str, &str)] = &[
    ("LBOUND", "LBOUND(a)"),
    ("UBOUND", "UBOUND(a)"),
    ("SADD", "SADD(s)"),
    ("_MEMEXISTS", "_MEMEXISTS(m)"),
    ("_MEMGET", "_MEMGET(m, m.OFFSET, LONG)"),
    ("_OFFSET", "_OFFSET(n)"),
    ("CVI", "CVI(s)"),
    ("CVL", "CVL(s)"),
    ("CVS", "CVS(s)"),
    ("CVD", "CVD(s)"),
    ("_CV", "_CV(_FLOAT, s)"),
    ("_CAST", "_CAST(_UNSIGNED LONG, d)"),
];

/// Every supported function that gives a number, with the type it gives. One that takes any number has a column for each
/// type of the argument: `LONG`, `_UNSIGNED _INTEGER64`, `SINGLE`, `DOUBLE` and `_FLOAT`.
#[test]
fn the_type_of_every_function() {
    let mut out = String::new();
    for f in supported().filter(|f| !f.name.ends_with('$')) {
        let given = slots(f);
        let any = |s: Slot| matches!(s, Slot::Float | Slot::Double | Slot::AnyNumeric);
        let call = |number: &str| {
            if let Some((_, call)) = BY_HAND.iter().find(|(name, _)| *name == f.name) {
                return call.to_string();
            }
            let needed = given.iter().filter(|(_, optional)| !optional);
            let args: Vec<&str> = needed
                .map(|&(slot, _)| {
                    if any(slot) {
                        number
                    } else if slot == Slot::Str {
                        "s"
                    } else {
                        "n"
                    }
                })
                .collect();
            if args.is_empty() {
                f.name.to_string()
            } else {
                format!("{}({})", f.name, args.join(", "))
            }
        };
        let shown = |call: &str| type_of(call).map_or_else(|e| format!("error: {e}"), |t| t.qb_name().to_string());
        if call("x").contains('x') {
            let types: Vec<String> = ["n", "v", "sg", "d", "f"].map(|x| shown(&call(x))).into();
            writeln!(out, "{}: {}", call("x"), types.join(", ")).unwrap();
        } else {
            writeln!(out, "{}: {}", call(""), shown(&call(""))).unwrap();
        }
    }
    // The type of the value shifted: any signed type, or an unsigned one.
    for call in [
        "_SHL(1, n)",
        "_SHL(v, n)",
        "_SHR(u, n)",
        "POINT(n, n)",
        "VAL(s, LONG)",
        "VAL(s, _FLOAT)",
        "ABS(u)",
    ] {
        writeln!(out, "{call}: {}", type_of(call).unwrap().qb_name()).unwrap();
    }
    insta::assert_snapshot!(out);
}

/// The names of the arguments in a syntax line of the table: `x!, y!` of `PSET (x!, y!)[, color&]`.
fn names(syntax: &str) -> Vec<String> {
    let parts = syntax.split(|c: char| !(c.is_ascii_alphanumeric() || "_%&!#$~".contains(c)));
    (parts
        .filter(|w| w.starts_with(|c: char| c.is_ascii_lowercase()))
        .map(str::to_string))
    .collect()
}

/// The slots whose names do not say it: two colors, and the number that asks `SCREEN` for a color.
const NAMED_OTHERWISE: &[(&str, &str)] = &[
    ("func__guiColorChooserDialog", "defaultRGB&"),
    ("qbg_sub_view", "border"),
    ("func_screen", "colorflag%"),
];

/// Every slot of 32 bits with whether it takes a color, beside the syntax line of the table. Where that line names each
/// argument, a slot takes a color exactly when its name says so, but for [`NAMED_OTHERWISE`].
#[test]
fn the_slots_that_take_a_color() {
    let table: serde_json::Value =
        serde_json::from_str(include_str!("../../../../tools/builtins/builtins.json")).unwrap();
    let syntax = |id: BuiltinId| -> String {
        let b = id.get();
        let entries = table["entries"].as_array().unwrap();
        let same = |e: &&serde_json::Value| e["callname"] == b.callname && e["name"] == b.name;
        let lines = entries.iter().filter(same).filter_map(|e| e["hr_syntax"].as_str());
        lines
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join(" | ")
    };
    let functions = supported().map(|f| (f.id, slots(f).into_iter().map(|(s, _)| s).collect::<Vec<_>>()));
    let statements = statements().into_iter().map(|s| {
        let args = stmt_slots(s.id).into_iter().filter_map(|s| match s {
            StmtSlot::Arg { slot, .. } => Some(slot),
            StmtSlot::Choice { .. } => None,
        });
        (s.id, args.collect())
    });
    let mut out = String::new();
    let mut wrong = String::new();
    for (id, slots) in functions.chain(statements) {
        let line = syntax(id);
        let names = names(&line);
        let mut listed = Vec::new();
        for (k, &slot) in slots.iter().enumerate() {
            if !matches!(slot, Slot::Long | Slot::ULong | Slot::ColorOrTile) {
                continue;
            }
            let color = takes_color(id, k) || slot == Slot::ColorOrTile;
            let name = if names.len() == slots.len() {
                names[k].as_str()
            } else {
                "?"
            };
            listed.push(format!("{k} {name}{}", if color { " COLOR" } else { "" }));
            let says =
                name.to_ascii_lowercase().contains("color") != NAMED_OTHERWISE.contains(&(id.get().callname, name));
            if name != "?" && says != color {
                writeln!(wrong, "{} {k} {name}: {line}", id.get().callname).unwrap();
            }
        }
        if !listed.is_empty() {
            writeln!(out, "{}: {}\n    {line}", id.get().callname, listed.join(", ")).unwrap();
        }
    }
    insta::assert_snapshot!(out);
    assert_eq!(wrong, "");
}
