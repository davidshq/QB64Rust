//! Lint warnings (spec `compiler/lints`, OpenSpec change `lints`): code that compiles but is probably a mistake.
//!
//! They run once, on the finished program, and only when the program has no error (design D1). Our own lints are
//! given only for places in the file being compiled, not in its included files (design D3). Each warning carries
//! its lint's code (design D2).

use crate::consteval::Value;
use crate::{
    AbsArg, Arg, BinOp, CaseItem, ConvKind, Event, Expr, ExprKind, Handler, InputSource, KeyForm, LabelId, LoopKind,
    MemValue, Place, PrintItem, PrintTo, ProcId, ProcKind, Program, RunTarget, Stmt, StmtArg, StmtKind, Storage,
    SymbolKind, TestAt, Ty, UnOp, UsingValue, VarId,
};
use qb64rust_base::{Diagnostic, Diagnostics, FileId, SourceMap, Span, show_bytes, to_u32};
use qb64rust_builtins::collections::{Owner, find_op};
use qb64rust_syntax::ast;
use qb64rust_syntax::tree::Node;
use qb64rust_syntax::{ParsedProgram, SyntaxKind};
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};

/// A variable that no declaration made, named once in the whole program.
pub const USED_ONCE: &str = "used-once";
/// A SUB or FUNCTION that nothing calls.
pub const UNUSED_PROCEDURE: &str = "unused-procedure";
/// A named label that nothing names.
pub const UNUSED_LABEL: &str = "unused-label";
/// A `DIM` or `REDIM` in a procedure that hides a main-module `DIM SHARED` variable.
pub const HIDES_SHARED: &str = "hides-shared";
/// Statements after one that always leaves its statement list.
pub const UNREACHABLE: &str = "unreachable";
/// A file that declares no encoding, is UTF-8, and holds a byte above 127 in a string (OpenSpec change
/// `utf8-source`, design D7).
pub const UNDECLARED_UTF8: &str = "undeclared-utf8";
/// A BASIC PDS 7.1 function called with no argument, which QB64 reads as a variable that is never set.
pub const PDS_FUNCTION: &str = "pds-function";
/// A local variable of a SUB or FUNCTION that is read but never set.
pub const NEVER_SET: &str = "never-set";
/// A SINGLE variable set to a fraction that a SINGLE cannot hold exactly, in a product stored into an integer.
pub const SINGLE_FRACTION: &str = "single-fraction";
/// `DATE$ =` or `TIME$ =`, which QB 4.5 used to set the computer's clock and which QB64 builds to do nothing.
pub const SETS_CLOCK: &str = "sets-clock";
/// `CHR$` of a constant from 128 to 255 in a program whose strings are UTF-8, where that byte is no character by
/// itself (OpenSpec change `utf8-strings`, design D7).
pub const CHR_ABOVE_127: &str = "chr-above-127";
/// An `IMPORT` that names no file and finds a file of the user's with the name of a standard module (OpenSpec
/// change `utf8-strings`, design D6).
pub const HIDES_STANDARD_MODULE: &str = "hides-standard-module";
/// A `GOSUB` routine that can leave its SUB or FUNCTION without a `RETURN`.
pub const GOSUB_NO_RETURN: &str = "gosub-no-return";
/// A chain of `^` without parentheses in the edition `next`, where BASIC groups from the left (OpenSpec change
/// `next-numbers`).
pub const POWER_CHAIN: &str = "power-chain";
/// `=` or `<>` on a fraction that the program computes, in the edition `next`.
pub const COMPUTED_EQUALITY: &str = "computed-equality";

/// QB64pe's "Unused variable" (design D11).
pub const UNUSED_VARIABLE: &str = "unused-variable";
/// QB64pe's "Empty SELECT CASE block".
pub const EMPTY_SELECT: &str = "empty-select";
/// QB64pe's "Duplicate constant definition".
pub const DUPLICATE_CONST: &str = "duplicate-const";
/// QB64pe's "Feature incompatible with $DEBUG mode".
pub const DEBUG_INCOMPATIBLE: &str = "debug-incompatible";

/// Every lint code, in the order `--report warnings` lists them: ours, then QB64pe's.
pub const CODES: &[&str] = &[
    USED_ONCE,
    UNUSED_PROCEDURE,
    UNUSED_LABEL,
    HIDES_SHARED,
    UNREACHABLE,
    UNDECLARED_UTF8,
    PDS_FUNCTION,
    NEVER_SET,
    SINGLE_FRACTION,
    SETS_CLOCK,
    CHR_ABOVE_127,
    HIDES_STANDARD_MODULE,
    GOSUB_NO_RETURN,
    POWER_CHAIN,
    COMPUTED_EQUALITY,
    UNUSED_VARIABLE,
    EMPTY_SELECT,
    DUPLICATE_CONST,
    DEBUG_INCOMPATIBLE,
];

/// Gives the lint warnings of `prog`, whose main file is `main`, into `diags`. `parsed` is the program as parsed,
/// for the words of its skipped `$IF` branches ([`inactive_words`]).
pub(crate) fn run(prog: &Program, parsed: &ParsedProgram, map: &SourceMap, main: FileId, diags: &mut Diagnostics) {
    let inactive = inactive_words(parsed, map);
    let mut ours: Vec<Lint> = Vec::new();
    let set = set_vars(prog);
    let (pds, pds_vars) = pds_functions(prog, map, &set);
    used_once(prog, map, &inactive, &pds_vars, &mut ours);
    unused_procedures(prog, map, main, &inactive, &mut ours);
    let mut labels = Vec::new();
    unused_labels(prog, map, &inactive, &mut labels);
    // An error in the edition `next`, in every file of the program.
    if parsed.used_labels {
        for (span, _, msg) in labels {
            diags.push(Diagnostic::error(
                span,
                format!("{msg}; the edition `next` takes no unused label"),
            ));
        }
    } else {
        ours.extend(labels);
    }
    hides_shared(prog, map, &mut ours);
    unreachable(prog, map, main, &mut ours);
    // The main-file filter (design D3).
    for (span, code, msg) in ours.drain(..) {
        if span.file == main {
            diags.push(Diagnostic::lint(span, code, msg));
        }
    }
    // For every file of the program (spec `compiler/lints`, "Only the file being compiled").
    for (span, code, msg) in undeclared_utf8(parsed, map) {
        diags.push(Diagnostic::lint(span, code, msg));
    }
    for (span, code, msg) in pds {
        diags.push(Diagnostic::lint(span, code, msg));
    }
    // A module's `IMPORT` finds the user's file as the main file's does.
    let mut hidden = Vec::new();
    hides_standard_module(parsed, map, &mut hidden);
    for (span, code, msg) in hidden {
        diags.push(Diagnostic::lint(span, code, msg));
    }
    // Both point at a value the program likely did not mean, wherever it stands: a game's own code may be all in
    // included files.
    let mut likely_bugs = never_set(prog, map, &inactive, &pds_vars, &set);
    likely_bugs.extend(single_fractions(prog, map));
    likely_bugs.extend(sets_clock(prog));
    likely_bugs.extend(chr_above_127(prog));
    likely_bugs.extend(gosub_no_return(prog, map));
    if parsed.next_forms {
        let own = |tree: &&qb64rust_syntax::Tree| !parsed.is_auto_tree(tree.id);
        let files: HashSet<FileId> = parsed.trees.iter().filter(own).map(|t| t.file).collect();
        for tree in parsed.trees.iter().filter(own) {
            power_chains(tree.root(), map, &mut likely_bugs);
        }
        likely_bugs.extend(computed_equalities(prog, map, &files));
    }
    for (span, code, msg) in likely_bugs {
        diags.push(Diagnostic::lint(span, code, msg));
    }
    // QB64pe's warnings, wherever QB64pe gives them, included files too.
    let mut theirs = unused_variables(prog, map);
    theirs.extend(prog.qb64pe_warnings.iter().cloned());
    for (span, code, msg) in theirs {
        diags.push(Diagnostic::lint(span, code, msg));
    }
}

/// `undeclared-utf8` (spec `compiler/lints`, "UTF-8 text in a file that declares nothing"; design D7 of
/// `utf8-source`): one warning for each file that has no `'$ENCODING` line and no settings file's `encoding`,
/// whose bytes are all UTF-8, at its first string literal or `DATA` text that holds a byte above 127. It names
/// how many characters the first such character is in the program, which reads it as code page 437.
fn undeclared_utf8(parsed: &ParsedProgram, map: &SourceMap) -> Vec<Lint> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for tree in &parsed.trees {
        let file = tree.file;
        let declared = qb64rust_syntax::encoding::file_encoding(map, file, tree.encoding).by;
        if !seen.insert(file) || declared != qb64rust_syntax::encoding::DeclaredBy::Nothing {
            continue;
        }
        let bytes = &map.file(file).bytes;
        if bytes.is_ascii() || qb64rust_base::cp437::first_bad_utf8(bytes).is_some() {
            continue;
        }
        let first = tree.root().tokens().into_iter().find_map(|t| {
            if !matches!(t.kind, SyntaxKind::StringLit | SyntaxKind::DataText) {
                return None;
            }
            let text = map.text(t.span);
            let i = text.iter().position(|&b| b > 127)?;
            let (ch, len) = qb64rust_base::cp437::next_char(&text[i..])?;
            Some((t.span, ch, len))
        });
        let Some((span, ch, len)) = first else {
            continue;
        };
        out.push((
            span,
            UNDECLARED_UTF8,
            format!(
                "this file looks like UTF-8 but is read as code page 437, so `{ch}` is {len} characters in the \
                 program: declare it with a line `'$ENCODING:UTF8` or with `encoding = \"utf-8\"` under \
                 `[project]` in `qb64rust.toml`"
            ),
        ));
    }
    out
}

