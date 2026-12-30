//! The language server's semantic index (`qb64rust_lsp::index`, design D1 of `m5b-language-features`): `sema`'s
//! symbol table turned into plain data, with each symbol's hover text, written from the same facts as
//! `qb64rust_sema::dump_symbols`.

use qb64rust_base::{Diagnostics, FileId, Severity, SourceMap, Span, show_bytes, to_u32};
use qb64rust_lsp::index::{Body, Entry, EntryKind, FirstError, SymbolIndex};
use qb64rust_sema::SymbolKind;
use qb64rust_sema::consteval::Value;
use qb64rust_sema::{EnumId, ProcId, ProcKind, Program, RefId, Storage, Ty, TypeId, VarId};
use std::collections::HashMap;
use std::fmt::Write as _;

/// The index of a checked program (with or without errors): one entry per symbol of its table, in the table's order.
pub fn symbol_index(map: &SourceMap, p: &Program, diagnostics: &Diagnostics) -> SymbolIndex {
    let text = |s: Span| show_bytes(map.text(s));
    // The names as their definitions write them, for the texts that name another symbol.
    let mut procs: HashMap<ProcId, String> = HashMap::new();
    let mut vars: HashMap<VarId, String> = HashMap::new();
    let mut types: HashMap<TypeId, usize> = HashMap::new();
    let mut type_names: HashMap<TypeId, String> = HashMap::new();
    let mut members: HashMap<(TypeId, u32), String> = HashMap::new();
    // The shared record types: each one's entry.
    let mut refs: HashMap<RefId, usize> = HashMap::new();
    // The enums: each one's entry and its name as its `ENUM` line writes it.
    let mut enums: HashMap<EnumId, usize> = HashMap::new();
    let mut enum_names: HashMap<EnumId, String> = HashMap::new();
    for (i, (_, s)) in p.symbols.iter().enumerate() {
        match s.kind {
            SymbolKind::Proc(q) => {
                procs.insert(q, text(s.def));
            }
            SymbolKind::Var(v) => {
                vars.insert(v, text(s.def));
            }
            SymbolKind::Type(t) => {
                types.insert(t, i);
                type_names.insert(t, text(s.def));
            }
            SymbolKind::Member(t, m) => {
                members.insert((t, m.0), text(s.def));
            }
            SymbolKind::RefType(r) => {
                refs.insert(r, i);
            }
            SymbolKind::Enum(e) => {
                enums.insert(e, i);
                enum_names.insert(e, text(s.def));
            }
            SymbolKind::Label(_)
            | SymbolKind::Const(_)
            | SymbolKind::Field(..)
            | SymbolKind::EnumMember(..)
            | SymbolKind::Module(_)
            | SymbolKind::CollOp(..) => {}
        }
    }
    let enum_name = |e: EnumId| enum_names.get(&e).cloned().unwrap_or_else(|| p.enum_of(e).name.clone());
    let proc_name = |q: ProcId| procs.get(&q).cloned().unwrap_or_else(|| p.proc(q).name.clone());
    let proc_kind = |q: ProcId| match p.proc(q).kind {
        ProcKind::Sub => "SUB",
        ProcKind::Function(_) => "FUNCTION",
    };
    let in_proc = |q: ProcId| format!("`{} {}`", proc_kind(q), proc_name(q));
    let type_of = |t: Ty| match t {
        Ty::User(id) => types.get(&id).copied(),
        Ty::Enum(id) => enums.get(&id).copied(),
        Ty::Ref { id, .. } => refs.get(&id).copied(),
        _ => None,
    };
    // A user type as its `TYPE` line writes it, an enum as its `ENUM` line.
    let ty_name = |t: Ty| match t {
        Ty::User(id) => type_names.get(&id).cloned().unwrap_or_else(|| p.type_name(t)),
        Ty::Enum(id) => enum_name(id),
        _ => p.type_name(t),
    };

    let bodies: Vec<Body> = p
        .procs
        .iter()
        .enumerate()
        .map(|(i, q)| body(map, q, proc_name(ProcId(to_u32(i)))))
        .collect();
    let mut entries = Vec::new();
    // Each FUNCTION's entry, and each result variable's entry with its FUNCTION, to link the two.
    let mut proc_entries: HashMap<ProcId, usize> = HashMap::new();
    let mut results: Vec<(usize, ProcId)> = Vec::new();
    // Each variable's entry, for the arrays an enum declares.
    let var_entries: HashMap<VarId, usize> = p
        .symbols
        .iter()
        .enumerate()
        .filter_map(|(i, (_, s))| match s.kind {
            SymbolKind::Var(v) => Some((v, i)),
            _ => None,
        })
        .collect();
    // The module of each module file, by its `MODULE` line (OpenSpec change `modules`): a name declared there
    // belongs to that module, not to the main module.
    let module_files: HashMap<FileId, String> = p
        .module_names
        .iter()
        .filter(|n| !n.alias)
        .map(|n| (n.file, format!("module `{}`", n.name)))
        .collect();
    for (_, s) in p.symbols.iter() {
        let name = text(s.def);
        let module = module_files
            .get(&s.def.file)
            .filter(|_| !matches!(s.kind, SymbolKind::Module(_)));
        let main_module = module.cloned().unwrap_or_else(|| "the main module".to_string());
        let (kind, detail, scope, shared, user_type) = match s.kind {
            SymbolKind::Var(v) => {
                let var = p.var(v);
                let shape = if var.is_array() { "()" } else { "" };
                let (scope, place) = match var.storage {
                    Storage::Main if p.shared.contains(&v) => (None, format!("Shared by {main_module}.")),
                    Storage::Main => (None, format!("In {main_module}.")),
                    Storage::Static(q) => (Some(q), format!("Static in {}.", in_proc(q))),
                    // The copy a procedure takes of an argument is its parameter (OpenSpec change
                    // `parameter-passing`, design 5).
                    Storage::Local(q) if p.proc(q).copied.iter().any(|&(_, l)| l == v) => {
                        (Some(q), format!("Parameter of {}.", in_proc(q)))
                    }
                    Storage::Local(q) => (Some(q), format!("Local to {}.", in_proc(q))),
                    Storage::Param(q) => (Some(q), format!("Parameter of {}.", in_proc(q))),
                    Storage::Result(q) => (Some(q), format!("Result of {}.", in_proc(q))),
                };
                let detail = format!("```qb64\n{name}{shape} AS {}\n```\n{place}", ty_name(var.ty));
                let shared = var.storage == Storage::Main && p.shared.contains(&v);
                (
                    EntryKind::Variable,
                    detail,
                    scope.map(|q| q.0 as usize),
                    shared,
                    type_of(var.ty),
                )
            }
            SymbolKind::Proc(q) => {
                let mut detail = format!("```qb64\n{}\n```", header(p, q, &name, &vars, &ty_name));
                if let Some(m) = module {
                    write!(detail, "\nIn {m}.").unwrap();
                }
                (EntryKind::Procedure, detail, None, false, None)
            }
            SymbolKind::Label(l) => {
                let label = p.label(l);
                let (what, colon) = if label.line_number.is_some() {
                    ("Line number", "")
                } else {
                    ("Label", ":")
                };
                let place = label.proc.map_or(main_module, in_proc);
                let detail = format!("```qb64\n{name}{colon}\n```\n{what} in {place}.");
                (EntryKind::Label, detail, label.proc.map(|q| q.0 as usize), false, None)
            }
            SymbolKind::Const(c) => {
                let c = p.constant(c);
                let value = match &c.value {
                    Value::Int(i) if c.ty.is_unsigned() => i.cast_unsigned().to_string(),
                    Value::Int(i) => i.to_string(),
                    Value::UInt(u) => u.to_string(),
                    Value::Float(r, _) => r.lo.to_g19(),
                    Value::Str(b) => format!("\"{}\"", show_bytes(b)),
                };
                let place = c.proc.map_or(main_module, in_proc);
                let detail = format!(
                    "```qb64\nCONST {name} = {value}\n```\nConstant, `{}`, in {place}.",
                    c.ty.qb_name()
                );
                (EntryKind::Constant, detail, c.proc.map(|q| q.0 as usize), false, None)
            }
            SymbolKind::Type(t) => {
                let ut = p.user_type(t);
                let mut block = format!("```qb64\nTYPE {name}\n");
                for (i, m) in ut.members.iter().enumerate() {
                    let written = members.get(&(t, to_u32(i))).cloned().unwrap_or_else(|| m.name.clone());
                    let shape = if m.is_array() { "()" } else { "" };
                    writeln!(block, "    {written}{shape} AS {}", ty_name(m.ty)).unwrap();
                }
                block.push_str("END TYPE\n```");
                // Beside shared records, which look the same at `b = a`, the text says which kind this is.
                if !p.refs.is_empty() {
                    block.push_str("\nRecord, copied: `b = a` gives `b` a copy of its own.");
                }
                (EntryKind::Type, block, None, false, None)
            }
            SymbolKind::Member(t, m) => {
                let member = &p.user_type(t).members[m.0 as usize];
                let owner = type_names
                    .get(&t)
                    .cloned()
                    .unwrap_or_else(|| p.user_type(t).name.clone());
                let shape = if member.is_array() { "()" } else { "" };
                let detail = format!(
                    "```qb64\n{owner}.{name}{shape} AS {}\n```\nMember of `TYPE {owner}`.",
                    ty_name(member.ty)
                );
                // A member points at the type it belongs to; its own type is in its text.
                (EntryKind::Member, detail, None, false, types.get(&t).copied())
            }
            // A shared record type shows its block, a field its type and its record's (design D11 of `ref-type`).
            SymbolKind::RefType(r) => {
                let mut block = format!("```qb64\nREF TYPE {name}\n");
                for f in &p.ref_type(r).fields {
                    writeln!(block, "    {} AS {}", f.name, ty_name(f.ty)).unwrap();
                }
                block.push_str("END TYPE\n```\nShared record: after `b = a`, `a` and `b` refer to the same one.");
                (EntryKind::Type, block, None, false, None)
            }
            SymbolKind::Field(r, f) => {
                let owner = &p.ref_type(r).name;
                let ty = ty_name(p.ref_type(r).fields[f.0 as usize].ty);
                let detail = format!("```qb64\n{owner}.{name} AS {ty}\n```\nField of `REF TYPE {owner}`.");
                (EntryKind::Member, detail, None, false, refs.get(&r).copied())
            }
            // Spec `editor/language-server`, "Enums in hover, definition and references": an enum shows its members
            // with their values, a member its qualified name and value.
            SymbolKind::Enum(e) => {
                let mut block = format!("```qb64\nENUM {name}\n");
                for m in &p.enum_of(e).members {
                    writeln!(block, "    {} = {}", m.name, m.value).unwrap();
                }
                block.push_str("END ENUM\n```");
                (EntryKind::Enum, block, None, false, None)
            }
            SymbolKind::EnumMember(e, m) => {
                let member = &p.enum_of(e).members[m as usize];
                let owner = enum_name(e);
                let detail = format!(
                    "```qb64\n{owner}.{name} = {}\n```\nMember of `ENUM {owner}`.",
                    member.value
                );
                (EntryKind::EnumMember, detail, None, false, enums.get(&e).copied())
            }
            // Spec `editor/language-server`, "Modules in hover, definition and references": a module's file and its
            // exports (OpenSpec change `modules`).
            SymbolKind::Module(i) => {
                let n = &p.module_names[i as usize];
                let path = &map.file(n.file).name;
                let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
                let line = if n.alias {
                    format!("IMPORT {} AS {name}", n.module)
                } else {
                    format!("MODULE {name}")
                };
                let exports: Vec<String> = n.exports.iter().map(|e| format!("`{e}`")).collect();
                let exports = if exports.is_empty() {
                    "It exports nothing.".to_string()
                } else {
                    format!("It exports {}.", exports.join(", "))
                };
                let detail = format!("```qb64\n{line}\n```\nThe module of `{file}`. {exports}");
                (EntryKind::Module, detail, None, false, None)
            }
            // Its form with the types of the place's items and keys, and what it does (spec `editor/language-server`,
            // "Collections in hover").
            SymbolKind::CollOp(op, ty) => {
                use qb64rust_builtins::collections::{Owner, find_op, op_name};
                let (owner, key, item) = match ty {
                    Ty::List(id) => (Owner::List, None, p.list_item(id)),
                    Ty::Map(id) => {
                        let (k, v) = p.map_types(id);
                        (Owner::Map, Some(k), v)
                    }
                    _ => unreachable!("an operation's place is a list or a map"),
                };
                let row = find_op(owner, op_name(op)).expect("each operation has a row of its owner");
                let typed = |word: &str, t: Ty| format!("{word} AS {}", ty_name(t));
                let mut form = row.form.replacen("value", &typed("value", item), 1);
                if let Some(k) = key {
                    form = form.replacen("key", &typed("key", k), 1);
                }
                let detail = format!("```qb64\n{form}\n```\n{}", row.doc);
                (EntryKind::Operation, detail, None, false, None)
            }
        };
        let ty = match s.kind {
            SymbolKind::Var(v) => {
                let var = p.var(v);
                if let Storage::Result(q) = var.storage {
                    results.push((entries.len(), q));
                }
                format!("{}{}", ty_name(var.ty), if var.is_array() { "()" } else { "" })
            }
            SymbolKind::Const(c) => p.constant(c).ty.qb_name().to_string(),
            SymbolKind::Member(t, m) => ty_name(p.user_type(t).members[m.0 as usize].ty),
            SymbolKind::Field(r, f) => ty_name(p.ref_type(r).fields[f.0 as usize].ty),
            SymbolKind::Proc(q) => {
                proc_entries.insert(q, entries.len());
                match p.proc(q).kind {
                    ProcKind::Function(t) => ty_name(t),
                    ProcKind::Sub => String::new(),
                }
            }
            SymbolKind::EnumMember(e, _) => enum_name(e),
            SymbolKind::Label(_)
            | SymbolKind::Type(_)
            | SymbolKind::RefType(_)
            | SymbolKind::Enum(_)
            | SymbolKind::Module(_)
            | SymbolKind::CollOp(..) => String::new(),
        };
        entries.push(Entry {
            kind,
            name,
            detail,
            scope,
            shared,
            block: p.symbols.block_of(s.kind),
            user_type,
            library: matches!(s.kind, SymbolKind::Proc(q) if p.proc(q).external.is_some()),
            twin: None,
            ty,
            def: s.def,
            refs: s.refs.clone(),
        });
    }
    for (var, q) in results {
        if let Some(&proc) = proc_entries.get(&q) {
            entries[var].twin = Some(proc);
            entries[proc].twin = Some(var);
        }
    }
    let mut errors: Vec<_> = diagnostics
        .list()
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    errors.sort_by_key(|d| (d.span.file.0, d.span.start));
    let error = errors.first().map(|d| FirstError {
        span: d.span,
        message: d.message.clone(),
    });
    let mut index = SymbolIndex::new(entries, bodies, error);
    index.enum_selects = p
        .enum_selects
        .iter()
        .filter_map(|&(span, e)| Some((span, *enums.get(&e)?)))
        .collect();
    index.enum_arrays = p
        .array_enums
        .iter()
        .filter_map(|(v, dims)| Some((*var_entries.get(v)?, *enums.get(&(*dims.first()?)?)?)))
        .collect();
    index.enum_arrays.sort_unstable();
    // Each module's name and alias, with the entries of the names its `EXPORT` lines give (design D10 of `modules`).
    for (i, (_, s)) in p.symbols.iter().enumerate() {
        let SymbolKind::Module(m) = s.kind else {
            continue;
        };
        let n = &p.module_names[m as usize];
        let exported: Vec<String> = n.exports.iter().map(|e| e.to_ascii_uppercase()).collect();
        let exports = index
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                let top = match e.kind {
                    EntryKind::Procedure | EntryKind::Type | EntryKind::Enum => true,
                    EntryKind::Variable | EntryKind::Constant => e.scope.is_none(),
                    _ => false,
                };
                let bare = e
                    .name
                    .split(['$', '%', '&', '!', '#', '~', '`'])
                    .next()
                    .unwrap_or_default();
                top && e.def.file == n.file && exported.contains(&bare.to_ascii_uppercase())
            })
            .map(|(j, _)| j)
            .collect();
        index.modules.push(qb64rust_lsp::index::ModuleEntry {
            entry: i,
            file: n.file,
            exports,
        });
    }
    index
}

