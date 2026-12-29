//! `--dump typed`: one node per line, indented, with its type (FreeBASIC lesson L8: assertions on types).

use crate::{
    Arg, ArrayRef, CaseItem, ErrorHandler, Event, Expr, ExprKind, FieldId, Handler, InputSource, KeyForm, MemValue,
    Place, PrintItem, PrintTo, ProcKind, Program, Reference, Resume, Shape, StartBounds, Stmt, StmtArg, StmtKind,
    Storage, Ty, UsingValue, VarId,
};

use qb64rust_base::show_bytes;
use std::fmt::Write as _;

/// The main module's statements and labels, then each procedure: its header, its variables by storage class, its
/// statements. Variables other than main-module ones are shown with their storage (`A (param)`).
pub fn dump_typed(p: &Program) -> String {
    let mut out = String::new();
    // The user types and the arrays first, when there are any.
    for t in &p.types {
        writeln!(out, "TYPE {}", t.name).unwrap();
        for m in &t.members {
            // A member array with its bounds.
            let bounds = if m.is_array() {
                let dims: Vec<String> = m.bounds.iter().map(|(l, u)| format!("{l} TO {u}")).collect();
                format!("({})", dims.join(", "))
            } else {
                String::new()
            };
            writeln!(out, "  {}:{}{bounds}", m.name, ty(p, m.ty)).unwrap();
        }
    }
    for (i, v) in p.vars.iter().enumerate() {
        let name = var_name(p, VarId(qb64rust_base::to_u32(i)));
        match &v.shape {
            Shape::Scalar => {}
            Shape::Static { bounds } => {
                let dims: Vec<String> = bounds.iter().map(|(l, u)| format!("{l} TO {u}")).collect();
                writeln!(out, "ARRAY {name}:{}({})", ty(p, v.ty), dims.join(", ")).unwrap();
            }
            Shape::Dynamic { dims, at_start } => {
                let dims = match dims {
                    Some(1) => "1 dimension".to_string(),
                    Some(n) => format!("{n} dimensions"),
                    None => "dimensions not known".to_string(),
                };
                let mut read = String::new();
                let start = match at_start {
                    None => String::new(),
                    Some(StartBounds::Values(bounds)) => {
                        let dims: Vec<String> = bounds.iter().map(|(l, u)| format!("{l} TO {u}")).collect();
                        format!(", allocated at the start ({})", dims.join(", "))
                    }
                    // Bounds read when the start code allocates the array: each lower and upper bound below.
                    Some(StartBounds::Read(bounds)) => {
                        for (l, u) in bounds {
                            expr(p, l, 1, &mut read);
                            expr(p, u, 1, &mut read);
                        }
                        ", allocated at the start (read)".to_string()
                    }
                };
                // An array parameter stands for the array passed, static or dynamic.
                let kind = if matches!(v.storage, Storage::Param(_)) {
                    "passed"
                } else {
                    "dynamic"
                };
                writeln!(out, "ARRAY {name}:{} {kind}, {dims}{start}", ty(p, v.ty)).unwrap();
                out.push_str(&read);
            }
        }
    }
    // The program's data, when there is any: one item per line, a quoted one in quotes.
    for (i, item) in p.data.iter().enumerate() {
        let q = if item.quoted { "\"" } else { "" };
        writeln!(out, "DATA {i}: {q}{}{q}", show_bytes(&item.text)).unwrap();
    }
    // The `DECLARE LIBRARY` blocks: the form and the names as written.
    for (i, lib) in p.libraries.iter().enumerate() {
        let names: Vec<String> = lib.names.iter().map(|n| format!(" \"{}\"", n.text)).collect();
        writeln!(out, "LIBRARY {i} {:?}{}", lib.kind, names.concat()).unwrap();
    }
    stmts(p, &p.stmts, 0, &mut out);
    for (i, proc) in p.procs.iter().enumerate() {
        match proc.kind {
            ProcKind::Sub => writeln!(out, "SUB {}", proc.name).unwrap(),
            ProcKind::Function(t) => writeln!(out, "FUNCTION {} : {}", proc.name, ty(p, t)).unwrap(),
        }
        if let Some(e) = &proc.external {
            let byval: Vec<&str> = e.byval.iter().map(|&b| if b { "byval" } else { "ref" }).collect();
            writeln!(
                out,
                "  external {} of LIBRARY {} ({})",
                e.c_name,
                e.library.0,
                byval.join(", ")
            )
            .unwrap();
        }
        for v in &p.vars {
            let class = match v.storage {
                Storage::Param(q) if q.0 as usize == i => "param",
                Storage::Result(q) if q.0 as usize == i => "result",
                Storage::Static(q) if q.0 as usize == i => "static",
                Storage::Local(q) if q.0 as usize == i => "local",
                // Variables of other procedures and of the main module.
                Storage::Main | Storage::Static(_) | Storage::Local(_) | Storage::Param(_) | Storage::Result(_) => {
                    continue;
                }
            };
            let parens = if class == "param" && v.is_array() { "()" } else { "" };
            writeln!(out, "  {class} {}{parens}:{}", v.name, ty(p, v.ty)).unwrap();
        }
        stmts(p, &proc.stmts, 0, &mut out);
    }
    out
}

