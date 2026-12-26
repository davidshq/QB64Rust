//! Modules (spec `language/modules`; OpenSpec change `modules`): each module's names, and the words `MODULE`,
//! `EXPORT` and `IMPORT` where a file does not have them.
//!
//! A namespace is the program or one module. Each has its own name tables ([`Names`]): the checker holds the
//! tables of the namespace being checked, and [`Checker::enter_namespace`] swaps them for another's. So no lookup
//! of the checker changes, and a module sees only its own names (design D4, "As built"). A file that imports a
//! module has each of the module's names in its tables as well, under `Words.` and the name, with the same
//! procedure, variable, type or constant behind it.

use super::{Checker, Scope};
use crate::{ConstId, EnumId, MEM_TYPE, ProcId, Storage, SymbolKind, Ty, TypeId, VarId};
use qb64rust_base::extensions::{Feature, Spelling};
use qb64rust_base::{Span, show_bytes};
use qb64rust_syntax::SyntaxKind::{self, Ident};
use qb64rust_syntax::ast;
use qb64rust_syntax::tree::{Node, Tok, TreeId};
use std::collections::{HashMap, HashSet};

/// The tables of one namespace that say which names it defines, its own or stored ([`Checker::check_exports`]).
#[derive(Clone, Copy)]
struct Defines<'n> {
    procs: &'n HashMap<String, ProcId>,
    types: &'n HashMap<String, TypeId>,
    refs: &'n HashMap<String, crate::RefId>,
    enums: &'n HashMap<String, EnumId>,
    consts: &'n HashMap<String, ConstId>,
    main: &'n Scope,
}

/// The name tables of one namespace: those of [`Checker`] that a module has apart from the program.
#[derive(Default)]
pub(super) struct Names {
    procs_by_name: HashMap<String, ProcId>,
    proc_twins: HashMap<String, ProcId>,
    types_by_name: HashMap<String, TypeId>,
    refs_by_name: HashMap<String, crate::RefId>,
    types_failed: HashSet<String>,
    enums_by_name: HashMap<String, EnumId>,
    consts_main: HashMap<String, ConstId>,
    refused_main: HashSet<String>,
    const_names: Vec<(String, bool)>,
    main: Scope,
    dim_shared_plain: HashMap<String, Ty>,
    dim_shared_array_plain: HashMap<String, Ty>,
    used_names: HashMap<String, Span>,
    implicit_names: HashSet<String>,
    /// `OPTION _EXPLICIT` and `OPTION _EXPLICITARRAY`: always on in a module (spec `language/modules`, "Variables
    /// are declared in a module").
    explicit: (bool, bool),
}

/// The namespaces of a program: the stored tables of each one but the one being checked.
#[derive(Default)]
pub(super) struct Namespaces {
    /// One per module, in the order of `ParsedProgram::modules`, then the program's.
    slots: Vec<Names>,
    /// The namespace whose tables the checker holds.
    cur: usize,
    /// Per module, the names its `EXPORT` lines give (in capitals), each with the span of its first mention.
    exports: Vec<HashMap<String, Span>>,
    /// Per namespace, the names before a dot that stand for an imported module (in capitals): the module's own
    /// name.
    aliases: Vec<HashMap<String, usize>>,
    /// Per namespace, the line of the `IMPORT` that gives each alias.
    alias_lines: Vec<HashMap<String, u32>>,
    /// Per namespace, the names its bare imports bring in (in capitals): the module and the name's span.
    bare: Vec<HashMap<String, (usize, Span)>>,
    /// Per namespace, the [`SymbolKind::Module`] of each name before a dot (in capitals): the module's own, or an
    /// alias's (design D10).
    alias_symbols: Vec<HashMap<String, u32>>,
    /// The spans recorded as references by [`Checker::module_ref`].
    refs_seen: HashSet<Span>,
}

impl Namespaces {
    pub(super) fn new(program: &qb64rust_syntax::ParsedProgram) -> Namespaces {
        let n = program.modules.len();
        let mut slots: Vec<Names> = (0..=n).map(|_| Names::default()).collect();
        for s in &mut slots[..n] {
            s.explicit = (true, true);
        }
        Namespaces {
            slots,
            cur: n,
            exports: vec![HashMap::new(); n],
            aliases: vec![HashMap::new(); n + 1],
            alias_lines: vec![HashMap::new(); n + 1],
            bare: vec![HashMap::new(); n + 1],
            alias_symbols: vec![HashMap::new(); n + 1],
            refs_seen: HashSet::new(),
        }
    }

    /// The namespace being checked: a module's index, or [`Self::program`].
    pub(super) fn current(&self) -> usize {
        self.cur
    }

    /// The program's namespace.
    pub(super) fn program(&self) -> usize {
        self.slots.len() - 1
    }

    /// Whether `name` (in capitals) stands for an imported module before a dot in the namespace being checked.
    pub(super) fn is_alias(&self, name: &str) -> bool {
        self.aliases[self.cur].contains_key(name)
    }

    /// Whether the module being checked exports `name` (in capitals, no suffix); false in the program's namespace.
    pub(super) fn module_exports(&self, name: &str) -> bool {
        self.cur != self.program() && self.exports[self.cur].contains_key(name)
    }
}