/// A procedure's header: `SUB name (a AS LONG, b() AS STRING)`, a FUNCTION with its result type after `AS` or
/// `RETURNS` as its header has it, or with its named results.
fn header(p: &Program, q: ProcId, name: &str, vars: &HashMap<VarId, String>, ty_name: &dyn Fn(Ty) -> String) -> String {
    let proc = p.proc(q);
    let typed = |v: VarId| {
        let var = p.var(v);
        let written = vars.get(&v).cloned().unwrap_or_else(|| var.name.clone());
        let shape = if var.is_array() { "()" } else { "" };
        format!("{written}{shape} AS {}", ty_name(var.ty))
    };
    // A FUNCTION's results after the first end the parameters (OpenSpec change `return-value`).
    let (params, more) = proc.params.split_at(proc.params.len() - proc.hidden_results);
    // A copied parameter is shown as the variable of its name, and a shared one with its mark (OpenSpec change
    // `parameter-passing`).
    let params: Vec<String> = params
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let v = proc.copied.iter().find(|&&(h, _)| h == v).map_or(v, |&(_, l)| l);
            let mark = if p.var(v).sizing == qb64rust_sema::Sizing::Resizable {
                "BYREF REDIM "
            } else if proc.byref.get(i).copied().unwrap_or(false) {
                "BYREF "
            } else {
                ""
            };
            format!("{mark}{}", typed(v))
        })
        .collect();
    let params = if params.is_empty() {
        String::new()
    } else {
        format!(" ({})", params.join(", "))
    };
    let library = if proc.external.is_some() {
        "\n' DECLARE LIBRARY"
    } else {
        ""
    };
    match proc.kind {
        ProcKind::Sub => format!("SUB {name}{params}{library}"),
        // `RETURNS (quotient AS LONG, remainder AS LONG)`: each result's name and type.
        ProcKind::Function(_) if !more.is_empty() => {
            let results: Vec<String> = proc.result.into_iter().chain(more.iter().copied()).map(typed).collect();
            format!("FUNCTION {name}{params} RETURNS ({}){library}", results.join(", "))
        }
        ProcKind::Function(t) => {
            let word = if proc.returns { "RETURNS" } else { "AS" };
            format!("FUNCTION {name}{params} {word} {}{library}", ty_name(t))
        }
    }
}

/// The span of a procedure's body: from the start of its header's line to the end of its `END` line, or to the end
/// of the header's file when the `END` stands in another file.
fn body(map: &SourceMap, q: &qb64rust_sema::Proc, name: String) -> Body {
    let file = map.file(q.file);
    let start = file.line_content(q.line.saturating_sub(1)).map_or(0, |(s, _)| s);
    let end = if q.end_file == q.file {
        file.line_content(q.end_line.saturating_sub(1))
            .map_or(to_u32(file.bytes.len()), |(_, e)| e)
    } else {
        to_u32(file.bytes.len())
    };
    Body {
        name,
        span: Span::new(FileId(q.file.0), start, end.max(start)),
    }
}