/// `hides-standard-module` (spec `compiler/lints`, "A file that hides a standard module"; design D6 of
/// `utf8-strings`): each `IMPORT` with no file named whose module has a standard module's name and was found in a
/// file of the user's, at the module's name. A bare line (`IMPORT Count FROM Text`) of a file whose whole line
/// names the file (`IMPORT Text FROM "lib/text.bas"`) names a file too. A module from a dependency gets none.
fn hides_standard_module(parsed: &ParsedProgram, map: &SourceMap, out: &mut Vec<Lint>) {
    use qb64rust_syntax::ast::ImportStmt;
    for tree in &parsed.trees {
        let lines: Vec<(Node<'_>, ImportStmt<'_>)> = (tree.root().child_nodes())
            .filter_map(|n| ImportStmt::cast(n).map(|s| (n, s)))
            .collect();
        let named_file: HashSet<String> = (lines.iter())
            .filter(|(_, s)| s.path().is_some())
            .filter_map(|(_, s)| s.module())
            .map(|m| written(map, m.span).to_ascii_uppercase())
            .collect();
        let mut seen = HashSet::new();
        for (node, stmt) in &lines {
            let Some(module) = stmt.module() else { continue };
            let name = written(map, module.span);
            let Some(standard) = qb64rust_syntax::modules::standard_module(&name) else {
                continue;
            };
            if stmt.path().is_some() || named_file.contains(&name.to_ascii_uppercase()) {
                continue;
            }
            let Some(&index) = parsed.imports.get(&node.key()) else {
                continue;
            };
            // A module found in one of the project's dependencies is a version the project chose (design D7 of
            // `project-dependencies`).
            if parsed.modules[index].from_dependency {
                continue;
            }
            let found = &map.file(parsed.modules[index].file).name;
            if found == standard.file || !seen.insert(name.to_ascii_uppercase()) {
                continue;
            }
            let msg = format!(
                "`{name}` is the file `{found}`, so the standard module `{}` is not used: name the file with \
                 `FROM` to say it is meant",
                standard.name
            );
            out.push((module.span, HIDES_STANDARD_MODULE, msg));
        }
    }
}

/// The BASIC PDS 7.1 functions that a program can call with no argument, as written. PDS 7.1 reads each bare
/// name as its function (`verification\qb45\q45_pds_bare_functions`). QB64pe has none of them, and builds each
/// bare name as a variable with no message (`verification\v75_b1_pds_bare_functions`).
const PDS_FUNCTIONS: &[&str] = &["CURDIR$", "DIR$", "STACK", "SAVEPOINT"];

/// The [`PDS_FUNCTIONS`] name at `span`, if it is one: the name as written, in any letter case.
fn pds_function(map: &SourceMap, span: Span) -> Option<&'static str> {
    let name = written(map, span).to_ascii_uppercase();
    PDS_FUNCTIONS.iter().copied().find(|n| *n == name)
}

/// The value a variable of type `ty` holds when nothing sets it, as the warning writes it: none for a fixed-length
/// string or a user type, which an implicit variable never is.
fn never_set_value(ty: Ty) -> Option<&'static str> {
    match ty {
        Ty::Str => Some("\"\""),
        Ty::FixedStr(_) | Ty::User(_) | Ty::Enum(_) | crate::collection_types!() | crate::ref_types!() => None,
        Ty::I8
        | Ty::U8
        | Ty::I16
        | Ty::U16
        | Ty::I32
        | Ty::U32
        | Ty::I64
        | Ty::U64
        | Ty::Off
        | Ty::UOff
        | Ty::Bit { .. }
        | Ty::F32
        | Ty::F64
        | Ty::F80 => Some("0"),
    }
}

/// The variables a statement of the program may set: the place of an assignment, a whole-record copy, `FOR`,
/// `INPUT`, `READ`, `LSET`, `FIELD` or `_MEMGET`, a place a built-in statement stores into or exchanges (`SWAP`,
/// `MID$`), the variable of a file's `GET`, and a variable passed by reference to a SUB or FUNCTION that sets its
/// parameter, or to a `DECLARE LIBRARY` routine, which cannot be looked into. A parameter passed on is followed. A
/// variable whose memory the program takes (`VARPTR`, `_MEM`, `_OFFSET`, `CALL ABSOLUTE`) may be written through it,
/// so it counts as set.
fn set_vars(prog: &Program) -> HashSet<VarId> {
    let mut set = HashSet::new();
    // A variable passed by reference to a SUB or FUNCTION, and the parameter it is passed as.
    let mut passed: Vec<(VarId, VarId)> = Vec::new();
    let mut by_ref = |proc: ProcId, args: &[Arg], set: &mut HashSet<VarId>| {
        let p = prog.proc(proc);
        if p.external.is_some() {
            set.extend(args.iter().filter_map(Arg::root));
        } else {
            passed.extend(args.iter().zip(&p.params).filter_map(|(a, &q)| Some((a.root()?, q))));
        }
    };
    each_expr(prog, &mut |e| {
        if let ExprKind::CallProc { proc, args } = &e.kind {
            by_ref(*proc, args, &mut set);
        } else if let ExprKind::Address { of, .. } = &e.kind {
            set.extend(of.root());
        } else if let ExprKind::MemOf { of, .. } | ExprKind::AddressOf(of) = &e.kind {
            set.extend(of.root());
        }
    });
    each_list(prog, &mut |list| {
        for s in list {
            if let StmtKind::Assign { place, .. }
            | StmtKind::AssignPinned { place, .. }
            | StmtKind::CopyWhole { to: place, .. }
            | StmtKind::For { var: place, .. }
            | StmtKind::Lset { target: place, .. } = &s.kind
            {
                set.extend(place.root());
            } else if let StmtKind::Input { targets, .. } | StmtKind::Read(targets) = &s.kind {
                set.extend(targets.iter().filter_map(Place::root));
            } else if let StmtKind::Field { parts, .. } = &s.kind {
                set.extend(parts.iter().filter_map(|(p, _)| p.root()));
            } else if let StmtKind::MemGet { target, .. } = &s.kind {
                set.extend(target.root());
            } else if let StmtKind::Call { proc, args } = &s.kind {
                by_ref(*proc, args, &mut set);
            } else if let StmtKind::Builtin { id, args } = &s.kind {
                // `PUT` takes its variable's bytes as `GET` does, but only reads them.
                let get = id.get().name.eq_ignore_ascii_case("GET");
                for a in args {
                    if let StmtArg::Place(p) = a {
                        set.extend(p.root());
                    } else if let StmtArg::Bytes(p) = a
                        && get
                    {
                        set.extend(p.root());
                    }
                }
            }
        }
    });
    // Each round adds the variables passed as a parameter that is set; the set only grows, so this ends.
    loop {
        let before = set.len();
        for &(var, param) in &passed {
            if set.contains(&param) {
                set.insert(var);
            }
        }
        if set.len() == before {
            return set;
        }
    }
}

/// `pds-function` (spec `compiler/lints`, "A BASIC PDS 7.1 function read as a variable"): each name of a scalar
/// variable that no declaration made, that no statement sets ([`set_vars`]), and that is written as one of
/// [`PDS_FUNCTIONS`]. A program ported from PDS that calls `CURDIR$` builds without it, so the warning goes at
/// every use, in every file: each is a call to replace. A variable the program sets is its own. Also gives the
/// variables reported, which get no `used-once`.
fn pds_functions(prog: &Program, map: &SourceMap, set: &HashSet<VarId>) -> (Vec<Lint>, HashSet<VarId>) {
    let mut out = Vec::new();
    let mut reported = HashSet::new();
    for (_, s) in prog.symbols.iter() {
        let SymbolKind::Var(v) = s.kind else { continue };
        let var = prog.var(v);
        if !var.implicit || var.is_array() {
            continue;
        }
        let Some(name) = pds_function(map, s.def) else {
            continue;
        };
        if set.contains(&v) {
            continue;
        }
        let msg = match never_set_value(var.ty) {
            Some(value) => format!(
                "`{name}` is a BASIC PDS 7.1 function that QB64 does not have: here it is a variable that is never \
                 set, so it is always {value}"
            ),
            None => format!(
                "`{name}` is a BASIC PDS 7.1 function that QB64 does not have: here it is a variable that is never \
                 set"
            ),
        };
        for &at in std::iter::once(&s.def).chain(&s.refs) {
            out.push((at, PDS_FUNCTION, msg.clone()));
        }
        reported.insert(v);
    }
    out.sort_by_key(|(at, _, _)| (at.file, at.start));
    (out, reported)
}

/// `sets-clock` (spec `compiler/lints`, "A statement that sets the clock"): each `DATE$ =` and `TIME$ =`. In QB
/// 4.5 they set the computer's clock; QB64pe builds them to do nothing (libqb's `sub_date` and `sub_time` are
/// stubs, `verification\v58_s03_date_time`), and so does QB64Rust. Given in any file, as `pds-function` is: a port's
/// code may be all in included files.
fn sets_clock(prog: &Program) -> Vec<Lint> {
    let mut out = Vec::new();
    each_list(prog, &mut |list| {
        for s in list {
            let StmtKind::Builtin { id, .. } = &s.kind else {
                continue;
            };
            let msg = match id.get().callname {
                "sub_date" => {
                    "`DATE$ =` does nothing in QB64: it does not change the computer's clock, so `DATE$` still gives \
                     today's date"
                }
                "sub_time" => {
                    "`TIME$ =` does nothing in QB64: it does not change the computer's clock, so `TIME$` and `TIMER` \
                     still give the computer's time. To time something, keep `TIMER` in a variable and subtract"
                }
                _ => continue,
            };
            out.push((s.span, SETS_CLOCK, msg.to_string()));
        }
    });
    out.sort_by_key(|(at, _, _)| (at.file, at.start));
    out
}