/// A variable's name, with its storage class unless it is a main-module variable.
fn var_name(p: &Program, id: VarId) -> String {
    let v = p.var(id);
    let class = match v.storage {
        Storage::Main => return v.name.clone(),
        Storage::Static(_) => "static",
        Storage::Local(_) => "local",
        Storage::Param(_) => "param",
        Storage::Result(_) => "result",
    };
    format!("{} ({class})", v.name)
}

/// A place as text: `X`, `X(…)` for an element (its indexes are printed by [`indexes`]), `X()` for the first
/// element of a whole array taken as a value, `P.M` for a member, `(…).F` for a field of a shared record (the
/// reference is printed as an index is).
fn place_text(p: &Program, place: &Place) -> String {
    match place {
        Place::Var(v) => var_name(p, *v),
        Place::Element { array, index } if index.is_empty() => format!("{}()", array_text(p, array)),
        Place::Element { array, .. } => format!("{}(…)", array_text(p, array)),
        Place::Member { base, member } => {
            let m = &p.member(p.place_ty(base), *member).name;
            format!("{}.{m}", place_text(p, base))
        }
        Place::Item { base, .. } => format!("{}[…]", place_text(p, base)),
        Place::Field { record, field } => format!("(…).{}", field_name(p, record.ty, *field)),
    }
}

/// The name of a field of the shared record type `t`, as its block spells it.
fn field_name(p: &Program, t: Ty, field: FieldId) -> &str {
    let Ty::Ref { id, .. } = t else {
        unreachable!("a field of a value that is no reference")
    };
    &p.ref_type(id).fields[field.0 as usize].name
}

/// An array as text: `X`, or `P.M` for a member array.
fn array_text(p: &Program, array: &ArrayRef) -> String {
    match array {
        ArrayRef::Var(v) => var_name(p, *v),
        ArrayRef::Member { base, member } => {
            let m = &p.member(p.place_ty(base), *member).name;
            format!("{}.{m}", place_text(p, base))
        }
    }
}

/// The block, the offset and (`_MEMFILL`) the number of bytes of a statement of memory blocks, under its line.
fn mem_parts(p: &Program, block: &Place, offset: &Expr, bytes: Option<&Expr>, d: usize, out: &mut String) {
    let pad = "  ".repeat(d + 1);
    writeln!(out, "{pad}block {}", place_text(p, block)).unwrap();
    indexes(p, block, d + 2, out);
    writeln!(out, "{pad}offset").unwrap();
    expr(p, offset, d + 2, out);
    if let Some(b) = bytes {
        writeln!(out, "{pad}bytes").unwrap();
        expr(p, b, d + 2, out);
    }
}

/// What `_MEMPUT` writes or `_MEMFILL` fills with, under its line.
fn mem_value(p: &Program, value: &MemValue, d: usize, out: &mut String) {
    let pad = "  ".repeat(d + 1);
    match value {
        MemValue::Typed { value, ty: t } => {
            writeln!(out, "{pad}as {}", ty(p, *t)).unwrap();
            expr(p, value, d + 2, out);
        }
        MemValue::Bytes(of) => {
            let t = ty(p, reference_ty(p, of));
            writeln!(out, "{pad}bytes of {} : {t}", reference_text(p, of)).unwrap();
            for i in of.indexes() {
                expr(p, i, d + 2, out);
            }
        }
        MemValue::Str(s) => {
            writeln!(out, "{pad}string").unwrap();
            expr(p, s, d + 2, out);
        }
    }
}

/// The type of what a reference names: a place's, an array's elements'.
fn reference_ty(p: &Program, of: &Reference) -> Ty {
    match of {
        Reference::Place(place) => p.place_ty(place),
        Reference::Array(array) => p.array_ty(array),
    }
}

/// What `_MEM`, `_MEMELEMENT` and `_OFFSET` name as text: a place, or an array as a whole with `()`.
fn reference_text(p: &Program, of: &Reference) -> String {
    match of {
        Reference::Place(place) => place_text(p, place),
        Reference::Array(array) => format!("{}()", array_text(p, array)),
    }
}

/// The indexes of the elements on the way to a place, outermost first, each at `depth`.
fn indexes(p: &Program, place: &Place, depth: usize, out: &mut String) {
    for e in place.indexes() {
        expr(p, e, depth, out);
    }
}

fn args(p: &Program, args: &[Arg], depth: usize, out: &mut String) {
    let pad = "  ".repeat(depth);
    for a in args {
        match a {
            Arg::Ref(place) | Arg::Item(place) => {
                let t = ty(p, p.place_ty(place));
                let how = if matches!(a, Arg::Item(_)) { "item" } else { "ref" };
                writeln!(out, "{pad}{how} {} : {t}", place_text(p, place)).unwrap();
                indexes(p, place, depth + 1, out);
            }
            Arg::Temp(e, _) => {
                writeln!(out, "{pad}temp").unwrap();
                expr(p, e, depth + 1, out);
            }
            Arg::Value(e) => {
                writeln!(out, "{pad}value").unwrap();
                expr(p, e, depth + 1, out);
            }
            Arg::Null => writeln!(out, "{pad}null").unwrap(),
            Arg::Array(a) => {
                let t = ty(p, p.array_ty(a));
                writeln!(out, "{pad}array {}() : {t}", array_text(p, a)).unwrap();
                for e in a.indexes() {
                    expr(p, e, depth + 1, out);
                }
            }
        }
    }
}