impl Checker<'_> {
    /// Swaps the checker's tables with the stored ones of `slot`.
    fn swap_names(&mut self, slot: usize) {
        let n = &mut self.namespaces.slots[slot];
        std::mem::swap(&mut self.procs_by_name, &mut n.procs_by_name);
        std::mem::swap(&mut self.proc_twins, &mut n.proc_twins);
        std::mem::swap(&mut self.types_by_name, &mut n.types_by_name);
        std::mem::swap(&mut self.refs_by_name, &mut n.refs_by_name);
        std::mem::swap(&mut self.types_failed, &mut n.types_failed);
        std::mem::swap(&mut self.enums_by_name, &mut n.enums_by_name);
        std::mem::swap(&mut self.consts_main, &mut n.consts_main);
        std::mem::swap(&mut self.refused_main, &mut n.refused_main);
        std::mem::swap(&mut self.const_names, &mut n.const_names);
        std::mem::swap(&mut self.main, &mut n.main);
        std::mem::swap(&mut self.dim_shared_plain, &mut n.dim_shared_plain);
        std::mem::swap(&mut self.dim_shared_array_plain, &mut n.dim_shared_array_plain);
        std::mem::swap(&mut self.used_names, &mut n.used_names);
        std::mem::swap(&mut self.implicit_names, &mut n.implicit_names);
        let explicit = (self.settings.explicit, self.settings.explicit_array);
        (self.settings.explicit, self.settings.explicit_array) = n.explicit;
        n.explicit = explicit;
    }

    /// Makes `ns` (a module's index, or [`Namespaces::program`]) the namespace being checked.
    pub(super) fn enter_namespace(&mut self, ns: usize) {
        let cur = self.namespaces.cur;
        if ns == cur {
            return;
        }
        // The type of `_MEM` is the language's, one for the whole program.
        let mem = self.types_by_name.get(MEM_TYPE).copied();
        self.swap_names(cur);
        self.swap_names(ns);
        self.namespaces.cur = ns;
        if let Some(id) = mem {
            self.types_by_name.entry(MEM_TYPE.to_string()).or_insert(id);
        }
    }

    /// Enters in the tables being checked the names of each `IMPORT` line of `tree`, the file of the namespace being
    /// checked (design D4, D8): each name a module exports under the alias and a dot (`WORDS.` or `W.`), and the
    /// names of a bare import also as they are. The tables of the modules are stored. `first`: the call before
    /// pass 1, which gives the errors of the bare names; the call before pass 2 enters the same names again.
    pub(super) fn enter_imports(&mut self, tree: TreeId, first: bool) {
        let program = self.program;
        let root = program.tree(tree).root();
        let lines: Vec<_> = (ast::SourceFile::cast(root).into_iter())
            .flat_map(|f| f.statements())
            .filter_map(ast::ImportStmt::cast)
            .collect();
        let own = if first {
            self.own_definitions(tree)
        } else {
            HashMap::new()
        };
        let ns = self.namespaces.cur;
        for line in lines {
            let Some(&m) = program.imports.get(&line.node().key()) else {
                continue;
            };
            let alias = match line.alias() {
                Some(t) => show_bytes(self.text(t.span)).to_ascii_uppercase(),
                None => program.modules[m].name.to_ascii_uppercase(),
            };
            self.namespaces.aliases[ns].insert(alias.clone(), m);
            let line_no = self.line(line.node().span());
            self.namespaces.alias_lines[ns].entry(alias.clone()).or_insert(line_no);
            if first {
                // The symbols of the line (design D10): the module's name refers to its `MODULE` line, and an alias
                // is a symbol of its own, defined here.
                let own = qb64rust_base::to_u32(m);
                if let Some(t) = line.module() {
                    self.module_ref(SymbolKind::Module(own), t.span);
                }
                let symbol = match line.alias() {
                    Some(t) => {
                        let i = qb64rust_base::to_u32(self.prog.module_names.len());
                        let exports = self.prog.module_names[m].exports.clone();
                        self.prog.module_names.push(crate::ModuleName {
                            name: show_bytes(self.text(t.span)),
                            module: program.modules[m].name.clone(),
                            file: program.modules[m].file,
                            alias: true,
                            exports,
                        });
                        self.prog.symbols.record(vec![(SymbolKind::Module(i), t.span)]);
                        self.prog.symbols.mark_declared(SymbolKind::Module(i));
                        i
                    }
                    None => own,
                };
                self.namespaces.alias_symbols[ns].entry(alias.clone()).or_insert(symbol);
            }
            self.copy_names(m, &format!("{alias}."), |_| true);
            if !line.is_bare() {
                continue;
            }
            let mut bare = HashSet::new();
            for t in line.items() {
                let shown = show_bytes(self.text(t.span));
                let upper = shown.to_ascii_uppercase();
                if !first {
                    if self.namespaces.bare[ns]
                        .get(&upper)
                        .is_some_and(|&(b, s)| b == m && s == t.span)
                    {
                        bare.insert(upper.clone());
                    }
                    // Each item refers to the name it imports, now that the module's names are all entered.
                    let slot = &self.namespaces.slots[m];
                    let stored = Defines {
                        procs: &slot.procs_by_name,
                        types: &slot.types_by_name,
                        refs: &slot.refs_by_name,
                        enums: &slot.enums_by_name,
                        consts: &slot.consts_main,
                        main: &slot.main,
                    };
                    if let Some(kind) = Self::symbol_of(stored, &upper) {
                        self.module_ref(kind, t.span);
                    }
                    continue;
                }
                let module = &program.modules[m].name;
                let builtin_named = !upper.starts_with('_')
                    && self.namespaces.slots[m].procs_by_name.contains_key(&upper)
                    && qb64rust_builtins::find_any(upper.as_bytes()).next().is_some();
                let msg = if !self.namespaces.exports[m].contains_key(&upper) {
                    Some(format!("`{module}` does not export `{shown}`"))
                } else if builtin_named {
                    // A module's procedure with a built-in's name is called only with the module's name (user,
                    // 2026-12-09): alone, the name is the built-in's.
                    Some(format!(
                        "`{shown}` has the name of a built-in, so it is called only as `{module}.{shown}`"
                    ))
                } else if let Some(def) = own.get(&upper) {
                    Some(format!("`{shown}` is defined in this file already, by {def}"))
                } else if let Some(&(other, _)) = self.namespaces.bare[ns].get(&upper) {
                    Some(format!(
                        "`{shown}` is imported from `{}` already",
                        program.modules[other].name
                    ))
                } else {
                    None
                };
                match msg {
                    Some(msg) => self.diags.error(t.span, msg),
                    None => {
                        self.namespaces.bare[ns].insert(upper.clone(), (m, t.span));
                        bare.insert(upper);
                    }
                }
            }
            self.copy_names(m, "", |k| bare.contains(k));
        }
    }

    /// The names the file `tree` defines at its top level, with or without its included files, as a message shows
    /// each: its SUBs and FUNCTIONs, `TYPE`s, `ENUM`s and constants (in capitals -> "`FUNCTION Tidy$` at line 9").
    fn own_definitions(&self, tree: TreeId) -> HashMap<String, String> {
        let program = self.program;
        let root = program.tree(tree).root();
        let top: Vec<Node> = ast::SourceFile::cast(root)
            .into_iter()
            .flat_map(|f| f.statements())
            .collect();
        let mut out = HashMap::new();
        for stmt in super::expand(program, top) {
            let found: Vec<(Option<Tok>, Option<Tok>)> =
                if let Some(h) = ast::ProcDef::cast(stmt).and_then(|d| d.header()) {
                    vec![(h.keyword(), h.name())]
                } else if let Some(b) = ast::TypeBlock::cast(stmt) {
                    vec![(stmt.first_token(), b.header().and_then(|h| h.name()))]
                } else if let Some(b) = ast::EnumBlock::cast(stmt) {
                    vec![(stmt.first_token(), b.header().and_then(|h| h.name()))]
                } else if let Some(c) = ast::ConstStmt::cast(stmt) {
                    c.items().map(|i| (stmt.first_token(), i.name())).collect()
                } else {
                    continue;
                };
            for (word, name) in found {
                let (Some(word), Some(name)) = (word, name) else {
                    continue;
                };
                let text = self.text(name.span);
                let upper = show_bytes(&text[..super::decl::name_end(text)]).to_ascii_uppercase();
                let shown = format!(
                    "`{} {}` at line {}",
                    show_bytes(self.text(word.span)),
                    show_bytes(text),
                    self.line(name.span)
                );
                out.entry(upper).or_insert(shown);
            }
        }
        out
    }

    /// Enters in the tables being checked each name module `m` exports that `keep` takes, with `prefix` before it.
    fn copy_names(&mut self, m: usize, prefix: &str, keep: impl Fn(&str) -> bool) {
        let exports = &self.namespaces.exports[m];
        let q = |k: &String| (exports.contains_key(k) && keep(k)).then(|| format!("{prefix}{k}"));
        let from = &self.namespaces.slots[m];
        let procs: Vec<_> = from
            .procs_by_name
            .iter()
            .filter_map(|(k, &v)| Some((q(k)?, v)))
            .collect();
        let types: Vec<_> = from
            .types_by_name
            .iter()
            .filter_map(|(k, &v)| Some((q(k)?, v)))
            .collect();
        let refs: Vec<_> = from
            .refs_by_name
            .iter()
            .filter_map(|(k, &v)| Some((q(k)?, v)))
            .collect();
        let enums: Vec<_> = from
            .enums_by_name
            .iter()
            .filter_map(|(k, &v)| Some((q(k)?, v)))
            .collect();
        let consts: Vec<_> = from.consts_main.iter().filter_map(|(k, &v)| Some((q(k)?, v))).collect();
        let vars: Vec<_> = from
            .main
            .vars
            .iter()
            .filter_map(|((k, t), &v)| Some(((q(k)?, *t), v)))
            .collect();
        let plain: Vec<_> = from.main.plain.iter().filter_map(|(k, &t)| Some((q(k)?, t))).collect();
        let arrays: Vec<_> = from
            .main
            .arrays
            .iter()
            .filter_map(|((k, t), &v)| Some(((q(k)?, *t), v)))
            .collect();
        let array_plain: Vec<_> = from
            .main
            .array_plain
            .iter()
            .filter_map(|(k, &t)| Some((q(k)?, t)))
            .collect();
        // An exported variable is `DIM SHARED`, so a procedure of the importing file sees it too: there the type
        // that its `DIM SHARED … AS` gave the plain name is looked up in these tables.
        let shared_plain: Vec<_> = from
            .dim_shared_plain
            .iter()
            .filter_map(|(k, &t)| Some((q(k)?, t)))
            .collect();
        let shared_array_plain: Vec<_> = from
            .dim_shared_array_plain
            .iter()
            .filter_map(|(k, &t)| Some((q(k)?, t)))
            .collect();
        self.procs_by_name.extend(procs);
        self.types_by_name.extend(types);
        self.refs_by_name.extend(refs);
        self.enums_by_name.extend(enums);
        self.consts_main.extend(consts);
        self.main.vars.extend(vars);
        self.main.plain.extend(plain);
        self.main.arrays.extend(arrays);
        self.main.array_plain.extend(array_plain);
        self.dim_shared_plain.extend(shared_plain);
        self.dim_shared_array_plain.extend(shared_array_plain);
    }

    /// Reads the `EXPORT` lines of each module (design D6): a name exported twice is an error at its second mention.
    pub(super) fn collect_exports(&mut self) {
        let program = self.program;
        for (m, module) in program.modules.iter().enumerate() {
            let root = program.tree(module.tree).root();
            let lines = ast::SourceFile::cast(root).into_iter().flat_map(|f| f.statements());
            for line in lines.filter_map(ast::ExportStmt::cast) {
                for t in line.names() {
                    let shown = show_bytes(self.text(t.span));
                    let name = shown.to_ascii_uppercase();
                    match self.namespaces.exports[m].entry(name) {
                        std::collections::hash_map::Entry::Occupied(_) => {
                            self.diags.error(t.span, format!("`{shown}` is exported already"));
                        }
                        std::collections::hash_map::Entry::Vacant(v) => {
                            v.insert(t.span);
                        }
                    }
                }
            }
        }
    }

    /// The symbol of `name` (in capitals, no suffix) in the tables `n`: a procedure, type, shared record type,
    /// enum, constant, or a variable of the top level (design D10).
    fn symbol_of(n: Defines<'_>, name: &str) -> Option<SymbolKind> {
        if let Some(&p) = n.procs.get(name) {
            return Some(SymbolKind::Proc(p));
        }
        if let Some(&t) = n.types.get(name) {
            return Some(SymbolKind::Type(t));
        }
        if let Some(&r) = n.refs.get(name) {
            return Some(SymbolKind::RefType(r));
        }
        if let Some(&e) = n.enums.get(name) {
            return Some(SymbolKind::Enum(e));
        }
        if let Some(&c) = n.consts.get(name) {
            return Some(SymbolKind::Const(c));
        }
        let (_, vars) = Self::defines(n, name);
        vars.first().map(|&v| SymbolKind::Var(v))
    }

    /// The part of a use's span after its module's name or alias and the dot (`Tidy$` of `Words.Tidy$`), so that a
    /// rename edits that part only (design D10); `span` itself when it has no such prefix. The clash rule (design
    /// D7) keeps a variable from having a module's name, so a head that is an import is the module's.
    pub(super) fn after_module_prefix(&self, kind: SymbolKind, span: Span) -> Span {
        if self.program.modules.is_empty() || matches!(kind, SymbolKind::Module(_)) {
            return span;
        }
        let text = self.text(span);
        let Some(dot) = text.iter().position(|&b| b == b'.') else {
            return span;
        };
        let head = show_bytes(text[..dot].trim_ascii()).to_ascii_uppercase();
        if !self.namespaces.aliases[self.namespaces.cur].contains_key(&head) {
            return span;
        }
        let lead = text[dot + 1..].iter().take_while(|b| b.is_ascii_whitespace()).count();
        Span::new(span.file, span.start + qb64rust_base::to_u32(dot + 1 + lead), span.end)
    }

    /// Records `span` as a reference of `kind`, once: a statement's names are read by pass 1 and by pass 2.
    fn module_ref(&mut self, kind: SymbolKind, span: Span) {
        if self.namespaces.refs_seen.insert(span) {
            self.prog.symbols.record(vec![(kind, span)]);
        }
    }

    /// Enters each module's name as a [`SymbolKind::Module`], defined by its `MODULE` line (design D10).
    pub(super) fn define_modules(&mut self) {
        let program = self.program;
        for (m, module) in program.modules.iter().enumerate() {
            let mut spans: Vec<Span> = self.namespaces.exports[m].values().copied().collect();
            spans.sort_by_key(|s| s.start);
            let exports = spans.iter().map(|&s| show_bytes(self.text(s))).collect();
            self.prog.module_names.push(crate::ModuleName {
                name: module.name.clone(),
                module: module.name.clone(),
                file: module.file,
                alias: false,
                exports,
            });
            let root = program.tree(module.tree).root();
            let name = ast::SourceFile::cast(root)
                .into_iter()
                .flat_map(|f| f.statements())
                .find_map(ast::ModuleStmt::cast)
                .and_then(|s| s.name());
            let kind = SymbolKind::Module(qb64rust_base::to_u32(m));
            if let Some(t) = name {
                self.prog.symbols.record(vec![(kind, t.span)]);
            }
            self.prog.symbols.mark_declared(kind);
        }
    }

    /// Whether the tables `n` hold `name` (in capitals, no suffix) as a procedure, type, enum or constant; and the
    /// variables and arrays of the top level of that name, if any.
    fn defines(n: Defines<'_>, name: &str) -> (bool, Vec<VarId>) {
        let known = n.procs.contains_key(name)
            || n.types.contains_key(name)
            || n.refs.contains_key(name)
            || n.enums.contains_key(name)
            || n.consts.contains_key(name);
        let vars = (n.main.vars.iter())
            .chain(&n.main.arrays)
            .filter(|((k, _), _)| k == name)
            .map(|(_, &v)| v)
            .collect();
        (known, vars)
    }

    /// The checks of module `m`'s `EXPORT` list after its pass 2, with its tables held (design D6): each name is
    /// one the module defines, an exported variable is `DIM SHARED`, and the type of an exported variable is
    /// exported.
    pub(super) fn check_exports(&mut self, m: usize) {
        let module = self.program.modules[m].name.clone();
        let mut exports: Vec<(String, Span)> = (self.namespaces.exports[m].iter())
            .map(|(k, &s)| (k.clone(), s))
            .collect();
        exports.sort_by_key(|e| e.1.start);
        for (name, at) in exports {
            let shown = show_bytes(self.text(at));
            // A name the module imports bare is in its tables, but is not its own (spec `language/modules`, "The
            // EXPORT list": a name defined in the module).
            if let Some(&(from, _)) = self.namespaces.bare[m].get(&name) {
                let other = &self.program.modules[from].name;
                self.diags.error(
                    at,
                    format!("the module `{module}` defines no `{shown}` to export: it imports it from `{other}`"),
                );
                continue;
            }
            // The entry refers to the name it exports (design D10).
            if let Some(kind) = Self::symbol_of(self.live_names(), &name) {
                self.module_ref(kind, at);
            }
            let (known, vars) = Self::defines(self.live_names(), &name);
            if known {
                continue;
            }
            let Some(&first) = vars.first() else {
                self.diags
                    .error(at, format!("the module `{module}` defines no `{shown}` to export"));
                continue;
            };
            if !vars.iter().any(|v| self.dim_shared.contains(v)) {
                self.diags.error(
                    at,
                    format!(
                        "an exported variable is declared `DIM SHARED` at the module's top level, and `{shown}` is not"
                    ),
                );
                continue;
            }
            let ty = self.prog.var(first).ty;
            if let Ty::User(id) = ty {
                let ty_name = self.prog.user_type(id).name.clone();
                if self.types_by_name.get(&ty_name) == Some(&id) && !self.namespaces.exports[m].contains_key(&ty_name) {
                    let ty = self.type_spelling(m, &ty_name).unwrap_or(ty_name);
                    self.diags
                        .error(at, format!("`{ty}` must be exported because `{shown}` is"));
                }
            }
            // A list's or a map's own types, at any depth (spec `language/modules`, "An export's list or map
            // type"), and a shared record type: each the module's own and hidden is the error, once.
            if let crate::collection_types!() | crate::ref_types!() = ty {
                let mut hidden = Vec::new();
                self.hidden_in(m, ty, &mut hidden);
                for (ty_name, spelled) in hidden {
                    let ty = spelled.or_else(|| self.type_spelling(m, &ty_name)).unwrap_or(ty_name);
                    self.diags
                        .error(at, format!("`{ty}` must be exported because `{shown}` is"));
                }
            }
        }
    }

    /// The names (in capitals) of the `TYPE`s, `REF TYPE`s and `ENUM`s of module `m` that it does not export and
    /// that the list or map type `ty` holds, at any depth, each once; an enum's and a `REF TYPE`'s with its
    /// block's spelling.
    fn hidden_in(&self, m: usize, ty: Ty, out: &mut Vec<(String, Option<String>)>) {
        let (name, spelled) = match ty {
            Ty::List(id) => return self.hidden_in(m, self.prog.list_item(id), out),
            Ty::Map(id) => {
                let (key, value) = self.prog.map_types(id);
                self.hidden_in(m, key, out);
                return self.hidden_in(m, value, out);
            }
            Ty::User(id) => {
                let name = self.prog.user_type(id).name.clone();
                if self.types_by_name.get(&name) != Some(&id) {
                    return;
                }
                (name, None)
            }
            Ty::Enum(id) => {
                // An enum keeps its block's spelling; the tables are in capitals.
                let spelled = self.prog.enum_of(id).name.clone();
                let name = spelled.to_ascii_uppercase();
                if self.enums_by_name.get(&name) != Some(&id) {
                    return;
                }
                (name, Some(spelled))
            }
            Ty::Ref { id, .. } => {
                let spelled = self.prog.ref_type(id).name.clone();
                let name = spelled.to_ascii_uppercase();
                if self.refs_by_name.get(&name) != Some(&id) {
                    return;
                }
                (name, Some(spelled))
            }
            crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Nothing => return,
        };
        if !self.namespaces.exports[m].contains_key(&name) && !out.iter().any(|(n, _)| *n == name) {
            out.push((name, spelled));
        }
    }

    /// The error of a name the program declares, `t` (`name` in capitals, without suffix), that starts with an
    /// imported module's name or alias and a dot; in a module, with its own name (spec `language/modules`, "A
    /// module's name clashes only with a name that can stand before a dot"; design D7). `whole`: the name is one
    /// that a dot can follow, an `ENUM` or a variable of a `TYPE`, so the module's name alone is the error too. A
    /// plain variable, a constant, a procedure or a label may have the module's name.
    pub(super) fn module_name_taken(&mut self, t: Tok, name: &str, whole: bool) -> super::R<()> {
        if !whole && !name.contains('.') {
            return Ok(());
        }
        let head = name.split('.').next().unwrap_or(name);
        let ns = self.namespaces.cur;
        let shown = show_bytes(self.text(t.span));
        let msg = if let Some(&m) = self.namespaces.aliases[ns].get(head) {
            // `Shapes.size.w`: a name the module exports, with a field after it, is a use of the export.
            let part = name[head.len()..]
                .trim_start_matches('.')
                .split('.')
                .next()
                .unwrap_or("");
            if name.len() > head.len() && self.namespaces.exports[m].contains_key(part) {
                return Ok(());
            }
            let module = &self.program.modules[m].name;
            let line = self.namespaces.alias_lines[ns].get(head).copied().unwrap_or(0);
            let alias = if module.eq_ignore_ascii_case(head) {
                String::new()
            } else {
                format!(" as `{head}`")
            };
            format!(
                "`{shown}` has the name of the module `{module}`, which line {line} imports{alias}; rename this name"
            )
        } else if ns != self.namespaces.program() && self.program.modules[ns].name.eq_ignore_ascii_case(head) {
            let module = &self.program.modules[ns].name;
            format!("`{shown}` has the name of this module, `{module}`; rename this name")
        } else {
            return Ok(());
        };
        Err(self.error(t.span, msg))
    }

    /// [`Self::module_name_taken`] for a variable or array of type `ty` declared as `t`: a record's field follows
    /// its name and a dot, so a record may not have the module's name.
    pub(super) fn record_name_taken(&mut self, t: Tok, name: &str, ty: crate::Ty) -> super::R<()> {
        if matches!(ty, crate::Ty::User(_)) {
            self.module_name_taken(t, name, true)?;
        }
        Ok(())
    }

    /// In a procedure of a module, the message for `t`, a variable used undeclared that the module's top level
    /// declares without `SHARED`: it names that declaration's line (spec `language/modules`, "A plain DIM in a
    /// procedure"). `None` anywhere else.
    pub(super) fn module_top_variable(&self, t: Tok) -> Option<String> {
        let m = Some(self.namespaces.cur).filter(|&ns| ns != self.namespaces.program())?;
        self.cur?;
        let text = self.text(t.span);
        let shown = show_bytes(&text[..super::decl::name_end(text)]);
        let upper = shown.to_ascii_uppercase();
        let program = self.program;
        let root = program.tree(program.modules[m].tree).root();
        let dims = (ast::SourceFile::cast(root).into_iter())
            .flat_map(|f| f.statements())
            .filter(|s| ast::DimStmt::cast(*s).is_some());
        let line = dims.into_iter().find_map(|s| {
            let names = s.child_nodes().filter(|c| c.kind() == SyntaxKind::DimItem);
            names
                .filter_map(|i| i.child_tokens().find(|t| t.kind == Ident))
                .find(|n| {
                    let w = self.text(n.span);
                    show_bytes(&w[..super::decl::name_end(w)]).eq_ignore_ascii_case(&upper)
                })
                .map(|n| self.line(n.span))
        })?;
        Some(format!(
            "`{shown}` is declared at the top of the module without `SHARED` (line {line}): name it in a `SHARED` \
             statement of this procedure, or declare it with `DIM SHARED`"
        ))
    }

    /// In a module, the message for `SHARED name` (`name` in capitals) whose type `ty` is not the type the module's
    /// top level declares the name with: a `SHARED` line without `AS` takes the default type, as in the main module
    /// (measured, `v14_shared_plain_typed`). `None` anywhere else.
    pub(super) fn module_shared_type(&self, t: Tok, name: &str, ty: Ty) -> Option<String> {
        if self.namespaces.cur == self.namespaces.program() {
            return None;
        }
        let declared = *self.main.plain.get(name)?;
        (declared != ty).then(|| {
            let shown = show_bytes(self.text(t.span));
            format!(
                "`{shown}` is declared `AS {}` at the top of the module; this `SHARED` line names a {} `{shown}`: \
                 write `SHARED {shown} AS {}`",
                declared.qb_name(),
                ty.qb_name(),
                declared.qb_name()
            )
        })
    }

    /// The length of `Words.` at the start of `word` when `Words` stands for a module this namespace imports, else 0:
    /// the part of a name that names the module, before the name the module exports (design D4).
    pub(super) fn module_prefix_len(&self, word: &[u8]) -> usize {
        let Some(dot) = word.iter().position(|&b| b == b'.') else {
            return 0;
        };
        let head = show_bytes(&word[..dot]).to_ascii_uppercase();
        if self.namespaces.aliases[self.namespaces.cur].contains_key(&head) {
            dot + 1
        } else {
            0
        }
    }

    /// Whether `name` (in capitals, no suffix) is a `CONST` of an imported module's top level that the module exports:
    /// `WORDS.N`, or `N` after `IMPORT N FROM Words`. The module's pass 1 has run before this file's, so its `CONST`
    /// lines are known, though their values are entered only by its pass 2 (design D5). A member's `STRING * n` may
    /// name one.
    pub(super) fn imported_const(&self, name: &str) -> bool {
        let ns = self.namespaces.cur;
        let (m, own) = match name.split_once('.') {
            Some((head, rest)) => match self.namespaces.aliases[ns].get(head) {
                Some(&m) => (m, rest),
                None => return false,
            },
            None => match self.namespaces.bare[ns].get(name) {
                Some(&(m, _)) => (m, name),
                None => return false,
            },
        };
        self.namespaces.exports[m].contains_key(own)
            && (self.namespaces.slots[m].const_names.iter()).any(|(n, in_proc)| n == own && !in_proc)
    }

    /// The name of module `m`'s `TYPE` block named `upper`, as its header spells it.
    fn type_spelling(&self, m: usize, upper: &str) -> Option<String> {
        let root = self.program.tree(self.program.modules[m].tree).root();
        let blocks = ast::SourceFile::cast(root).into_iter().flat_map(|f| f.statements());
        blocks
            .filter_map(ast::TypeBlock::cast)
            .filter_map(|b| b.header()?.name())
            .map(|t| show_bytes(self.text(t.span)))
            .find(|s| s.eq_ignore_ascii_case(upper))
    }

    /// The checker's own tables, as [`Self::defines`] reads them.
    fn live_names(&self) -> Defines<'_> {
        Defines {
            procs: &self.procs_by_name,
            types: &self.types_by_name,
            refs: &self.refs_by_name,
            enums: &self.enums_by_name,
            consts: &self.consts_main,
            main: &self.main,
        }
    }

    /// The checks of module `m`'s exported procedures and types after its pass 1, with its tables held (design D6):
    /// each type named after `AS` in an exported procedure's header or an exported `TYPE`'s members is one the
    /// module exports, when it is the module's own.
    pub(super) fn check_export_types(&mut self, m: usize, top: &[Node]) {
        let program = self.program;
        let statements = super::expand(program, top.iter().copied());
        // Each declaration's name and the node whose `AS` types are read; a library block's procedures too (design
        // D14).
        let mut decls = Vec::new();
        for &stmt in &statements {
            if let Some(h) = ast::ProcDef::cast(stmt).and_then(|d| d.header()) {
                decls.push((h.name(), h.node()));
            } else if let Some(b) = ast::TypeBlock::cast(stmt) {
                decls.push((b.header().and_then(|h| h.name()), stmt));
            } else if let Some(b) = ast::DeclareLibraryBlock::cast(stmt) {
                decls.extend(b.procs().map(|h| (h.name(), h.node())));
            }
        }
        for (name, node) in decls {
            let Some(name) = name else { continue };
            let text = self.text(name.span);
            let shown = show_bytes(&text[..super::decl::name_end(text)]);
            if !self.namespaces.exports[m].contains_key(&shown.to_ascii_uppercase()) {
                continue;
            }
            // A type stands after `AS`, and in a list or map type after its `OF` and `TO` (`AS LIST OF Rec`,
            // `AS MAP OF STRING TO LIST OF Rec`; spec `language/modules`, "An export's list or map type").
            let mut after_as = false;
            let mut coll = false;
            let blank = |k| matches!(k, SyntaxKind::Whitespace | SyntaxKind::LineContinuation);
            for t in node.tokens().into_iter().filter(|t| !blank(t.kind)) {
                let text = self.text(t.span).to_ascii_uppercase();
                let word = |w: &[u8]| t.kind == Ident && text == w;
                if t.kind == Ident && after_as {
                    let ty = show_bytes(self.text(t.span));
                    let upper = ty.to_ascii_uppercase();
                    // A type an `IMPORT` brings in, bare (`Rec`) or after the module's name (`A.Rec`), is the
                    // other module's, which exports it (spec `language/modules`, "A parameter or result of an
                    // imported module's type").
                    let imported = self.namespaces.bare[m].contains_key(&upper)
                        || upper
                            .split_once('.')
                            .is_some_and(|(module, _)| self.namespaces.aliases[m].contains_key(module));
                    let own = !imported
                        && (self.types_by_name.contains_key(&upper)
                            || self.refs_by_name.contains_key(&upper)
                            || self.enums_by_name.contains_key(&upper));
                    if own && !self.namespaces.exports[m].contains_key(&upper) {
                        self.diags
                            .error(t.span, format!("`{ty}` must be exported because `{shown}` is"));
                    }
                    coll |= upper == "LIST" || upper == "MAP";
                }
                if t.kind != Ident {
                    coll = false;
                }
                // A FUNCTION's result after `RETURNS` too (OpenSpec change `return-value`).
                after_as = word(b"AS") || word(b"RETURNS") || coll && (word(b"OF") || word(b"TO"));
            }
        }
    }

    /// The error of a name of an imported module that the module does not export, or does not have, used in
    /// `node` (design D6, "What a module hides"): `Words.Strip$` where `Words` does not export `Strip`. A statement
    /// inside a single-line `IF` is checked as its own statement.
    pub(super) fn hidden_names(&mut self, node: Node) -> super::R<()> {
        if self.program.modules.is_empty() {
            return Ok(());
        }
        let mut stack = vec![node];
        while let Some(n) = stack.pop() {
            stack.extend(n.child_nodes().filter(|c| c.kind() != SyntaxKind::LineBranch));
            // The name a statement declares is left to the clash rule ([`Self::module_name_taken`]), which names the
            // import.
            let declares = matches!(
                n.kind(),
                SyntaxKind::ConstItem
                    | SyntaxKind::DimItem
                    | SyntaxKind::LabelDef
                    | SyntaxKind::ProcHeader
                    | SyntaxKind::Param
                    | SyntaxKind::TypeHeader
                    | SyntaxKind::EnumHeader
            );
            if declares {
                continue;
            }
            for t in n.child_tokens().filter(|t| t.kind == Ident) {
                let text = self.text(t.span).to_vec();
                let Some(dot) = text.iter().position(|&b| b == b'.') else {
                    continue;
                };
                let head = show_bytes(&text[..dot]).to_ascii_uppercase();
                if !self.namespaces.aliases[self.namespaces.cur].contains_key(&head) {
                    // A module of the program that this file does not import, or imports under another name. A record
                    // variable or a dotted procedure of this file with the module's name is no clash: the clash rule
                    // holds only where the module is imported (design D7).
                    let Some(m) = self
                        .program
                        .modules
                        .iter()
                        .position(|m| m.name.eq_ignore_ascii_case(&head))
                    else {
                        continue;
                    };
                    let whole = show_bytes(&text[..super::decl::name_end(&text)]).to_ascii_uppercase();
                    if self.user_head(&head) || self.procs_by_name.contains_key(&whole) {
                        continue;
                    }
                    let aliases = &self.namespaces.aliases[self.namespaces.cur];
                    let module = &self.program.modules[m].name;
                    let msg = match aliases.iter().find(|&(_, &i)| i == m) {
                        Some((alias, _)) => format!("this file imports `{module}` as `{alias}`"),
                        None => format!("`{module}` is not imported in this file: add `IMPORT {module}` at its top"),
                    };
                    return Err(self.error(t.span, msg));
                }
                let m = self.namespaces.aliases[self.namespaces.cur][&head];
                let rest = &text[dot + 1..];
                let part = &rest[..rest.iter().position(|&b| b == b'.').unwrap_or(rest.len())];
                let shown = show_bytes(&part[..super::decl::name_end(part)]);
                let upper = shown.to_ascii_uppercase();
                if self.namespaces.exports[m].contains_key(&upper) {
                    // The part before the dot refers to the module's name or the alias (design D10).
                    let cur = self.namespaces.cur;
                    if let Some(&i) = self.namespaces.alias_symbols[cur].get(&head) {
                        let lead = text.iter().take_while(|b| b.is_ascii_whitespace()).count();
                        let end = text[..dot]
                            .iter()
                            .rposition(|b| !b.is_ascii_whitespace())
                            .map_or(dot, |e| e + 1);
                        let at = t.span.start + qb64rust_base::to_u32(lead);
                        let span = Span::new(t.span.file, at, t.span.start + qb64rust_base::to_u32(end));
                        self.module_ref(SymbolKind::Module(i), span);
                    }
                    continue;
                }
                let module = self.program.modules[m].name.clone();
                let slot = &self.namespaces.slots[m];
                let stored = Defines {
                    procs: &slot.procs_by_name,
                    types: &slot.types_by_name,
                    refs: &slot.refs_by_name,
                    enums: &slot.enums_by_name,
                    consts: &slot.consts_main,
                    main: &slot.main,
                };
                let (known, vars) = Self::defines(stored, &upper);
                let msg = if known || !vars.is_empty() {
                    format!("`{module}` does not export `{shown}`")
                } else {
                    format!("the module `{module}` has no `{shown}`")
                };
                return Err(self.error(t.span, msg));
            }
        }
        Ok(())
    }

    /// Gives the procedures from index `procs` on, and the main-module variables from index `vars` on, the name of
    /// module `m` before their own: `WORDS.TIDY`. They were made while `m` was checked, so the C++ names of two
    /// modules' `Tidy` differ (design D4).
    pub(super) fn qualify_made(&mut self, m: usize, procs: usize, vars: usize) {
        // A procedure's prefix is spelled as the `MODULE` line spells it, which the call trace and the debugger
        // show (`SUB Words.Tidy`, [`qb64rust_base::declared_procedure_name`]); the rest stays in capitals.
        let spelled = format!("{}.", self.program.modules[m].name);
        for p in &mut self.prog.procs[procs..] {
            if !p.name.starts_with(&spelled) {
                p.name.insert_str(0, &spelled);
            }
        }
        let prefix = spelled.to_ascii_uppercase();
        for v in &mut self.prog.vars[vars..] {
            if v.storage == Storage::Main && !v.name.starts_with(&prefix) {
                v.name.insert_str(0, &prefix);
            }
        }
    }

    /// The error of a statement a module file does not hold yet (design D9): at the top level, a label, a line
    /// number and the statements that jump or stop; anywhere, error handling, `DATA` and its statements, `COMMON`,
    /// `CHAIN` and the metacommands that set something for the whole program. `$INCLUDE` and `$USELIBRARY` are the
    /// parser's to refuse, since it reads their files.
    pub(super) fn module_refusal(&mut self, node: Node) -> super::R<()> {
        if self.namespaces.cur == self.namespaces.program() {
            return Ok(());
        }
        let top = self.cur.is_none();
        let first = node.first_token();
        let word = first
            .map(|t| self.text(t.span).to_ascii_uppercase())
            .unwrap_or_default();
        if node.kind() == SyntaxKind::MetaStmt {
            let line = qb64rust_syntax::pp::meta_line(&word);
            return match (program_wide_meta(&line), first) {
                (Some(m), Some(t)) => {
                    let msg = format!("modules do not support `{m}` yet: the main file sets it for the whole program");
                    Err(self.error(t.span, msg))
                }
                _ => Ok(()),
            };
        }
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "statement kinds: every other statement is one a module holds"
        )]
        let what: Option<String> = match node.kind() {
            SyntaxKind::LabelDef if top => Some("labels at the top level".into()),
            SyntaxKind::LineNumber if top => Some("line numbers at the top level".into()),
            SyntaxKind::GotoStmt
            | SyntaxKind::GosubStmt
            | SyntaxKind::ReturnStmt
            | SyntaxKind::EndStmt
            | SyntaxKind::SystemStmt
            | SyntaxKind::StopStmt
                if top =>
            {
                Some(format!("`{}` at the top level", show_bytes(&word)))
            }
            SyntaxKind::OnJumpStmt if top => Some("`ON … GOTO` and `ON … GOSUB` at the top level".into()),
            SyntaxKind::OnErrorStmt => {
                let msg = "modules do not support `ON ERROR`: a `TRY` block takes the errors of the statements in it";
                return first.map_or(Ok(()), |t| Err(self.error(t.span, msg)));
            }
            SyntaxKind::ResumeStmt => Some("`RESUME`".into()),
            SyntaxKind::DataStmt | SyntaxKind::ReadStmt | SyntaxKind::RestoreStmt | SyntaxKind::CommonStmt => {
                Some(format!("`{}`", show_bytes(&word)))
            }
            // The parser makes a call of `CHAIN`, a reserved word.
            SyntaxKind::CallStmt | SyntaxKind::BuiltinStmt if word == b"CHAIN" => Some("`CHAIN`".into()),
            _ => None,
        };
        match (what, first) {
            (Some(what), Some(t)) => Err(self.error(t.span, format!("modules do not support {what} yet"))),
            _ => Ok(()),
        }
    }
}