/// `chr-above-127` (spec `compiler/lints`, "CHR$ of a byte above 127 in a UTF-8 program"; design D7 of
/// `utf8-strings`): in a program whose strings are UTF-8, each `CHR$` whose argument is a constant from 128 to
/// 255, by number or by a `CONST`'s name, in any file. An old include file's box lines are the case it is for.
fn chr_above_127(prog: &Program) -> Vec<Lint> {
    let mut out = Vec::new();
    if prog.strings != qb64rust_base::StringEncoding::Utf8 {
        return out;
    }
    each_expr(prog, &mut |e| {
        let ExprKind::Call { builtin, args } = &e.kind else {
            return;
        };
        if !builtin.get().name.eq_ignore_ascii_case("chr") {
            return;
        }
        let [
            Some(Expr {
                kind: ExprKind::Int(b @ 128..=255),
                ..
            }),
        ] = &args[..]
        else {
            return;
        };
        let ch = qb64rust_base::cp437::char_of(u8::try_from(*b).unwrap_or(0));
        let cp = u32::from(ch);
        out.push((
            e.span,
            CHR_ABOVE_127,
            format!(
                "`CHR$({b})` is one byte, which is no character by itself in a UTF-8 string: in code page 437 it \
                 is `{ch}`, U+{cp:04X}, which `Text.Char$({cp})` gives"
            ),
        ));
    });
    out.sort_by_key(|(at, _, _)| (at.file, at.start));
    out
}

/// `never-set` (spec `compiler/lints`, "A local variable that is never set"): a scalar `DIM`, `STATIC` or implicit
/// local of a SUB or FUNCTION that is read but that no statement sets ([`set_vars`]), so it always holds 0 or `""`.
/// One warning per variable, at its first read. When a `DIM SHARED` array has its name, the warning names it: a read
/// of `side_cash` where `side_cash(side)` was meant is the case Civil War Strategy's port met (`ai_fortify`). Left
/// out: a fixed-length string and a record, which a program may keep blank on purpose to write a blank record; a
/// variable whose memory the program takes; a name of a skipped `$IF` branch; and a variable in `pds`, which gets
/// `pds-function`. An implicit one named once gets `used-once` instead, a declared one never named again QB64pe's
/// "Unused variable".
fn never_set(
    prog: &Program,
    map: &SourceMap,
    inactive: &HashSet<String>,
    pds: &HashSet<VarId>,
    set: &HashSet<VarId>,
) -> Vec<Lint> {
    let shared_arrays: HashSet<&str> = prog
        .shared
        .iter()
        .map(|&v| prog.var(v))
        .filter(|v| v.is_array())
        .map(|v| v.name.as_str())
        .collect();
    let mut out = Vec::new();
    for (_, s) in prog.symbols.iter() {
        let SymbolKind::Var(v) = s.kind else { continue };
        let var = prog.var(v);
        if !matches!(var.storage, Storage::Local(_) | Storage::Static(_))
            || var.is_array()
            || var.conventional
            || set.contains(&v)
            || pds.contains(&v)
            || in_inactive(map, s.def, inactive)
        {
            continue;
        }
        let Some(value) = never_set_value(var.ty) else {
            continue;
        };
        // A declared variable's first name is its declaration; an implicit one's is its first read.
        let reads = std::iter::once(&s.def)
            .filter(|_| var.implicit)
            .chain(&s.refs)
            .copied()
            .filter(|&sp| !prog.symbols.is_declaring(sp));
        if var.implicit && s.refs.is_empty() {
            continue;
        }
        let Some(at) = reads.min_by_key(|sp| (sp.file, sp.start)) else {
            continue;
        };
        let shown = written(map, at);
        let mut msg = format!("`{shown}` is never set, so it is always {value}");
        if shared_arrays.contains(var.name.as_str()) {
            msg.push_str(&format!(": is the shared array `{}()` meant?", without_suffix(&shown)));
        }
        out.push((at, NEVER_SET, msg));
    }
    out.sort_by_key(|(at, _, _)| (at.file, at.start));
    out
}

/// `single-fraction` (spec `compiler/lints`, "A SINGLE that holds a fraction"): a scalar SINGLE variable that an
/// assignment sets to a fraction a SINGLE cannot hold exactly (`.3`, not `.5`), named as a factor of a product that
/// is then rounded to an integer by a store. A fraction written out is a DOUBLE, so `r% = .3 * 95` gives 28, but
/// `s! = .3: r% = s! * 95` gives 29: the SINGLE holds 0.300000012. Civil War Strategy's port met this when its
/// numbers became tuning knobs (its `docs\qb64-friction.md`, section 7). One warning per such factor. A SINGLE that
/// an assignment computes with an operator, or that a `FOR` counts, is left out: its value is no number written
/// out that it stands for, as `pct! = .005 * n` in the original game is not. Only a product directly under the
/// rounding is looked at, through `+`, `-`, unary minus, `_IIF` and conversions, not one inside a function's
/// argument.
fn single_fractions(prog: &Program, map: &SourceMap) -> Vec<Lint> {
    // Each such SINGLE, with the first fraction assigned to it, and the SINGLEs that an assignment computes with
    // arithmetic or a `FOR` counts: their value is no number given to them.
    let mut holds: HashMap<VarId, (&Expr, bool)> = HashMap::new();
    let mut computed = HashSet::new();
    each_list(prog, &mut |list| {
        for s in list {
            if let StmtKind::Assign {
                place: Place::Var(v),
                value,
            } = &s.kind
                && prog.var(*v).ty == Ty::F32
            {
                if let Some(lit) = inexact_fraction(value) {
                    holds.entry(*v).or_insert(lit);
                } else if arithmetic(value) {
                    computed.insert(*v);
                }
            } else if let StmtKind::For { var: Place::Var(v), .. } = &s.kind {
                computed.insert(*v);
            }
        }
    });
    holds.retain(|v, _| !computed.contains(v));
    let mut out = Vec::new();
    if holds.is_empty() {
        return out;
    }
    each_list(prog, &mut |list| {
        for s in list {
            if let StmtKind::Assign { value, .. } = &s.kind
                && let Some(rounded) = rounded_to_integer(value)
            {
                products(rounded, &mut |factor| {
                    let ExprKind::Load(Place::Var(v)) = &factor.kind else {
                        return;
                    };
                    let Some(&(lit, negated)) = holds.get(v) else {
                        return;
                    };
                    let name = written(map, factor.span);
                    let (line, _) = map.file(lit.span.file).line_col(lit.span.start);
                    let place = if lit.span.file == factor.span.file {
                        format!("line {line}")
                    } else {
                        format!("line {line} of {}", map.file(lit.span.file).name)
                    };
                    let sign = if negated { "-" } else { "" };
                    let written_text = written(map, lit.span);
                    let text = format!("{sign}{written_text}");
                    // A `CONST`'s name is followed by its value: `RATE (0.3)`, `-RATE (-0.3)`.
                    let named = written_text.starts_with(|ch: char| ch.is_ascii_alphabetic() || ch == '_');
                    let set_to = if let ExprKind::Float(c) = &lit.kind
                        && named
                    {
                        let value = c
                            .parse::<f64>()
                            .map_or_else(|_| format!("{sign}{c}"), |x| (if negated { -x } else { x }).to_string());
                        format!("{text} ({value})")
                    } else {
                        text.clone()
                    };
                    let msg = format!(
                        "`{name}` is a SINGLE set to {set_to} on {place}, which a SINGLE cannot hold exactly: this \
                         product, rounded to an integer, can differ from the same product with {text} written out, \
                         which is a DOUBLE; a DOUBLE variable gives the same result as the number"
                    );
                    out.push((factor.span, SINGLE_FRACTION, msg));
                });
            }
        }
    });
    out.sort_by_key(|(at, _, _)| (at.file, at.start));
    out
}

/// The literal of a value that is a fraction a SINGLE cannot hold exactly, written out or through a `CONST`, after
/// any conversion and unary minus, and whether an odd number of minus signs stood before it (`-KNOB`).
fn inexact_fraction(e: &Expr) -> Option<(&Expr, bool)> {
    if let ExprKind::Convert { from, .. } = &e.kind {
        return inexact_fraction(from);
    }
    if let ExprKind::Unary { op: UnOp::Neg, operand } = &e.kind {
        return inexact_fraction(operand).map(|(lit, negated)| (lit, !negated));
    }
    let ExprKind::Float(text) = &e.kind else {
        return None;
    };
    // C form, `0.3E+0` (`literal::NumLit::Float`).
    let x: f64 = text.parse().ok()?;
    #[expect(clippy::cast_possible_truncation, reason = "the SINGLE the value becomes")]
    let single = x as f32;
    (x.fract() != 0.0 && f64::from(single) != x).then_some((e, false))
}

/// Whether a value is computed by an operator, after any conversion: `.005 * n`, not `.3`, `VAL(v$)` or `t!`.
fn arithmetic(e: &Expr) -> bool {
    if let ExprKind::Convert { from, .. } = &e.kind {
        return arithmetic(from);
    }
    if let ExprKind::Unary { operand, .. } = &e.kind {
        return !matches!(operand.kind, ExprKind::Float(_) | ExprKind::Int(_));
    }
    matches!(
        e.kind,
        ExprKind::Binary { .. } | ExprKind::Concat(..) | ExprKind::StrCompare { .. } | ExprKind::Choice { .. }
    )
}

/// The float value that a store rounds to an integer, half to even, under any narrowing of the integer.
fn rounded_to_integer(e: &Expr) -> Option<&Expr> {
    let ExprKind::Convert { how, from } = &e.kind else {
        return None;
    };
    match how {
        ConvKind::RoundEven => Some(from),
        ConvKind::Truncate | ConvKind::Fit | ConvKind::FitColor => rounded_to_integer(from),
        ConvKind::Widen
        | ConvKind::Nearest
        | ConvKind::Cast
        | ConvKind::Copy
        | ConvKind::RoundFit
        | ConvKind::FloorFit
        | ConvKind::CeilFit
        | ConvKind::ChopFit
        | ConvKind::Finite => None,
    }
}