/// Where a `PRINT` goes, as the words after the statement's name.
fn print_to(to: &PrintTo) -> &'static str {
    match to {
        PrintTo::Screen => "",
        PrintTo::File(_) => " to a file",
        PrintTo::Printer => " to the printer",
    }
}

fn ending(newline: bool) -> &'static str {
    if newline { " newline" } else { "" }
}

/// The items of a `PRINT` or `WRITE` at nesting depth `d`, each under its heading.
fn print_items(p: &Program, items: &[PrintItem], d: usize, out: &mut String) {
    let pad = "  ".repeat(d);
    for i in items {
        match i {
            PrintItem::Str(e) => {
                writeln!(out, "{pad}  Str").unwrap();
                expr(p, e, d + 2, out);
            }
            PrintItem::Num(e) => {
                writeln!(out, "{pad}  Num").unwrap();
                expr(p, e, d + 2, out);
            }
            PrintItem::Zone => writeln!(out, "{pad}  Zone").unwrap(),
        }
    }
}

/// The statements at nesting depth `d`: each is `line N: …` indented by `d` steps, its parts one step deeper, and
/// the statements of a block's bodies at `d + 1` under a heading (`Then`, `ElseIf`, `Else`, `Body`).
fn stmts(p: &Program, list: &[Stmt], d: usize, out: &mut String) {
    let pad = "  ".repeat(d);
    for s in list {
        // A statement below `$CHECKING:OFF` is marked as such (design D3 of `m4-handlers-logging-checking`).
        let unchecked = if s.checked { "" } else { "unchecked " };
        let line = |out: &mut String, text: &str| writeln!(out, "{pad}line {}: {unchecked}{text}", s.line).unwrap();
        let heading = |out: &mut String, text: &str| writeln!(out, "{pad}  {text}").unwrap();
        match &s.kind {
            StmtKind::Label(l) => line(out, &format!("Label {}", p.label(*l).name)),
            StmtKind::Goto(l) => line(out, &format!("Goto {}", p.label(*l).name)),
            StmtKind::Gosub(l) => line(out, &format!("Gosub {}", p.label(*l).name)),
            StmtKind::Return(None) => line(out, "Return"),
            StmtKind::Return(Some(l)) => line(out, &format!("Return {}", p.label(*l).name)),
            StmtKind::ConsoleOnly => line(out, "ConsoleOnly"),
            StmtKind::MemGet { block, offset, target } => {
                line(out, "MemGet");
                mem_parts(p, block, offset, None, d, out);
                let t = ty(p, reference_ty(p, target));
                heading(out, &format!("into {} : {t}", reference_text(p, target)));
                for i in target.indexes() {
                    expr(p, i, d + 2, out);
                }
            }
            StmtKind::ListArray { place, to_array, array } => {
                let op = if *to_array { "ToArray" } else { "FromArray" };
                line(
                    out,
                    &format!("CollOp {op} {} {}()", place_text(p, place), p.var(*array).name),
                );
                if place.has_element() || place.has_item() {
                    heading(out, "Index");
                    indexes(p, place, d + 2, out);
                }
            }
            StmtKind::CollOp { place, op, args } => {
                line(out, &format!("CollOp {op:?} {}", place_text(p, place)));
                if place.has_element() || place.has_item() {
                    heading(out, "Index");
                    indexes(p, place, d + 2, out);
                }
                for a in args {
                    expr(p, a, d + 1, out);
                }
            }
            StmtKind::MemPut { block, offset, value } => {
                line(out, "MemPut");
                mem_parts(p, block, offset, None, d, out);
                mem_value(p, value, d, out);
            }
            StmtKind::MemFill {
                block,
                offset,
                bytes,
                value,
            } => {
                line(out, "MemFill");
                mem_parts(p, block, offset, Some(bytes), d, out);
                mem_value(p, value, d, out);
            }
            StmtKind::End(code) | StmtKind::System(code) => {
                line(
                    out,
                    if matches!(s.kind, StmtKind::End(_)) {
                        "End"
                    } else {
                        "System"
                    },
                );
                if let Some(code) = code {
                    expr(p, code, d + 1, out);
                }
            }
            StmtKind::Stop => line(out, "Stop"),
            StmtKind::Exit => line(out, "Exit"),
            StmtKind::ExitLoop(k) => line(out, &format!("Exit {k:?}")),
            StmtKind::Continue => line(out, "Continue"),
            StmtKind::ExitSelect { case } => line(out, if *case { "Exit Case" } else { "Exit Select" }),
            StmtKind::OnError(ErrorHandler::Set(Some(l))) => line(out, &format!("OnError {}", p.label(*l).name)),
            StmtKind::OnError(ErrorHandler::Set(None)) => line(out, "OnError 0"),
            StmtKind::OnError(ErrorHandler::New(l)) => line(out, &format!("OnError _NEWHANDLER {}", p.label(*l).name)),
            StmtKind::OnError(ErrorHandler::Last) => line(out, "OnError _LASTHANDLER"),
            StmtKind::Resume(r) => {
                let to = match r {
                    Resume::Retry => "Retry".to_string(),
                    Resume::Next => "Next".to_string(),
                    Resume::To(l) => format!("To {}", p.label(*l).name),
                };
                line(out, &format!("Resume {to}"));
            }
            StmtKind::Error(code, message) => {
                line(out, "Error");
                expr(p, code, d + 1, out);
                if let Some(m) = message {
                    expr(p, m, d + 1, out);
                }
            }
            StmtKind::Run(crate::RunTarget::Restart) => line(out, "Run"),
            StmtKind::Run(crate::RunTarget::Label(l)) => line(out, &format!("Run {}", p.label(*l).name)),
            StmtKind::Run(crate::RunTarget::File(f)) => {
                line(out, "Run file");
                expr(p, f, d + 1, out);
            }
            StmtKind::PaletteUsing { array, index, bits } => {
                line(out, &format!("PaletteUsing {} {bits}", p.var(*array).name));
                for i in index {
                    expr(p, i, d + 1, out);
                }
            }
            StmtKind::Log { level, msg } => {
                line(out, &format!("Log {level:?}"));
                expr(p, msg, d + 1, out);
            }
            StmtKind::Call { proc, args: a } => {
                line(out, &format!("Call {}", p.proc(*proc).name));
                args(p, a, d + 1, out);
            }
            StmtKind::CallAbsolute { args: a, offset } => {
                line(out, "CallAbsolute");
                for arg in a {
                    match arg {
                        crate::AbsArg::Address(e) => expr(p, e, d + 1, out),
                        crate::AbsArg::Value(e, _) => {
                            heading(out, "value");
                            expr(p, e, d + 2, out);
                        }
                    }
                }
                expr(p, offset, d + 1, out);
            }
            StmtKind::Builtin { id, args: a } => {
                line(out, &format!("Builtin {}", id.get().name.to_ascii_uppercase()));
                for arg in a {
                    match arg {
                        StmtArg::Value(e) => expr(p, e, d + 1, out),
                        StmtArg::Place(place) => {
                            let t = ty(p, p.place_ty(place));
                            heading(out, &format!("place {} : {t}", place_text(p, place)));
                            indexes(p, place, d + 2, out);
                        }
                        StmtArg::Block { array, index } => {
                            let from = if index.is_empty() { "whole" } else { "from an element" };
                            heading(out, &format!("bytes of {} ({from})", var_name(p, *array)));
                            for i in index {
                                expr(p, i, d + 2, out);
                            }
                        }
                        StmtArg::Bytes(place) => {
                            let t = ty(p, p.place_ty(place));
                            heading(out, &format!("bytes of place {} : {t}", place_text(p, place)));
                            indexes(p, place, d + 2, out);
                        }
                        StmtArg::Rest(place) => {
                            let t = ty(p, p.place_ty(place));
                            heading(out, &format!("bytes from {} : {t}", place_text(p, place)));
                            indexes(p, place, d + 2, out);
                        }
                        StmtArg::Word(w) => heading(out, &format!("word {w}")),
                        StmtArg::Absent => heading(out, "(absent)"),
                    }
                }
            }
            StmtKind::CopyWhole { from, to } => {
                let t = ty(p, p.place_ty(to));
                let text = format!("CopyWhole {}:{t} <- {}", place_text(p, to), place_text(p, from));
                line(out, &text);
                for (side, place) in [("To", to), ("From", from)] {
                    if place.has_element() {
                        heading(out, &format!("{side} index"));
                        indexes(p, place, d + 2, out);
                    }
                }
            }
            StmtKind::AssignPinned { pins, place, value } => {
                line(out, "AssignPinned");
                for (v, e) in pins {
                    heading(out, &format!("Pin {}", var_name(p, *v)));
                    expr(p, e, d + 2, out);
                }
                let t = ty(p, p.place_ty(place));
                heading(out, &format!("Assign {}:{t}", place_text(p, place)));
                expr(p, value, d + 2, out);
            }
            StmtKind::Assign { place, value } => {
                let t = ty(p, p.place_ty(place));
                line(out, &format!("Assign {}:{t}", place_text(p, place)));
                if place.has_element() {
                    heading(out, "Index");
                    indexes(p, place, d + 2, out);
                    heading(out, "Value");
                    expr(p, value, d + 2, out);
                } else {
                    expr(p, value, d + 1, out);
                }
            }
            StmtKind::Allocate {
                array,
                bounds,
                mode,
                join,
            } => {
                let t = ty(p, p.array_ty(array));
                let joined = match join {
                    crate::Join::None => String::new(),
                    crate::Join::First => ", with the next statement".to_string(),
                    crate::Join::Before(n) => format!(", before part {n} of the next statement"),
                };
                line(
                    out,
                    &format!("Allocate {}:{t} ({mode:?}{joined})", array_text(p, array)),
                );
                let index = array.indexes();
                if !index.is_empty() {
                    heading(out, "Index");
                    for e in index {
                        expr(p, e, d + 2, out);
                    }
                }
                for (lower, upper) in bounds {
                    heading(out, "Lower");
                    expr(p, lower, d + 2, out);
                    heading(out, "Upper");
                    expr(p, upper, d + 2, out);
                }
            }
            StmtKind::Clear { array, join } => {
                let t = ty(p, p.array_ty(array));
                let joined = if *join == crate::Join::First {
                    " (with the next statement)"
                } else {
                    ""
                };
                line(out, &format!("Clear {}:{t}{joined}", array_text(p, array)));
                for e in array.indexes() {
                    expr(p, e, d + 1, out);
                }
            }
            StmtKind::Release { array, join } => {
                let t = ty(p, p.array_ty(array));
                let joined = if *join == crate::Join::First {
                    " (with the next statement)"
                } else {
                    ""
                };
                line(out, &format!("Release {}:{t}{joined}", array_text(p, array)));
                for e in array.indexes() {
                    expr(p, e, d + 1, out);
                }
            }
            StmtKind::CopyArray { from, to } => {
                let t = ty(p, p.array_ty(to));
                line(
                    out,
                    &format!("CopyArray {} -> {}:{t}", array_text(p, from), array_text(p, to)),
                );
                for (side, array) in [("To", to), ("From", from)] {
                    if !array.indexes().is_empty() {
                        heading(out, &format!("{side} index"));
                        for e in array.indexes() {
                            expr(p, e, d + 2, out);
                        }
                    }
                }
            }
            StmtKind::ArrayCopy {
                from,
                to,
                ranges,
                starts,
            } => {
                let t = ty(p, p.array_ty(to));
                line(
                    out,
                    &format!("ArrayCopy {} -> {}:{t}", array_text(p, from), array_text(p, to)),
                );
                for (side, array) in [("From", from), ("To", to)] {
                    if !array.indexes().is_empty() {
                        heading(out, &format!("{side} index"));
                        for e in array.indexes() {
                            expr(p, e, d + 2, out);
                        }
                    }
                }
                for (lower, upper) in ranges {
                    heading(out, "range");
                    expr(p, lower, d + 2, out);
                    expr(p, upper, d + 2, out);
                }
                for start in starts {
                    heading(out, "start");
                    expr(p, start, d + 2, out);
                }
            }
            StmtKind::Reset(v) => {
                let t = ty(p, p.var(*v).ty);
                line(out, &format!("Reset {}:{t}", var_name(p, *v)));
            }
            StmtKind::EraseParam { array } => {
                let t = ty(p, p.var(*array).ty);
                line(out, &format!("EraseParam {}:{t}", var_name(p, *array)));
            }
            StmtKind::Print { to, items, newline } => {
                line(out, &format!("Print{}{}", print_to(to), ending(*newline)));
                if let PrintTo::File(n) = to {
                    heading(out, "File");
                    expr(p, n, d + 2, out);
                }
                print_items(p, items, d, out);
            }
            StmtKind::PrintUsing {
                to,
                before,
                format,
                values,
                newline,
            } => {
                line(out, &format!("PrintUsing{}{}", print_to(to), ending(*newline)));
                if let PrintTo::File(n) = to {
                    heading(out, "File");
                    expr(p, n, d + 2, out);
                }
                print_items(p, before, d, out);
                heading(out, "Format");
                expr(p, format, d + 2, out);
                for v in values {
                    match v {
                        UsingValue::Str(e) => {
                            heading(out, "Str");
                            expr(p, e, d + 2, out);
                        }
                        UsingValue::Num { value, as_ } => {
                            heading(out, &format!("Num as {}", ty(p, *as_)));
                            expr(p, value, d + 2, out);
                        }
                        UsingValue::Blanks(e) => {
                            heading(out, "Blanks");
                            expr(p, e, d + 2, out);
                        }
                    }
                }
            }
            StmtKind::Field { file, parts } => {
                line(out, "Field");
                heading(out, "File");
                expr(p, file, d + 2, out);
                for (place, width) in parts {
                    let t = ty(p, p.place_ty(place));
                    heading(out, &format!("place {} : {t}", place_text(p, place)));
                    indexes(p, place, d + 2, out);
                    heading(out, "Width");
                    expr(p, width, d + 2, out);
                }
            }
            StmtKind::Lset { right, target, value } => {
                let t = ty(p, p.place_ty(target));
                let word = if *right { "Rset" } else { "Lset" };
                line(out, &format!("{word} {} : {t}", place_text(p, target)));
                indexes(p, target, d + 1, out);
                expr(p, value, d + 1, out);
            }
            StmtKind::Write { to, items, newline } => {
                let file = if to.is_some() { " to a file" } else { "" };
                line(out, &format!("Write{file}{}", ending(*newline)));
                if let Some(n) = to {
                    heading(out, "File");
                    expr(p, n, d + 2, out);
                }
                print_items(p, items, d, out);
            }
            StmtKind::Input {
                from,
                line: whole,
                targets,
            } => {
                let word = if *whole { "LineInput" } else { "Input" };
                match from {
                    InputSource::File(n) => {
                        line(out, &format!("{word} from a file"));
                        heading(out, "File");
                        expr(p, n, d + 2, out);
                    }
                    InputSource::Console { prompt, question, stay } => {
                        let prompt = match prompt {
                            Some(text) => format!(" prompt \"{}\"", show_bytes(text)),
                            None => String::new(),
                        };
                        let question = if *question { " question" } else { "" };
                        let stay = if *stay { " stay" } else { "" };
                        line(out, &format!("{word} from the console{prompt}{question}{stay}"));
                    }
                }
                for place in targets {
                    let t = ty(p, p.place_ty(place));
                    heading(out, &format!("target {} : {t}", place_text(p, place)));
                    indexes(p, place, d + 2, out);
                }
            }
            StmtKind::Read(targets) => {
                line(out, "Read");
                for place in targets {
                    let t = ty(p, p.place_ty(place));
                    heading(out, &format!("target {} : {t}", place_text(p, place)));
                    indexes(p, place, d + 2, out);
                }
            }
            StmtKind::Restore(None) => line(out, "Restore"),
            StmtKind::Restore(Some(l)) => {
                let l = p.label(*l);
                line(out, &format!("Restore {} (item {})", l.name, l.data_at));
            }
            StmtKind::If {
                branches,
                else_,
                end_line,
            } => {
                line(out, &format!("If (END IF line {end_line})"));
                for (i, b) in branches.iter().enumerate() {
                    heading(
                        out,
                        &format!("{} line {}", if i == 0 { "If" } else { "ElseIf" }, b.line),
                    );
                    stmts(p, &b.allocs, d + 2, out);
                    expr(p, &b.cond, d + 2, out);
                    stmts(p, &b.body, d + 2, out);
                }
                if let Some(body) = else_ {
                    heading(out, "Else");
                    stmts(p, body, d + 2, out);
                }
            }
            StmtKind::For {
                var,
                temp,
                start,
                end,
                step,
                exact,
                body,
                end_line,
                ..
            } => {
                line(
                    out,
                    &format!(
                        "For {}:{} counting{} in {} (NEXT line {end_line})",
                        place_text(p, var),
                        ty(p, p.place_ty(var)),
                        if *exact { " exactly" } else { "" },
                        ty(p, *temp)
                    ),
                );
                heading(out, "From");
                expr(p, start, d + 2, out);
                heading(out, "To");
                expr(p, end, d + 2, out);
                if let Some(step) = step {
                    heading(out, "Step");
                    expr(p, step, d + 2, out);
                }
                heading(out, "Body");
                stmts(p, body, d + 2, out);
            }
            StmtKind::Do {
                test, body, end_line, ..
            } => {
                line(out, &format!("Do (LOOP line {end_line})"));
                if let Some(t) = test {
                    let word = if t.until { "Until" } else { "While" };
                    heading(out, &format!("{word} at {:?}", t.at));
                    stmts(p, &t.allocs, d + 2, out);
                    expr(p, &t.cond, d + 2, out);
                }
                heading(out, "Body");
                stmts(p, body, d + 2, out);
            }
            StmtKind::While {
                cond, body, end_line, ..
            } => {
                line(out, &format!("While (WEND line {end_line})"));
                heading(out, "Cond");
                expr(p, cond, d + 2, out);
                heading(out, "Body");
                stmts(p, body, d + 2, out);
            }
            StmtKind::OnJump { value, gosub, targets } => {
                let names: Vec<&str> = targets.iter().map(|l| p.label(*l).name.as_str()).collect();
                let kw = if *gosub { "Gosub" } else { "Goto" };
                line(out, &format!("On{kw} {}", names.join(", ")));
                expr(p, value, d + 1, out);
            }
            StmtKind::OnEvent { event, handler } => {
                let target = match handler {
                    Handler::Label(l) => format!("Gosub {}", p.label(*l).name),
                    Handler::Sub { proc, .. } => format!("Sub {}", p.proc(*proc).name),
                };
                match event {
                    Event::Timer { number, seconds } => {
                        line(out, &format!("OnTimer {target}"));
                        if let Some(n) = number {
                            heading(out, "Number");
                            expr(p, n, d + 2, out);
                        }
                        heading(out, "Seconds");
                        expr(p, seconds, d + 2, out);
                    }
                    Event::Key { key } => {
                        line(out, &format!("OnKey {target}"));
                        heading(out, "Key");
                        expr(p, key, d + 2, out);
                    }
                    Event::Strig { button, controller } => {
                        line(out, &format!("OnStrig {target}"));
                        heading(out, "Button");
                        expr(p, button, d + 2, out);
                        if let Some(c) = controller {
                            heading(out, "Controller");
                            expr(p, c, d + 2, out);
                        }
                    }
                }
                if let Handler::Sub { arg: Some(a), .. } = handler {
                    heading(out, "Argument");
                    expr(p, a, d + 2, out);
                }
            }
            StmtKind::Key(form) => match form {
                KeyForm::On => line(out, "KeyOn"),
                KeyForm::Off => line(out, "KeyOff"),
                KeyForm::List => line(out, "KeyList"),
                KeyForm::Assign { number, text } => {
                    line(out, "KeyAssign");
                    expr(p, number, d + 1, out);
                    expr(p, text, d + 1, out);
                }
            },
            StmtKind::Select {
                selector,
                copied,
                every,
                cases,
                else_,
                end_line,
            } => {
                let kind = if *every { "SelectEveryCase" } else { "SelectCase" };
                let read = if *copied { "copied once" } else { "read at each test" };
                line(out, &format!("{kind}, selector {read} (END SELECT line {end_line})"));
                expr(p, selector, d + 2, out);
                for c in cases {
                    heading(out, &format!("Case line {}", c.line));
                    stmts(p, &c.allocs, d + 2, out);
                    for item in &c.items {
                        match item {
                            CaseItem::Is(op, v) => {
                                writeln!(out, "{pad}    Is {op:?}").unwrap();
                                expr(p, v, d + 3, out);
                            }
                            CaseItem::Range(low, high) => {
                                writeln!(out, "{pad}    Range").unwrap();
                                expr(p, low, d + 3, out);
                                expr(p, high, d + 3, out);
                            }
                        }
                    }
                    writeln!(out, "{pad}    Body").unwrap();
                    stmts(p, &c.body, d + 3, out);
                }
                if let Some(body) = else_ {
                    heading(out, "Else");
                    stmts(p, body, d + 2, out);
                }
            }
            StmtKind::Try {
                body,
                catch,
                finally,
                end_line,
            } => {
                line(out, &format!("Try (END TRY line {end_line})"));
                heading(out, "Body");
                stmts(p, body, d + 2, out);
                for (name, part) in [("Catch", catch), ("Finally", finally)] {
                    if let Some(part) = part {
                        heading(out, &format!("{name} line {}", part.line));
                        stmts(p, &part.stmts, d + 2, out);
                    }
                }
            }
        }
    }
}