/// The name of a metacommand that sets something for the whole program (design D9), from its line in capitals.
/// The list follows the branches of `Checker::meta`. `$MIDISOUNDFONT:` and `$NOPREFIX` are errors anywhere, and
/// `$USELIBRARY` is the parser's.
fn program_wide_meta(line: &[u8]) -> Option<&'static str> {
    const WHOLE: [&str; 11] = [
        "$CONSOLE",
        "$SCREENHIDE",
        "$SCREENSHOW",
        "$RESIZE",
        "$COLOR",
        "$CHECKING",
        "$EMBED",
        "$ASSERTS",
        "$DEBUG",
        "$UNSTABLE",
        "$ERRORLOCATION",
    ];
    // The old compiler takes any line that starts with these two (`Checker::exe_icon_meta`, `version_info_meta`).
    for prefix in ["$EXEICON", "$VERSIONINFO"] {
        if line.starts_with(prefix.as_bytes()) {
            return Some(prefix);
        }
    }
    let word = line.split(|&b| b == b':' || b == b' ').next().unwrap_or(line);
    WHOLE.into_iter().find(|w| w.as_bytes() == word)
}

impl Checker<'_> {
    /// The error of a statement that starts with `MODULE`, `EXPORT` or `IMPORT` (`word`, in capitals, with or
    /// without `_`) in a file where that word is none, and that calls no SUB of the name (spec `language/modules`,
    /// "MODULE, EXPORT and IMPORT where they are no words"; design D2).
    pub(super) fn module_word_off(&mut self, t: Tok, word: &str) -> super::Failed {
        let shown = show_bytes(self.text(t.span));
        let under = word.starts_with('_');
        let plain = word.trim_start_matches('_');
        let msg = match self.file_extensions(t.span.file).spelling(Feature::Modules) {
            None => {
                let line = if under {
                    "$EXTENSIONS:_MODULES"
                } else {
                    "$EXTENSIONS:MODULES"
                };
                format!(
                    "`{shown}` is a language extension of QB64Rust, which this file does not turn on: add the line \
                     `{line}` before its first statement"
                )
            }
            Some(Spelling::Underscore) => format!(
                "`{shown}` is spelled `_{plain}` in this file, whose `$EXTENSIONS` line gives `MODULES` its \
                 underscore spelling"
            ),
            Some(Spelling::Plain) => format!(
                "`{shown}` is spelled `{plain}` in this file, whose `$EXTENSIONS` line gives `MODULES` its plain \
                 spelling"
            ),
        };
        self.error(t.span, msg)
    }
}