/// Calls `f` on each factor of each product in `e`, through `+`, `-`, unary minus, `_IIF`'s parts and conversions,
/// each factor without its conversions.
fn products<'e>(e: &'e Expr, f: &mut impl FnMut(&'e Expr)) {
    fn bare(e: &Expr) -> &Expr {
        if let ExprKind::Convert { from, .. } = &e.kind {
            bare(from)
        } else {
            e
        }
    }
    if let ExprKind::Binary {
        op: BinOp::Mul,
        lhs,
        rhs,
        ..
    } = &e.kind
    {
        for side in [lhs, rhs] {
            f(bare(side));
            products(side, f);
        }
    } else if let ExprKind::Binary {
        op: BinOp::Add | BinOp::Sub,
        lhs,
        rhs,
        ..
    }
    | ExprKind::Choice {
        then: lhs, else_: rhs, ..
    } = &e.kind
    {
        products(lhs, f);
        products(rhs, f);
    } else if let ExprKind::Convert { from, .. }
    | ExprKind::Unary {
        op: UnOp::Neg,
        operand: from,
    } = &e.kind
    {
        products(from, f);
    }
}

/// Calls `f` on every expression of the program, and on each part of one, an expression before its parts.
fn each_expr<'p>(prog: &'p Program, f: &mut impl FnMut(&'p Expr)) {
    each_list(prog, &mut |list| {
        for s in list {
            stmt_exprs(s, &mut |e| expr_tree(e, f));
        }
    });
}

/// `power-chain` (spec `compiler/lints`, "A chain of powers"): each `a ^ b ^ c` below `node`, once for the whole chain.
fn power_chains(node: Node<'_>, map: &SourceMap, out: &mut Vec<Lint>) {
    use qb64rust_syntax::ast::BinExpr;
    fn is_power(b: &BinExpr<'_>) -> bool {
        b.op().is_some_and(|t| t.kind == SyntaxKind::Caret)
    }
    let mut rest = vec![node];
    while let Some(node) = rest.pop() {
        let Some(top) = BinExpr::cast(node).filter(|b| is_power(b)) else {
            rest.extend(node.child_nodes());
            continue;
        };
        // The operands from the last one to the first.
        let mut operands = Vec::new();
        let mut at = Some(top);
        let mut first = None;
        while let Some(b) = at {
            operands.extend(b.rhs().map(ast::Expr::node));
            first = b.lhs();
            at = b.lhs().and_then(|l| BinExpr::cast(l.node())).filter(is_power);
        }
        operands.extend(first.map(ast::Expr::node));
        rest.extend(operands.iter().copied());
        if operands.len() < 3 {
            continue;
        }
        let texts: Vec<String> = operands
            .iter()
            .map(|n| written(map, n.span()).trim().to_string())
            .collect();
        let count = texts.len();
        let left = texts
            .iter()
            .rev()
            .enumerate()
            .skip(1)
            .fold(texts[count - 1].clone(), |all, (i, t)| {
                if i + 1 == count {
                    format!("{all} ^ {t}")
                } else {
                    format!("({all} ^ {t})")
                }
            });
        let right = texts.iter().enumerate().skip(1).fold(texts[0].clone(), |all, (i, t)| {
            if i + 1 == count {
                format!("{t} ^ {all}")
            } else {
                format!("({t} ^ {all})")
            }
        });
        let msg = format!(
            "BASIC computes a chain of `^` from the left, unlike Python and mathematics: write `{left}` to say so, or \
             `{right}`"
        );
        out.push((node.span(), POWER_CHAIN, msg));
    }
}

/// The functions whose result is seldom an exact fraction.
const MATH_FUNCTIONS: &[&str] = &[
    "SIN", "COS", "TAN", "ATN", "SQR", "LOG", "EXP", "_ATAN2", "_HYPOT", "_ACOS", "_ASIN", "_SINH", "_COSH", "_TANH",
    "_ASINH", "_ACOSH", "_ATANH", "_COT", "_CSC", "_SEC", "_ARCSEC", "_ARCCSC", "_ARCCOT", "_SECH", "_CSCH", "_COTH",
    "_D2R", "_R2D", "_D2G", "_G2D", "_R2G", "_G2R",
];

/// `computed-equality` (spec `compiler/lints`, "Equality of a computed fraction"), in the files `files`.
fn computed_equalities(prog: &Program, map: &SourceMap, files: &HashSet<FileId>) -> Vec<Lint> {
    let mut out = Vec::new();
    each_expr(prog, &mut |e| {
        let ExprKind::Binary { op, lhs, rhs, .. } = &e.kind else {
            return;
        };
        if !matches!(op, BinOp::Eq | BinOp::Ne) || !lhs.ty.is_float() || !files.contains(&e.span.file) {
            return;
        }
        let warns = |side: &Expr, other: &Expr| is_computed(side) && !is_whole_literal(other);
        if !warns(lhs, rhs) && !warns(rhs, lhs) {
            return;
        }
        let side = |e: &Expr| {
            let text = written(map, e.span).trim().to_string();
            let operator = matches!(unconverted(e).kind, ExprKind::Binary { .. }) && !in_parentheses(&text);
            if operator { format!("({text})") } else { text }
        };
        let (than, asked) = if *op == BinOp::Eq {
            ("<", "are nearly equal")
        } else {
            (">=", "differ")
        };
        let msg = format!(
            "a computed fraction is seldom exactly equal to another number: to ask whether they {asked}, write \
             `ABS({} - {}) {than} .000001`",
            side(lhs),
            side(rhs)
        );
        out.push((e.span, COMPUTED_EQUALITY, msg));
    });
    out
}

/// The value that `e` converts, if it is a conversion.
fn unconverted(mut e: &Expr) -> &Expr {
    while let ExprKind::Convert { from, .. } = &e.kind {
        e = from;
    }
    e
}

/// Whether an operator or a mathematical function computes the fraction `e`.
fn is_computed(e: &Expr) -> bool {
    if !e.ty.is_float() {
        return false;
    }
    if let ExprKind::Convert { from, .. } | ExprKind::Unary { operand: from, .. } = &e.kind {
        is_computed(from)
    } else if let ExprKind::Call { builtin, .. } = &e.kind {
        let name = builtin.get().name;
        MATH_FUNCTIONS.iter().any(|f| f.eq_ignore_ascii_case(name))
    } else {
        matches!(e.kind, ExprKind::Binary { .. })
    }
}

/// Whether `e` is a whole number written in the program, or a constant that is one.
fn is_whole_literal(e: &Expr) -> bool {
    let kind = &unconverted(e).kind;
    if let ExprKind::Float(text) = kind {
        text.parse::<f64>().is_ok_and(|v| v.fract() == 0.0)
    } else {
        matches!(kind, ExprKind::Int(_))
    }
}

/// Whether the parenthesis that starts `text` ends it.
fn in_parentheses(text: &str) -> bool {
    let mut depth = 0u32;
    for (i, c) in text.char_indices() {
        if c == '(' {
            depth += 1;
        } else if c == ')' {
            depth = depth.saturating_sub(1);
        }
        if depth == 0 {
            return i > 0 && i + 1 == text.len();
        }
    }
    false
}

/// Calls `f` on `e` and on each of its parts, `e` first.
fn expr_tree<'p>(e: &'p Expr, f: &mut impl FnMut(&'p Expr)) {
    f(e);
    let mut each = |x: &'p Expr| expr_tree(x, &mut *f);
    match &e.kind {
        ExprKind::Int(_) | ExprKind::Float(_) | ExprKind::Str(_) | ExprKind::ArrayBytes(_) | ExprKind::Allocated(_) => {
        }
        ExprKind::Load(p) | ExprKind::Address { of: p, .. } => p.indexes().into_iter().for_each(each),
        ExprKind::Bound { array, dim, .. } => array.indexes().into_iter().chain(dim.as_deref()).for_each(each),
        ExprKind::Block { index, .. } => index.iter().for_each(each),
        ExprKind::Convert { from, .. }
        | ExprKind::Unary { operand: from, .. }
        | ExprKind::EnumLookup { arg: from, .. } => each(from),
        ExprKind::Text { text, at, .. } => {
            each(text);
            at.as_deref().into_iter().for_each(each);
        }
        ExprKind::Binary { lhs, rhs, .. } | ExprKind::Concat(lhs, rhs) | ExprKind::StrCompare { lhs, rhs, .. } => {
            each(lhs);
            each(rhs);
        }
        ExprKind::Choice { condition, then, else_ } => {
            each(condition);
            each(then);
            each(else_);
        }
        ExprKind::Call { args, .. } => args.iter().flatten().for_each(each),
        ExprKind::CallProc { args, .. } => arg_exprs(args).into_iter().for_each(each),
        ExprKind::MemOf { of, .. } | ExprKind::AddressOf(of) => of.indexes().into_iter().for_each(each),
        ExprKind::MemAt { offset, size } => {
            each(offset);
            each(size);
        }
        ExprKind::MemRead { block, offset, .. } => block.indexes().into_iter().chain([&**offset]).for_each(each),
        ExprKind::CollOp { place, args, .. } => place.indexes().into_iter().chain(args).for_each(each),
        ExprKind::ListLit { items, .. } => items.iter().for_each(each),
        ExprKind::Nothing => {}
        ExprKind::New { fields, .. } => fields.iter().for_each(|(_, v)| each(v)),
        ExprKind::RefCompare { lhs, rhs, .. } => {
            each(lhs);
            each(rhs);
        }
        ExprKind::Record(from) => each(from),
    }
}

/// The expressions of arguments: a value, and the indexes of a place or array passed.
fn arg_exprs(args: &[Arg]) -> Vec<&Expr> {
    let mut out = Vec::new();
    for a in args {
        match a {
            Arg::Ref(p) | Arg::Item(p) => out.extend(p.indexes()),
            Arg::Temp(e, _) | Arg::Value(e) => out.push(e),
            Arg::Array(a) => out.extend(a.indexes()),
            Arg::Null => {}
        }
    }
    out
}