/// A type's short name; a user type by its name (`T:PT`).
fn ty(p: &Program, t: Ty) -> String {
    match t {
        Ty::I8 => "I8".into(),
        Ty::U8 => "U8".into(),
        Ty::I16 => "I16".into(),
        Ty::U16 => "U16".into(),
        Ty::I32 => "I32".into(),
        Ty::U32 => "U32".into(),
        Ty::I64 => "I64".into(),
        Ty::U64 => "U64".into(),
        Ty::Off => "Off".into(),
        Ty::UOff => "UOff".into(),
        Ty::Bit { width, signed: true } => format!("Bit{width}"),
        Ty::Bit { width, signed: false } => format!("UBit{width}"),
        Ty::F32 => "F32".into(),
        Ty::F64 => "F64".into(),
        Ty::F80 => "F80".into(),
        Ty::Str => "Str".into(),
        Ty::FixedStr(n) => format!("Str*{n}"),
        Ty::User(id) => format!("T:{}", p.user_type(id).name),
        Ty::Enum(id) => format!("E:{}", p.enum_of(id).name),
        Ty::List(id) => format!("List<{}>", ty(p, p.list_item(id))),
        Ty::Map(id) => {
            let (k, v) = p.map_types(id);
            format!("Map<{},{}>", ty(p, k), ty(p, v))
        }
        Ty::Ref { id, nothing } => format!("Ref<{}{}>", p.ref_type(id).name, if nothing { "?" } else { "" }),
        Ty::Nothing => "Nothing".into(),
    }
}

fn expr(p: &Program, e: &Expr, depth: usize, out: &mut String) {
    let pad = "  ".repeat(depth);
    let types = if e.qb == e.ty {
        ty(p, e.ty)
    } else {
        format!("{} (qb {})", ty(p, e.ty), ty(p, e.qb))
    };
    match &e.kind {
        ExprKind::Int(v) => writeln!(out, "{pad}Int {v} : {types}").unwrap(),
        ExprKind::Float(t) => writeln!(out, "{pad}Float {t} : {types}").unwrap(),
        ExprKind::Str(s) => writeln!(out, "{pad}Str \"{}\" : {types}", show_bytes(s)).unwrap(),
        ExprKind::Load(Place::Var(id)) => writeln!(out, "{pad}Var {} : {types}", var_name(p, *id)).unwrap(),
        ExprKind::Load(place @ Place::Element { .. }) => {
            writeln!(out, "{pad}Element {} : {types}", place_text(p, place)).unwrap();
            indexes(p, place, depth + 1, out);
        }
        ExprKind::Load(place @ Place::Member { .. }) => {
            writeln!(out, "{pad}Member {} : {types}", place_text(p, place)).unwrap();
            indexes(p, place, depth + 1, out);
        }
        ExprKind::Load(place @ Place::Item { .. }) => {
            writeln!(out, "{pad}Item {} : {types}", place_text(p, place)).unwrap();
            indexes(p, place, depth + 1, out);
        }
        ExprKind::Load(place @ Place::Field { .. }) => {
            writeln!(out, "{pad}Field {} : {types}", place_text(p, place)).unwrap();
            indexes(p, place, depth + 1, out);
        }
        ExprKind::Bound { upper, array, dim } => {
            let word = if *upper { "UBound" } else { "LBound" };
            // The indexes on the way to a member array are not evaluated, and not shown.
            writeln!(out, "{pad}{word} {} : {types}", array_text(p, array)).unwrap();
            if let Some(d) = dim {
                expr(p, d, depth + 1, out);
            }
        }
        ExprKind::Address { word, of } => {
            writeln!(out, "{pad}{word:?} {} : {types}", place_text(p, of)).unwrap();
            indexes(p, of, depth + 1, out);
        }
        ExprKind::Block { array, index } => {
            writeln!(out, "{pad}Bytes {} : {types}", var_name(p, *array)).unwrap();
            for i in index {
                expr(p, i, depth + 1, out);
            }
        }
        ExprKind::MemOf { of, element, .. } => {
            let word = if *element { "MemElement" } else { "Mem" };
            writeln!(out, "{pad}{word} {} : {types}", reference_text(p, of)).unwrap();
            for i in of.indexes() {
                expr(p, i, depth + 1, out);
            }
        }
        ExprKind::AddressOf(of) => {
            writeln!(out, "{pad}AddressOf {} : {types}", reference_text(p, of)).unwrap();
            for i in of.indexes() {
                expr(p, i, depth + 1, out);
            }
        }
        ExprKind::MemRead { block, offset, of } => {
            writeln!(out, "{pad}MemRead {} as {} : {types}", place_text(p, block), ty(p, *of)).unwrap();
            indexes(p, block, depth + 1, out);
            expr(p, offset, depth + 1, out);
        }
        ExprKind::MemAt { offset, size } => {
            writeln!(out, "{pad}MemAt : {types}").unwrap();
            expr(p, offset, depth + 1, out);
            expr(p, size, depth + 1, out);
        }
        ExprKind::ArrayBytes(array) => {
            writeln!(out, "{pad}ArrayBytes {} : {types}", var_name(p, *array)).unwrap();
        }
        ExprKind::Allocated(array) => {
            writeln!(out, "{pad}Allocated {} : {types}", var_name(p, *array)).unwrap();
        }
        ExprKind::Convert { how, from } => {
            writeln!(out, "{pad}Convert {how:?} : {types}").unwrap();
            expr(p, from, depth + 1, out);
        }
        ExprKind::Binary { op, checked, lhs, rhs } => {
            let how = if *checked { " checked" } else { "" };
            writeln!(out, "{pad}Binary {op:?}{how} : {types}").unwrap();
            expr(p, lhs, depth + 1, out);
            expr(p, rhs, depth + 1, out);
        }
        ExprKind::Unary { op, operand } => {
            writeln!(out, "{pad}{op:?} : {types}").unwrap();
            expr(p, operand, depth + 1, out);
        }
        ExprKind::EnumLookup { id, op, arg } => {
            writeln!(out, "{pad}EnumLookup {op:?} {} : {types}", p.enum_of(*id).name).unwrap();
            expr(p, arg, depth + 1, out);
        }
        ExprKind::Text { op, text, at } => {
            writeln!(out, "{pad}Text {op:?} : {types}").unwrap();
            expr(p, text, depth + 1, out);
            if let Some(at) = at {
                expr(p, at, depth + 1, out);
            }
        }
        ExprKind::Concat(a, b) => {
            writeln!(out, "{pad}Concat : {types}").unwrap();
            expr(p, a, depth + 1, out);
            expr(p, b, depth + 1, out);
        }
        ExprKind::StrCompare { op, lhs, rhs } => {
            writeln!(out, "{pad}StrCompare {op:?} : {types}").unwrap();
            expr(p, lhs, depth + 1, out);
            expr(p, rhs, depth + 1, out);
        }
        ExprKind::Choice { condition, then, else_ } => {
            writeln!(out, "{pad}Choice : {types}").unwrap();
            expr(p, condition, depth + 1, out);
            expr(p, then, depth + 1, out);
            expr(p, else_, depth + 1, out);
        }
        ExprKind::Call { builtin, args: slots } => {
            writeln!(out, "{pad}Call {} : {types}", builtin.get().name.to_ascii_uppercase()).unwrap();
            for a in slots {
                match a {
                    Some(a) => expr(p, a, depth + 1, out),
                    None => writeln!(out, "{pad}  (absent)").unwrap(),
                }
            }
        }
        ExprKind::CallProc { proc, args: a } => {
            writeln!(out, "{pad}CallProc {} : {types}", p.proc(*proc).name).unwrap();
            args(p, a, depth + 1, out);
        }
        ExprKind::CollOp { place, op, args: a } => {
            writeln!(out, "{pad}CollOp {op:?} {} : {types}", place_text(p, place)).unwrap();
            for i in place.indexes() {
                expr(p, i, depth + 1, out);
            }
            for e in a {
                expr(p, e, depth + 1, out);
            }
        }
        ExprKind::ListLit { items, .. } => {
            writeln!(out, "{pad}ListLit : {types}").unwrap();
            for e in items {
                expr(p, e, depth + 1, out);
            }
        }
        ExprKind::Nothing => writeln!(out, "{pad}Nothing : {types}").unwrap(),
        ExprKind::New { fields, .. } => {
            writeln!(out, "{pad}New : {types}").unwrap();
            for (f, v) in fields {
                writeln!(out, "{pad}  {} =", field_name(p, e.ty, *f)).unwrap();
                expr(p, v, depth + 2, out);
            }
        }
        ExprKind::RefCompare { op, lhs, rhs } => {
            writeln!(out, "{pad}RefCompare {op:?} : {types}").unwrap();
            expr(p, lhs, depth + 1, out);
            expr(p, rhs, depth + 1, out);
        }
        ExprKind::Record(from) => {
            writeln!(out, "{pad}Record : {types}").unwrap();
            expr(p, from, depth + 1, out);
        }
    }
}