/// Calls `f` on each expression a statement holds itself, not those of the statement lists inside it, which
/// [`each_list`] gives: its values, conditions, arguments and the indexes of its places.
pub(crate) fn stmt_exprs<'p>(s: &'p Stmt, f: &mut impl FnMut(&'p Expr)) {
    let mut out: Vec<&'p Expr> = Vec::new();
    let print = |items: &'p [PrintItem], out: &mut Vec<&'p Expr>| {
        for item in items {
            match item {
                PrintItem::Str(e) | PrintItem::Num(e) => out.push(e),
                PrintItem::Zone => {}
            }
        }
    };
    let print_to = |to: &'p PrintTo, out: &mut Vec<&'p Expr>| match to {
        PrintTo::File(e) => out.push(e),
        PrintTo::Screen | PrintTo::Printer => {}
    };
    let mem_value = |v: &'p MemValue, out: &mut Vec<&'p Expr>| match v {
        MemValue::Typed { value, .. } | MemValue::Str(value) => out.push(value),
        MemValue::Bytes(r) => out.extend(r.indexes()),
    };
    match &s.kind {
        StmtKind::Builtin { args, .. } => {
            for a in args {
                match a {
                    StmtArg::Value(e) => out.push(e),
                    StmtArg::Place(p) | StmtArg::Rest(p) | StmtArg::Bytes(p) => out.extend(p.indexes()),
                    StmtArg::Block { index, .. } => out.extend(index),
                    StmtArg::Word(_) | StmtArg::Absent => {}
                }
            }
        }
        StmtKind::MemGet { block, offset, target } => {
            out.extend(block.indexes());
            out.push(offset);
            out.extend(target.indexes());
        }
        StmtKind::MemPut { block, offset, value } => {
            out.extend(block.indexes());
            out.push(offset);
            mem_value(value, &mut out);
        }
        StmtKind::CollOp { place, args, .. } => {
            out.extend(place.indexes());
            out.extend(args);
        }
        StmtKind::ListArray { place, .. } => out.extend(place.indexes()),
        StmtKind::MemFill {
            block,
            offset,
            bytes,
            value,
        } => {
            out.extend(block.indexes());
            out.extend([offset, bytes]);
            mem_value(value, &mut out);
        }
        StmtKind::Run(RunTarget::File(e)) | StmtKind::Log { msg: e, .. } => out.push(e),
        StmtKind::Error(e, message) => {
            out.push(e);
            out.extend(message);
        }
        StmtKind::Assign { place, value }
        | StmtKind::Lset {
            target: place, value, ..
        } => {
            out.extend(place.indexes());
            out.push(value);
        }
        StmtKind::AssignPinned { pins, place, value } => {
            out.extend(pins.iter().map(|(_, e)| e));
            out.extend(place.indexes());
            out.push(value);
        }
        StmtKind::CopyWhole { from, to } => {
            out.extend(from.indexes());
            out.extend(to.indexes());
        }
        StmtKind::Allocate { array, bounds, .. } => {
            out.extend(array.indexes());
            out.extend(bounds.iter().flat_map(|(a, b)| [a, b]));
        }
        StmtKind::Clear { array, .. } | StmtKind::Release { array, .. } => out.extend(array.indexes()),
        StmtKind::CopyArray { from, to } => {
            out.extend(from.indexes());
            out.extend(to.indexes());
        }
        StmtKind::ArrayCopy {
            from,
            to,
            ranges,
            starts,
        } => {
            out.extend(from.indexes());
            out.extend(to.indexes());
            out.extend(ranges.iter().flat_map(|(a, b)| [a, b]));
            out.extend(starts);
        }
        StmtKind::Print { to, items, .. } => {
            print_to(to, &mut out);
            print(items, &mut out);
        }
        StmtKind::PrintUsing {
            to,
            before,
            format,
            values,
            ..
        } => {
            print_to(to, &mut out);
            print(before, &mut out);
            out.push(format);
            for v in values {
                match v {
                    UsingValue::Str(e) | UsingValue::Num { value: e, .. } | UsingValue::Blanks(e) => out.push(e),
                }
            }
        }
        StmtKind::Field { file, parts } => {
            out.push(file);
            for (place, width) in parts {
                out.extend(place.indexes());
                out.push(width);
            }
        }
        StmtKind::Write { to, items, .. } => {
            out.extend(to);
            print(items, &mut out);
        }
        StmtKind::Input { from, targets, .. } => {
            if let InputSource::File(e) = from {
                out.push(e);
            }
            out.extend(targets.iter().flat_map(Place::indexes));
        }
        StmtKind::Read(places) => out.extend(places.iter().flat_map(Place::indexes)),
        StmtKind::End(e) | StmtKind::System(e) => out.extend(e),
        StmtKind::Call { args, .. } => out.extend(arg_exprs(args)),
        StmtKind::CallAbsolute { args, offset } => {
            for a in args {
                match a {
                    AbsArg::Address(e) | AbsArg::Value(e, _) => out.push(e),
                }
            }
            out.push(offset);
        }
        StmtKind::PaletteUsing { index, .. } => out.extend(index),
        StmtKind::If { branches, .. } => out.extend(branches.iter().map(|b| &b.cond)),
        StmtKind::For {
            var, start, end, step, ..
        } => {
            out.extend(var.indexes());
            out.extend([start, end]);
            out.extend(step);
        }
        StmtKind::Do { test, .. } => out.extend(test.iter().map(|t| &t.cond)),
        StmtKind::While { cond, .. } => out.push(cond),
        StmtKind::OnJump { value, .. } => out.push(value),
        StmtKind::OnEvent { event, handler } => {
            match event {
                Event::Timer { number, seconds } => {
                    out.extend(number);
                    out.push(seconds);
                }
                Event::Key { key } => out.push(key),
                Event::Strig { button, controller } => {
                    out.push(button);
                    out.extend(controller);
                }
            }
            if let Handler::Sub { arg: Some(e), .. } = handler {
                out.push(e);
            }
        }
        StmtKind::Key(KeyForm::Assign { number, text }) => out.extend([number, text]),
        StmtKind::Select { selector, cases, .. } => {
            out.push(selector);
            for c in cases {
                for item in &c.items {
                    match item {
                        CaseItem::Is(_, e) => out.push(e),
                        CaseItem::Range(a, b) => out.extend([a, b]),
                    }
                }
            }
        }
        // No expression of its own.
        StmtKind::Try { .. }
        | StmtKind::Run(RunTarget::Restart | RunTarget::Label(_))
        | StmtKind::Key(KeyForm::On | KeyForm::Off | KeyForm::List)
        | StmtKind::ConsoleOnly
        | StmtKind::Reset(_)
        | StmtKind::EraseParam { .. }
        | StmtKind::Restore(_)
        | StmtKind::Stop
        | StmtKind::Exit
        | StmtKind::OnError(_)
        | StmtKind::Resume(_)
        | StmtKind::Label(_)
        | StmtKind::Goto(_)
        | StmtKind::Gosub(_)
        | StmtKind::Return(_)
        | StmtKind::ExitLoop(_)
        | StmtKind::Continue
        | StmtKind::ExitSelect { .. } => {}
    }
    out.into_iter().for_each(f);
}

/// A constant's value as QB64pe's "Duplicate constant definition" shows it (`qb64pe.bas` 2662–2679): an integer
/// in decimal, a float by `_TOSTR$`, a string as its quoted text, a comma and its length (measured,
/// `verification\v68_f1_const_same`: `s = "x",1`).
pub(crate) fn const_value_text(ty: Ty, value: &Value) -> String {
    match value {
        Value::Int(i) if ty.is_unsigned() => i.cast_unsigned().to_string(),
        Value::Int(i) => i.to_string(),
        Value::UInt(u) => u.to_string(),
        Value::Float(r, _) => r.lo.to_g19(),
        Value::Str(b) => format!("\"{}\",{}", show_bytes(b), b.len()),
    }
}

/// The words of every `$IF` branch the program skips, in capitals: each run of letters, digits, `_` and `.`, and
/// also each part of it between dots. A name in such a branch may be used on another platform or with other flags:
/// a `$IF WIN THEN` branch that calls `WinSetup` and a `$ELSE` branch that calls `LinuxSetup`. So `used-once`,
/// `unused-procedure` and `unused-label` say nothing about it (found in the review of `lints`). The words are taken from the text, comments and strings
/// included: a word too many only keeps a warning back.
fn inactive_words(parsed: &ParsedProgram, map: &SourceMap) -> HashSet<String> {
    fn walk(node: Node, map: &SourceMap, out: &mut HashSet<String>) {
        for child in node.child_nodes() {
            if child.kind() != SyntaxKind::InactiveCode {
                walk(child, map, out);
                continue;
            }
            let text = map.text(child.span()).to_ascii_uppercase();
            for word in text.split(|&b| !(b.is_ascii_alphanumeric() || b == b'_' || b == b'.')) {
                if word.is_empty() {
                    continue;
                }
                out.insert(show_bytes(word));
                for part in word.split(|&b| b == b'.').filter(|p| !p.is_empty()) {
                    out.insert(show_bytes(part));
                }
            }
        }
    }
    let mut out = HashSet::new();
    for tree in &parsed.trees {
        walk(tree.root(), map, &mut out);
    }
    out
}

/// Whether the name at `span` is one of the `inactive` words ([`inactive_words`]): its letters before any type
/// suffix, in capitals.
fn in_inactive(map: &SourceMap, span: Span, inactive: &HashSet<String>) -> bool {
    !inactive.is_empty() && inactive.contains(&without_suffix(&written(map, span)).to_ascii_uppercase())
}

/// The name part of a name as written: up to its type suffix.
fn without_suffix(name: &str) -> &str {
    let end = name.find(['%', '&', '!', '#', '$', '~', '`']).unwrap_or(name.len());
    &name[..end]
}

/// QB64pe's "Unused variable" (design D11; measured, `verification\v68_a_unused`, `v68_a2_types`, `v68_a3_more`,
/// `v68_b_shared`, `v68_c_input`, `v68_d_include`). A variable is created by a declaration (`DIM`, `DIM SHARED`,
/// `REDIM`, `STATIC`, a parameter, a FUNCTION's result) or by its first use, and each later lookup of it marks it
/// used, an assignment too. So a variable made by its first use is never reported, nor is a `COMMON` one. A
/// declared one is reported when no name of it follows its declaration; a FUNCTION's result when the FUNCTION never
/// assigns it, at its header. The detail is the name as declared with QB64pe's suffix for its type, `()` for an
/// array, padded to the longest name reported plus one, two blanks, and the type's name.
fn unused_variables(prog: &Program, map: &SourceMap) -> Vec<Lint> {
    let mut symbol_of = HashMap::new();
    let mut type_written = HashMap::new();
    for (_, s) in prog.symbols.iter() {
        if let SymbolKind::Var(v) = s.kind {
            symbol_of.insert(v, s);
        } else if let SymbolKind::Type(t) = s.kind {
            type_written.insert(t, written(map, s.def));
        }
    }
    let mut found = Vec::new();
    for (i, v) in prog.vars.iter().enumerate() {
        let id = VarId(to_u32(i));
        if v.implicit || prog.not_reported_unused.contains(&id) {
            continue;
        }
        let at = match v.storage {
            // A FUNCTION's result has a symbol once the FUNCTION assigns it.
            Storage::Result(q) if !symbol_of.contains_key(&id) => header_span(prog, map, q),
            Storage::Result(_) => None,
            // A `DECLARE LIBRARY` routine's parameters are no variables of the program.
            Storage::Param(q) if prog.proc(q).external.is_some() => None,
            Storage::Main | Storage::Static(_) | Storage::Local(_) | Storage::Param(_) => {
                symbol_of.get(&id).filter(|s| s.refs.is_empty()).map(|s| s.def)
            }
        };
        let Some(at) = at else { continue };
        let shown = written(map, at);
        let shape = if v.is_array() { "()" } else { "" };
        let name = format!("{}{}{shape}", without_suffix(&shown), v.ty.suffix());
        let ty = if let Ty::User(t) = v.ty {
            type_written.get(&t).cloned().unwrap_or_else(|| prog.type_name(v.ty))
        } else {
            prog.type_name(v.ty)
        };
        found.push((at, name, ty));
    }
    let width = found.iter().map(|(_, n, _)| n.len()).max().unwrap_or(0) + 1;
    found
        .into_iter()
        .map(|(at, name, ty)| (at, UNUSED_VARIABLE, format!("Unused variable\n    {name:width$}  {ty}")))
        .collect()
}

/// The span of a procedure's name in its header ([`crate::Symbols::is_declaring`] on the header's line).
fn header_span(prog: &Program, map: &SourceMap, q: ProcId) -> Option<Span> {
    let p = prog.proc(q);
    let (_, s) = prog.symbols.iter().find(|(_, s)| s.kind == SymbolKind::Proc(q))?;
    std::iter::once(&s.def).chain(&s.refs).copied().find(|&sp| {
        prog.symbols.is_declaring(sp) && sp.file == p.file && map.file(sp.file).line_col(sp.start).0 == p.line
    })
}

/// One warning of our own lints: where, its code, its message.
type Lint = (Span, &'static str, String);

/// The name at `span` as written.
pub(crate) fn written(map: &SourceMap, span: Span) -> String {
    show_bytes(map.text(span))
}

/// Calls `f` on every statement list of the program: the main module's, each procedure's, and inside them each
/// block's (the branches of an `IF`, the bodies of loops, the cases of a `SELECT`, and the allocations a block's
/// tests make), outer lists first.
fn each_list<'p>(prog: &'p Program, f: &mut impl FnMut(&'p [Stmt])) {
    fn walk<'p>(list: &'p [Stmt], f: &mut impl FnMut(&'p [Stmt])) {
        f(list);
        for s in list {
            match &s.kind {
                StmtKind::If { branches, else_, .. } => {
                    for b in branches {
                        walk(&b.allocs, f);
                        walk(&b.body, f);
                    }
                    if let Some(e) = else_ {
                        walk(e, f);
                    }
                }
                StmtKind::For { body, .. } | StmtKind::While { body, .. } => walk(body, f),
                StmtKind::Do { test, body, .. } => {
                    walk(body, f);
                    if let Some(t) = test {
                        walk(&t.allocs, f);
                    }
                }
                StmtKind::Select { cases, else_, .. } => {
                    for c in cases {
                        walk(&c.allocs, f);
                        walk(&c.body, f);
                    }
                    if let Some(e) = else_ {
                        walk(e, f);
                    }
                }
                StmtKind::Try {
                    body, catch, finally, ..
                } => {
                    walk(body, f);
                    for part in [catch, finally].into_iter().flatten() {
                        walk(&part.stmts, f);
                    }
                }
                // No statement list inside: a new kind that holds one must be walked above.
                StmtKind::Builtin { .. }
                | StmtKind::ConsoleOnly
                | StmtKind::MemGet { .. }
                | StmtKind::MemPut { .. }
                | StmtKind::MemFill { .. }
                | StmtKind::CollOp { .. }
                | StmtKind::ListArray { .. }
                | StmtKind::Assign { .. }
                | StmtKind::AssignPinned { .. }
                | StmtKind::CopyWhole { .. }
                | StmtKind::Allocate { .. }
                | StmtKind::Clear { .. }
                | StmtKind::Release { .. }
                | StmtKind::Reset(_)
                | StmtKind::EraseParam { .. }
                | StmtKind::CopyArray { .. }
                | StmtKind::ArrayCopy { .. }
                | StmtKind::Print { .. }
                | StmtKind::PrintUsing { .. }
                | StmtKind::Field { .. }
                | StmtKind::Lset { .. }
                | StmtKind::Write { .. }
                | StmtKind::Input { .. }
                | StmtKind::Read(_)
                | StmtKind::Restore(_)
                | StmtKind::End(_)
                | StmtKind::System(_)
                | StmtKind::Stop
                | StmtKind::Call { .. }
                | StmtKind::CallAbsolute { .. }
                | StmtKind::Exit
                | StmtKind::OnError(_)
                | StmtKind::Log { .. }
                | StmtKind::Resume(_)
                | StmtKind::Error(..)
                | StmtKind::Run(_)
                | StmtKind::PaletteUsing { .. }
                | StmtKind::Label(_)
                | StmtKind::Goto(_)
                | StmtKind::Gosub(_)
                | StmtKind::Return(_)
                | StmtKind::ExitLoop(_)
                | StmtKind::Continue
                | StmtKind::ExitSelect { .. }
                | StmtKind::OnJump { .. }
                | StmtKind::OnEvent { .. }
                | StmtKind::Key(_) => {}
            }
        }
    }
    walk(&prog.stmts, f);
    for p in &prog.procs {
        walk(&p.stmts, f);
    }
}

/// `used-once` (design D4): a variable made by its first use whose name occurs nowhere else. A `FOR` counter and an
/// `INPUT`, `LINE INPUT` or `READ` target are left out: a loop with a bare `NEXT`, a wait for Enter and a `DATA`
/// item skipped name them once. So is a name of a skipped `$IF` branch, and a variable in `pds`, which gets
/// `pds-function` instead.
fn used_once(prog: &Program, map: &SourceMap, inactive: &HashSet<String>, pds: &HashSet<VarId>, out: &mut Vec<Lint>) {
    let mut exempt = HashSet::new();
    each_list(prog, &mut |list| {
        for s in list {
            if let StmtKind::For { var: Place::Var(v), .. } = &s.kind {
                exempt.insert(*v);
            } else if let StmtKind::Input { targets, .. } | StmtKind::Read(targets) = &s.kind {
                exempt.extend(targets.iter().filter_map(Place::root));
            }
        }
    });
    for (_, s) in prog.symbols.iter() {
        if let SymbolKind::Var(v) = s.kind
            && prog.var(v).implicit
            && s.refs.is_empty()
            && !exempt.contains(&v)
            && !in_inactive(map, s.def, inactive)
            && !pds.contains(&v)
        {
            let msg = format!("`{}` is used only once: is it misspelled?", written(map, s.def));
            out.push((s.def, USED_ONCE, msg));
        }
    }
}

/// `unused-procedure` (design D5): a procedure none of whose names is a call. The header's name and `DECLARE`
/// lines declare it ([`crate::Symbols::is_declaring`]); any other name of it calls it or names it as a handler,
/// also from within itself. The warning goes on the header's name. `SUB _GL`, which the runtime calls, a
/// `DECLARE LIBRARY` routine, a test SUB of a `_test.bas` main file (spec `compiler/unit-tests`) and a name of a
/// skipped `$IF` branch are left out.
fn unused_procedures(prog: &Program, map: &SourceMap, main: FileId, inactive: &HashSet<String>, out: &mut Vec<Lint>) {
    let test_file = map.file(main).name.to_ascii_lowercase().ends_with("_test.bas");
    for (_, s) in prog.symbols.iter() {
        let SymbolKind::Proc(id) = s.kind else { continue };
        let p = prog.proc(id);
        let spans = || std::iter::once(&s.def).chain(&s.refs).copied();
        if p.external.is_some() || p.name == "_GL" || spans().any(|sp| !prog.symbols.is_declaring(sp)) {
            continue;
        }
        let test_sub = test_file && p.kind == ProcKind::Sub && p.params.is_empty() && p.name.starts_with("TEST");
        if test_sub {
            continue;
        }
        let Some(header) = header_span(prog, map, id) else {
            continue;
        };
        if in_inactive(map, header, inactive) {
            continue;
        }
        let kind = match p.kind {
            ProcKind::Sub => "SUB",
            ProcKind::Function(_) => "FUNCTION",
        };
        let msg = format!("{kind} `{}` is never called", written(map, header));
        out.push((header, UNUSED_PROCEDURE, msg));
    }
}

/// `hides-shared` (design D7): the locals `check\decl.rs` and `check\places.rs` found hiding a main-module
/// `DIM SHARED` variable or array.
fn hides_shared(prog: &Program, map: &SourceMap, out: &mut Vec<Lint>) {
    for &(span, id) in &prog.hidden_shared {
        let what = if matches!(prog.var(id).shape, crate::Shape::Scalar) {
            "variable"
        } else {
            "array"
        };
        let msg = format!(
            "this `{}` is a new local {what}, which hides the `DIM SHARED` one of the main module",
            written(map, span)
        );
        out.push((span, HIDES_SHARED, msg));
    }
}

/// Whether a statement always leaves its statement list (design D8). `ERROR n`, `GOSUB`, `ON … GOTO` and
/// `RUN file$` are not on the list: each can go on with the next statement (`RUN file$` raises error 53 when the
/// program cannot be started, and a handler may `RESUME NEXT`).
fn leaves(kind: &StmtKind) -> bool {
    match kind {
        StmtKind::Goto(_)
        | StmtKind::End(_)
        | StmtKind::System(_)
        | StmtKind::Stop
        | StmtKind::Exit
        | StmtKind::ExitLoop(_)
        | StmtKind::Return(_)
        | StmtKind::Resume(_) => true,
        StmtKind::Run(target) => !matches!(target, RunTarget::File(_)),
        // A new kind that always leaves its list must be listed above.
        StmtKind::Builtin { .. }
        | StmtKind::ConsoleOnly
        | StmtKind::MemGet { .. }
        | StmtKind::MemPut { .. }
        | StmtKind::MemFill { .. }
        | StmtKind::CollOp { .. }
        | StmtKind::ListArray { .. }
        | StmtKind::Assign { .. }
        | StmtKind::AssignPinned { .. }
        | StmtKind::CopyWhole { .. }
        | StmtKind::Allocate { .. }
        | StmtKind::Clear { .. }
        | StmtKind::Release { .. }
        | StmtKind::Reset(_)
        | StmtKind::EraseParam { .. }
        | StmtKind::CopyArray { .. }
        | StmtKind::ArrayCopy { .. }
        | StmtKind::Print { .. }
        | StmtKind::PrintUsing { .. }
        | StmtKind::Field { .. }
        | StmtKind::Lset { .. }
        | StmtKind::Write { .. }
        | StmtKind::Input { .. }
        | StmtKind::Read(_)
        | StmtKind::Restore(_)
        | StmtKind::Call { .. }
        | StmtKind::CallAbsolute { .. }
        | StmtKind::OnError(_)
        | StmtKind::Log { .. }
        | StmtKind::Error(..)
        | StmtKind::PaletteUsing { .. }
        | StmtKind::Label(_)
        | StmtKind::Gosub(_)
        | StmtKind::Continue
        | StmtKind::ExitSelect { .. }
        | StmtKind::OnJump { .. }
        | StmtKind::OnEvent { .. }
        | StmtKind::Key(_)
        | StmtKind::If { .. }
        | StmtKind::For { .. }
        | StmtKind::Do { .. }
        | StmtKind::While { .. }
        | StmtKind::Try { .. }
        | StmtKind::Select { .. } => false,
    }
}

/// The keyword a leaving statement is named by in the warning: its first word, two for `EXIT SUB` and the like.
fn keyword(map: &SourceMap, s: &Stmt) -> String {
    // Only ASCII words are kept; `show_bytes` writes any other byte as `\xNN`, which splits words as before.
    let text = show_bytes(map.text(s.span)).to_ascii_uppercase();
    let mut words = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$'));
    let words: Vec<&str> = words.by_ref().filter(|w| !w.is_empty()).take(2).collect();
    match words.as_slice() {
        ["EXIT", second] => format!("EXIT {second}"),
        [first, ..] => first.to_string(),
        [] => String::new(),
    }
}

/// Whether a line of a precompiler block (`$IF`, `$ELSEIF`, `$ELSE`, `$END IF`) stands between `from` and `to`,
/// statements of one file. The code after it may run on another platform or with other flags: `$IF WIN` with a
/// `SYSTEM` and then the code for Linux (`tests\upstream\compile_tests\glut\*`). It ends a dead stretch as a label
/// does (found by the corpus run, task 6.1 of `lints`).
fn pp_boundary(map: &SourceMap, from: &Stmt, to: &Stmt) -> bool {
    if from.span.file != to.span.file {
        return false;
    }
    let file = map.file(from.span.file);
    // The lines strictly between the two, 0-based for `line_content` (`Stmt::line` is 1-based).
    (from.line..to.line.saturating_sub(1)).any(|line| {
        let Some((start, end)) = file.line_content(line) else {
            return false;
        };
        let text = file.bytes[start as usize..end as usize]
            .trim_ascii_start()
            .to_ascii_uppercase();
        [&b"$IF "[..], b"$ELSEIF ", b"$ELSE", b"$END IF", b"$ENDIF"]
            .iter()
            .any(|p| text.starts_with(p))
    })
}

/// `unreachable` (design D8): in each statement list, the statements after one that always leaves it, up to the
/// next label or line number. One warning per stretch, at its first statement in the main file. `$CONSOLE:ONLY`,
/// the only statement of the typed tree that the user does not write as a statement, does not start a stretch;
/// `DATA`, `DECLARE`, `CONST`, `TYPE` and a `DIM` with no allocation are no statements there at all.
fn unreachable(prog: &Program, map: &SourceMap, main: FileId, out: &mut Vec<Lint>) {
    each_list(prog, &mut |list| {
        // The statement that left, and whether its stretch has had its warning.
        let mut left: Option<(&Stmt, bool)> = None;
        for s in list {
            match (&s.kind, &mut left) {
                (StmtKind::Label(_), _) => left = None,
                (StmtKind::ConsoleOnly, _) => {}
                (kind, Some((from, _))) if pp_boundary(map, from, s) => {
                    left = leaves(kind).then_some((s, false));
                }
                (_, Some((from, given))) => {
                    if !*given && s.span.file == main {
                        let msg = format!(
                            "this code is never run: no label follows the {} on line {}",
                            keyword(map, from),
                            from.line
                        );
                        out.push((s.span, UNREACHABLE, msg));
                        *given = true;
                    }
                }
                (kind, None) => {
                    if leaves(kind) {
                        left = Some((s, false));
                    }
                }
            }
        }
    });
}

/// One point of a procedure's flow of control ([`Flow`]).
struct FlowNode<'p> {
    /// The jump, or the `EXIT SUB`, that stands here; `None` where paths only meet or part.
    stmt: Option<&'p Stmt>,
    /// The points that can follow. A label that a jump names is not among them ([`Flow::follow`] adds it), since
    /// its point may not have been made yet.
    next: Vec<usize>,
}

/// Where control can go in one procedure, for `gosub-no-return`. Each list is built from its last statement to its
/// first, so that the point after a statement is there before the statement. A statement that only goes on with the
/// next one has no point of its own.
struct Flow<'p> {
    nodes: Vec<FlowNode<'p>>,
    labels: HashMap<LabelId, usize>,
    /// The labels that a `GOSUB` or an `ON … GOSUB` names.
    routines: HashSet<LabelId>,
    /// The loops around the statement being built: the kind, the point after it, and the point of its next pass.
    loops: Vec<(LoopKind, usize, usize)>,
    /// The `SELECT`s around it: the point after it, and the point where the `CASE` being built goes on.
    selects: Vec<(usize, usize)>,
}

impl<'p> Flow<'p> {
    /// The end of the procedure.
    const END: usize = 0;

    fn new(body: &'p [Stmt]) -> Self {
        let mut flow = Flow {
            nodes: vec![FlowNode {
                stmt: None,
                next: Vec::new(),
            }],
            labels: HashMap::new(),
            routines: HashSet::new(),
            loops: Vec::new(),
            selects: Vec::new(),
        };
        flow.list(body, Self::END);
        flow
    }

    fn node(&mut self, stmt: Option<&'p Stmt>, next: Vec<usize>) -> usize {
        self.nodes.push(FlowNode { stmt, next });
        self.nodes.len() - 1
    }

    /// The point where `list` starts, when `after` follows it.
    fn list(&mut self, list: &'p [Stmt], after: usize) -> usize {
        list.iter().rev().fold(after, |after, s| self.stmt(s, after))
    }

    /// The body of a loop that `after` follows and whose next pass starts at `again`.
    fn loop_body(&mut self, kind: LoopKind, body: &'p [Stmt], after: usize, again: usize) -> usize {
        self.loops.push((kind, after, again));
        let start = self.list(body, again);
        self.loops.pop();
        start
    }

    /// The body of a `CASE` that goes on at `end`, in a `SELECT` that `after` follows.
    fn case_body(&mut self, body: &'p [Stmt], after: usize, end: usize) -> usize {
        self.selects.push((after, end));
        let start = self.list(body, end);
        self.selects.pop();
        start
    }

    /// The point where `s` starts, when `after` follows it.
    fn stmt(&mut self, s: &'p Stmt, after: usize) -> usize {
        match &s.kind {
            StmtKind::Label(l) => {
                let here = self.node(None, vec![after]);
                self.labels.insert(*l, here);
                here
            }
            // The routine is taken to come back here; whether it can leave is asked at its own label.
            StmtKind::Gosub(l) => {
                self.routines.insert(*l);
                after
            }
            StmtKind::OnJump {
                gosub: true, targets, ..
            } => {
                self.routines.extend(targets);
                after
            }
            StmtKind::OnJump { gosub: false, .. } => self.node(Some(s), vec![after]),
            StmtKind::Goto(_) | StmtKind::Exit => self.node(Some(s), Vec::new()),
            StmtKind::ExitLoop(kind) => {
                let found = self.loops.iter().rev().find(|(k, ..)| k == kind);
                found.map_or(after, |&(_, out, _)| out)
            }
            StmtKind::Continue => self.loops.last().map_or(after, |&(_, _, again)| again),
            StmtKind::ExitSelect { case } => {
                let found = self.selects.last();
                found.map_or(after, |&(out, end)| if *case { end } else { out })
            }
            StmtKind::If { branches, else_, .. } => {
                let mut next: Vec<usize> = branches.iter().map(|b| self.list(&b.body, after)).collect();
                next.push(else_.as_ref().map_or(after, |e| self.list(e, after)));
                self.node(None, next)
            }
            StmtKind::For { body, .. } => {
                let head = self.node(None, Vec::new());
                let start = self.loop_body(LoopKind::For, body, after, head);
                self.nodes[head].next = vec![start, after];
                head
            }
            StmtKind::While { cond, body, .. } => {
                let head = self.node(None, Vec::new());
                let start = self.loop_body(LoopKind::While, body, after, head);
                self.nodes[head].next = test_next(cond, false, start, after);
                head
            }
            StmtKind::Do { test, body, .. } => {
                // The point of the test, or of a `LOOP` that has none.
                let again = self.node(None, Vec::new());
                let start = self.loop_body(LoopKind::Do, body, after, again);
                self.nodes[again].next = match test {
                    Some(t) => test_next(&t.cond, t.until, start, after),
                    None => vec![start],
                };
                match test {
                    Some(t) if t.at == TestAt::Top => again,
                    _ => start,
                }
            }
            StmtKind::Select {
                every, cases, else_, ..
            } => {
                // Where the test of the next `CASE` stands, from the last `CASE` back.
                let mut rest = else_.as_ref().map_or(after, |e| self.case_body(e, after, after));
                // Where a `CASE` goes on: an `EVERYCASE` tests the next one, and after its last one no `CASE ELSE`
                // runs.
                let mut end = after;
                for c in cases.iter().rev() {
                    let start = self.case_body(&c.body, after, end);
                    rest = self.node(None, vec![start, rest]);
                    if *every {
                        end = rest;
                    }
                }
                rest
            }
            // An error may leave the `TRY` part anywhere, so its `CATCH` part can follow from the start. A jump out of
            // either part is followed to its target: the `FINALLY` part it goes through holds no `RETURN` and no jump
            // out.
            StmtKind::Try {
                body, catch, finally, ..
            } => {
                let after = finally.as_ref().map_or(after, |f| self.list(&f.stmts, after));
                let caught = catch.as_ref().map_or(after, |c| self.list(&c.stmts, after));
                let start = self.list(body, after);
                self.node(None, vec![start, caught])
            }
            // A new kind that holds a statement list or jumps must be followed above.
            StmtKind::Builtin { .. }
            | StmtKind::ConsoleOnly
            | StmtKind::MemGet { .. }
            | StmtKind::MemPut { .. }
            | StmtKind::MemFill { .. }
            | StmtKind::CollOp { .. }
            | StmtKind::ListArray { .. }
            | StmtKind::Assign { .. }
            | StmtKind::AssignPinned { .. }
            | StmtKind::CopyWhole { .. }
            | StmtKind::Allocate { .. }
            | StmtKind::Clear { .. }
            | StmtKind::Release { .. }
            | StmtKind::Reset(_)
            | StmtKind::EraseParam { .. }
            | StmtKind::CopyArray { .. }
            | StmtKind::ArrayCopy { .. }
            | StmtKind::Print { .. }
            | StmtKind::PrintUsing { .. }
            | StmtKind::Field { .. }
            | StmtKind::Lset { .. }
            | StmtKind::Write { .. }
            | StmtKind::Input { .. }
            | StmtKind::Read(_)
            | StmtKind::Restore(_)
            | StmtKind::End(_)
            | StmtKind::System(_)
            | StmtKind::Stop
            | StmtKind::Call { .. }
            | StmtKind::CallAbsolute { .. }
            | StmtKind::OnError(_)
            | StmtKind::Log { .. }
            | StmtKind::Resume(_)
            | StmtKind::Error(..)
            | StmtKind::Run(_)
            | StmtKind::PaletteUsing { .. }
            | StmtKind::Return(_)
            | StmtKind::OnEvent { .. }
            | StmtKind::Key(_) => {
                if leaves(&s.kind) {
                    // `RETURN`, and what ends or restarts the program: no `GOSUB` is left pending for the caller.
                    self.node(None, Vec::new())
                } else {
                    after
                }
            }
        }
    }

    /// The points that can follow `at`, with the labels its jump names.
    fn follow(&self, at: usize) -> Vec<usize> {
        let node = &self.nodes[at];
        let labels = match node.stmt.map(|s| &s.kind) {
            Some(StmtKind::Goto(l)) => std::slice::from_ref(l),
            Some(StmtKind::OnJump { targets, .. }) => targets,
            _ => &[],
        };
        let named = labels.iter().filter_map(|l| self.labels.get(l));
        node.next.iter().chain(named).copied().collect()
    }

    /// A shortest way from the label `from` out of the procedure with no `RETURN` on it: the `EXIT SUB` it ends at,
    /// `None` for the end of the procedure, and the last `GOTO` on it.
    fn way_out(&self, from: LabelId) -> Option<(Option<&'p Stmt>, Option<&'p Stmt>)> {
        let start = *self.labels.get(&from)?;
        let mut came_from = HashMap::from([(start, start)]);
        let mut queue = VecDeque::from([start]);
        while let Some(at) = queue.pop_front() {
            let exit = self.nodes[at].stmt.filter(|s| matches!(s.kind, StmtKind::Exit));
            if at == Self::END || exit.is_some() {
                let mut back = at;
                while back != start {
                    back = came_from[&back];
                    let goto = self.nodes[back].stmt.filter(|s| matches!(s.kind, StmtKind::Goto(_)));
                    if goto.is_some() {
                        return Some((exit, goto));
                    }
                }
                return Some((exit, None));
            }
            for next in self.follow(at) {
                if let Entry::Vacant(e) = came_from.entry(next) {
                    e.insert(at);
                    queue.push_back(next);
                }
            }
        }
        None
    }
}

/// The points after a loop's test: `start` for another pass, `after` for none. A test that is a number written out,
/// as in `WHILE 1`, always goes the same way.
fn test_next(cond: &Expr, until: bool, start: usize, after: usize) -> Vec<usize> {
    fn number(e: &Expr) -> Option<i64> {
        if let ExprKind::Int(n) = &e.kind {
            Some(*n)
        } else if let ExprKind::Convert { from, .. }
        | ExprKind::Unary {
            op: UnOp::Neg,
            operand: from,
        } = &e.kind
        {
            // The sign does not change whether it is zero.
            number(from)
        } else {
            None
        }
    }
    match number(cond) {
        Some(n) if (n != 0) != until => vec![start],
        Some(_) => vec![after],
        None => vec![start, after],
    }
}

/// `gosub-no-return`: a `GOSUB` routine of a SUB or FUNCTION from which a path leads out of the procedure without a
/// `RETURN`. The program has one `GOSUB` stack, so the entry stays on it, and the caller's next `RETURN` takes it
/// (`DIVERGENCES-QB45.md` Q-018). BASIC does not mark where a routine ends, so a `GOTO` is followed and only leaving
/// the procedure counts. One warning per routine, at its label.
fn gosub_no_return(prog: &Program, map: &SourceMap) -> Vec<Lint> {
    let mut out = Vec::new();
    let flows: Vec<Flow> = prog.procs.iter().map(|p| Flow::new(&p.stmts)).collect();
    for (_, s) in prog.symbols.iter() {
        let SymbolKind::Label(l) = s.kind else { continue };
        let Some(p) = prog.label(l).proc else { continue };
        let flow = &flows[p.0 as usize];
        if !flow.routines.contains(&l) {
            continue;
        }
        let Some((exit, goto)) = flow.way_out(l) else { continue };
        let proc = prog.proc(p);
        let end = match (exit, &proc.kind) {
            (Some(s), _) => format!("{} on line {}", keyword(map, s), s.line),
            (None, ProcKind::Sub) => format!("END SUB on line {}", proc.end_line),
            (None, ProcKind::Function(_)) => format!("END FUNCTION on line {}", proc.end_line),
        };
        let through = goto.map_or(String::new(), |g| format!(", by the GOTO on line {},", g.line));
        let msg = format!(
            "the GOSUB routine `{}` can reach the {end}{through} without a RETURN: its GOSUB then stays pending, and a \
             later RETURN in the caller can stop with \"RETURN without GOSUB\"",
            written(map, s.def)
        );
        out.push((s.def, GOSUB_NO_RETURN, msg));
    }
    out
}

/// Whether a label has the form of an operation on a list or a map: `cities.Clear: armies.Clear` is the label
/// `cities.Clear` and then a statement. The part before the first dot is a variable, and the last part an operation of
/// its type, or of any list or map where the variable is a record.
fn names_operation(prog: &Program, label: LabelId) -> bool {
    let l = prog.label(label);
    let Some((path, op)) = l.name.rsplit_once('.') else {
        return false;
    };
    let (root, inside) = path.split_once('.').map_or((path, false), |(r, _)| (r, true));
    let of = |owner| find_op(owner, op).is_some();
    prog.vars.iter().any(|v| {
        let seen = match v.storage {
            Storage::Main => true,
            Storage::Static(p) | Storage::Local(p) | Storage::Param(p) | Storage::Result(p) => l.proc == Some(p),
        };
        seen && v.name == root
            && if inside {
                matches!(v.ty, Ty::User(_) | Ty::Ref { .. }) && (of(Owner::List) || of(Owner::Map))
            } else {
                matches!(v.ty, Ty::List(_)) && of(Owner::List) || matches!(v.ty, Ty::Map(_)) && of(Owner::Map)
            }
    })
}

/// `unused-label` (design D6): a named label whose symbol has no use. A label is entered in pass 1, so its
/// definition is the symbol's `def` and every use is a `ref`. Line numbers are never reported, nor a label named
/// in a skipped `$IF` branch.
fn unused_labels(prog: &Program, map: &SourceMap, inactive: &HashSet<String>, out: &mut Vec<Lint>) {
    for (_, s) in prog.symbols.iter() {
        if let SymbolKind::Label(l) = s.kind
            && prog.label(l).line_number.is_none()
            && s.refs.is_empty()
            && !in_inactive(map, s.def, inactive)
        {
            let name = written(map, s.def);
            let msg = if names_operation(prog, l) {
                format!(
                    "`{name}:` at the start of a line is a label, which is never used: write `{name}` on a line of its \
                     own, without the `:`"
                )
            } else {
                format!("label `{name}` is never used")
            };
            out.push((s.def, UNUSED_LABEL, msg));
        }
    }
}
