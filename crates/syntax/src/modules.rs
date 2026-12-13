//! The module files a program imports (spec `language/modules`; OpenSpec change `modules`, design D3). After the
//! main file and its includes are parsed, each `IMPORT` line of tree 0 and of each module tree is resolved through
//! [`crate::Loader::load_module`], and each module file is parsed once, as a tree of its own. The order in which the
//! modules' top-level statements run is the depth-first post-order of the imports; an import cycle is an error.

use crate::ast;
use crate::parser::parse_tree_with;
use crate::pp::{PpFlags, PpState};
use crate::program::Includer;
use crate::tree::{Node, TreeId};
use qb64rust_base::{Diagnostic, FileId, Span, show_bytes};
use std::collections::HashMap;

/// Why a module's file could not be found or read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModuleLoadError {
    /// No file of the name in any folder searched: the file name looked for, and each folder as shown.
    NotFound {
        file: String,
        searched: Vec<String>,
    },
    /// Two or more files of one folder match the name, letter case ignored: each as shown.
    Ambiguous(Vec<String>),
    /// The file named after `FROM` does not exist, as shown.
    NoSuchFile(String),
    Unreadable(String),
}

/// The file of `IMPORT name` with no `FROM` (spec `language/modules`, "Finding the module's file"): `<name>.bas`,
/// letter case ignored, in the first of `folders` that holds one. Each folder is (the folder read, the folder as
/// shown in a message; an empty one is the current folder). Gives the file's path read and its path shown. For the
/// loaders of the command line and the language server alike.
pub fn find_module_file(
    name: &str,
    folders: &[(std::path::PathBuf, std::path::PathBuf)],
) -> Result<(std::path::PathBuf, std::path::PathBuf), ModuleLoadError> {
    use std::path::Path;
    let file = format!("{}.bas", name.to_ascii_lowercase());
    let mut searched = Vec::new();
    for (real_dir, shown_dir) in folders {
        let shown_text = if shown_dir.as_os_str().is_empty() {
            ".".to_string()
        } else {
            shown_dir.display().to_string()
        };
        searched.push(shown_text);
        let dir = if real_dir.as_os_str().is_empty() {
            Path::new(".")
        } else {
            real_dir.as_path()
        };
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        let mut found: Vec<std::ffi::OsString> = entries
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(&file) && e.path().is_file())
            .map(|e| e.file_name())
            .collect();
        found.sort();
        match found.as_slice() {
            [] => {}
            [one] => return Ok((real_dir.join(one), shown_dir.join(one))),
            many => {
                return Err(ModuleLoadError::Ambiguous(
                    many.iter().map(|f| shown_dir.join(f).display().to_string()).collect(),
                ));
            }
        }
    }
    Err(ModuleLoadError::NotFound { file, searched })
}

/// The standard module of a name, letter case ignored (spec `language/modules`, "A standard module"; design D6 of
/// `utf8-strings`): its name, its file's shown name and its text, from the table of `qb64rust-builtins`.
pub fn standard_module(name: &str) -> Option<&'static qb64rust_builtins::StandardModule> {
    qb64rust_builtins::standard_module(name)
}

/// The file of a standard module in the map, added once: no folder holds it, so no project's settings reach it.
fn standard_file(map: &mut qb64rust_base::SourceMap, m: &qb64rust_builtins::StandardModule) -> FileId {
    let known = map.files().find(|(_, f)| f.name == m.file).map(|(id, _)| id);
    known.unwrap_or_else(|| map.add(m.file, m.text.to_vec()))
}

/// One module of a program: its name as its `MODULE` line spells it, its tree and file, and the modules it
/// imports (indices into [`crate::ParsedProgram::modules`]), in the order of its `IMPORT` lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleTree {
    pub name: String,
    pub tree: TreeId,
    pub file: FileId,
    pub imports: Vec<usize>,
}

/// What [`load_modules`] gives back.
#[derive(Default)]
pub(crate) struct Modules {
    pub(crate) modules: Vec<ModuleTree>,
    pub(crate) order: Vec<usize>,
    pub(crate) imports: HashMap<(TreeId, u32), usize>,
}

/// One `IMPORT` line to resolve: the tree that holds it, its node's key and span, the module's name as written,
/// and the path after `FROM`, if any, without its quotes.
struct Pending {
    from_tree: TreeId,
    key: (TreeId, u32),
    span: Span,
    name: String,
    path: Option<Vec<u8>>,
}

/// The `IMPORT` lines of a tree's top level, with the error of a module imported twice by one file.
fn imports_of(inc: &mut Includer<'_>, tree: TreeId) -> Vec<Pending> {
    let Some(t) = inc.trees[tree.0 as usize].as_ref() else {
        return Vec::new();
    };
    let bytes = inc.map.file(t.file).bytes.clone();
    let text = |s: Span| bytes[s.start as usize..s.end as usize].to_vec();
    let mut out = Vec::new();
    let mut whole: HashMap<String, usize> = HashMap::new();
    let mut errors = Vec::new();
    for node in t.root().child_nodes() {
        let Some(stmt) = ast::ImportStmt::cast(node) else {
            continue;
        };
        let Some(module) = stmt.module() else {
            continue;
        };
        let name = show_bytes(&text(module.span));
        let line = 1 + bytes[..node.span().start as usize]
            .iter()
            .filter(|&&b| b == b'\n')
            .count();
        if !stmt.is_bare() {
            if let Some(first) = whole.get(&name.to_ascii_uppercase()) {
                errors.push(Diagnostic::error(
                    node.span(),
                    format!("`{name}` is imported already, at line {first}"),
                ));
                continue;
            }
            whole.insert(name.to_ascii_uppercase(), line);
        }
        let path = stmt.path().map(|p| {
            let raw = text(p.span);
            let inner = raw.strip_prefix(b"\"").unwrap_or(&raw);
            inner.strip_suffix(b"\"").unwrap_or(inner).to_vec()
        });
        out.push(Pending {
            from_tree: tree,
            key: node.key(),
            span: node.span(),
            name,
            path,
        });
    }
    // A bare line names no file: when a whole line of the file imports the same module, it takes that line's file
    // (`IMPORT Words FROM "lib/words.bas"` and `IMPORT Tidy FROM Words`).
    let files: HashMap<String, Vec<u8>> = (out.iter())
        .filter(|p| p.path.is_some())
        .map(|p| (p.name.to_ascii_uppercase(), p.path.clone().unwrap_or_default()))
        .collect();
    for p in &mut out {
        if p.path.is_none()
            && let Some(file) = files.get(&p.name.to_ascii_uppercase())
        {
            p.path = Some(file.clone());
        }
    }
    push_errors(inc, tree, errors);
    out
}

fn push_errors(inc: &mut Includer<'_>, tree: TreeId, errors: Vec<Diagnostic>) {
    if let Some(t) = inc.trees[tree.0 as usize].as_mut() {
        for d in errors {
            t.diagnostics.push(d);
        }
    }
}

/// The name a tree's `MODULE` line gives, as written, and whether it has one: `None` when its first statement is
/// not a `MODULE` line.
fn declared_name(inc: &Includer<'_>, tree: TreeId) -> Option<String> {
    let t = inc.trees[tree.0 as usize].as_ref()?;
    let stmt = t.root().child_nodes().find(is_statement)?;
    let name = ast::ModuleStmt::cast(stmt)?.name()?;
    let bytes = &inc.map.file(t.file).bytes;
    Some(show_bytes(&bytes[name.span.start as usize..name.span.end as usize]))
}

/// Whether a top-level node of a tree is a statement, not a metacommand, a comment or skipped code.
fn is_statement(n: &Node) -> bool {
    !matches!(
        n.kind(),
        crate::SyntaxKind::MetaStmt | crate::SyntaxKind::MetaCommentStmt | crate::SyntaxKind::InactiveCode
    )
}

/// Loads and parses every module the program imports, from the `IMPORT` lines of tree 0 on. A module file is
/// parsed with the predefined precompiler flags only (`flags`, no `$LET` of the program): it reads the same
/// whatever imports it (design D3).
pub(crate) fn load_modules(inc: &mut Includer<'_>, flags: PpFlags) -> Modules {
    let mut out = Modules::default();
    let mut by_file: HashMap<FileId, usize> = HashMap::new();
    let mut tree_module: HashMap<TreeId, usize> = HashMap::new();
    // The imports of tree 0 come first, then each module's as it is parsed.
    let mut queue: std::collections::VecDeque<Pending> = imports_of(inc, TreeId(0)).into();
    // (importing module or `None` for tree 0, imported module, the import's span and tree), in line order.
    let mut edges: Vec<(Option<usize>, usize, Span, TreeId)> = Vec::new();
    while let Some(p) = queue.pop_front() {
        let from_file = inc.trees[p.from_tree.0 as usize].as_ref().map(|t| t.file);
        let Some(from_file) = from_file else { continue };
        let found = match inc.loader.load_module(inc.map, from_file, &p.name, p.path.as_deref()) {
            // A standard module comes after the folders the loader searched (design D6 of `utf8-strings`).
            Err(ModuleLoadError::NotFound { .. })
                if p.path.is_none()
                    && let Some(m) = standard_module(&p.name) =>
            {
                Ok(standard_file(inc.map, m))
            }
            other => other,
        };
        let file = match found {
            Ok(f) => f,
            Err(e) => {
                let msg = match e {
                    ModuleLoadError::NotFound { file, searched } => {
                        let folders = searched.iter().map(|s| format!("`{s}`")).collect::<Vec<_>>().join(", ");
                        format!(
                            "no file `{file}` for the module `{}`: looked in {folders}, and `{}` is no standard \
                             module",
                            p.name, p.name
                        )
                    }
                    ModuleLoadError::Ambiguous(files) => {
                        let files = files.iter().map(|s| format!("`{s}`")).collect::<Vec<_>>().join(" and ");
                        format!("two files could be the module `{}`: {files}", p.name)
                    }
                    ModuleLoadError::NoSuchFile(file) => format!("no file `{file}`"),
                    ModuleLoadError::Unreadable(why) => format!("cannot read the module `{}`: {why}", p.name),
                };
                push_errors(inc, p.from_tree, vec![Diagnostic::error(p.span, msg)]);
                continue;
            }
        };
        let shown = inc.map.file(file).name.clone();
        let index = match by_file.get(&file) {
            Some(&i) => i,
            None => {
                let id = inc.next_tree();
                let bytes = inc.map.file(file).bytes.clone();
                let pp = PpState::with_flags(flags);
                let (tree, _, _) = parse_tree_with(id, file, &bytes, pp, inc, false, Vec::new());
                inc.trees[id.0 as usize] = Some(tree);
                let Some(declared) = declared_name(inc, id) else {
                    let msg = format!(
                        "`{shown}` is not a module: its first statement is not `MODULE {}`",
                        p.name
                    );
                    push_errors(inc, p.from_tree, vec![Diagnostic::error(p.span, msg)]);
                    continue;
                };
                let i = out.modules.len();
                out.modules.push(ModuleTree {
                    name: declared,
                    tree: id,
                    file,
                    imports: Vec::new(),
                });
                by_file.insert(file, i);
                tree_module.insert(id, i);
                queue.extend(imports_of(inc, id));
                i
            }
        };
        let declared = out.modules[index].name.clone();
        if !declared.eq_ignore_ascii_case(&p.name) {
            let msg = format!("`{shown}` is the module `{declared}`, not `{}`", p.name);
            push_errors(inc, p.from_tree, vec![Diagnostic::error(p.span, msg)]);
            continue;
        }
        out.imports.insert(p.key, index);
        let from = tree_module.get(&p.from_tree).copied();
        if let Some(f) = from
            && !out.modules[f].imports.contains(&index)
        {
            out.modules[f].imports.push(index);
        }
        edges.push((from, index, p.span, p.from_tree));
    }
    out.order = order(inc, &out.modules, &edges);
    out
}

/// The order of the modules' top-level statements: for each import of tree 0 in line order, the imported
/// module's own imports first, then the module, each once (spec `language/modules`, "A module's statements run
/// before the main program"). An import that reaches a module still being visited closes a cycle: the error
/// stands at it and names the modules of the cycle.
fn order(inc: &mut Includer<'_>, modules: &[ModuleTree], edges: &[(Option<usize>, usize, Span, TreeId)]) -> Vec<usize> {
    #[derive(Clone, Copy, PartialEq)]
    enum State {
        New,
        Open,
        Done,
    }
    let mut state = vec![State::New; modules.len()];
    let mut out = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut errors: Vec<(TreeId, Diagnostic)> = Vec::new();
    // The imports of each importer, in line order.
    let outgoing = |from: Option<usize>| edges.iter().filter(move |e| e.0 == from);
    fn visit(
        m: usize,
        modules: &[ModuleTree],
        outgoing: &dyn Fn(Option<usize>) -> Vec<(usize, Span, TreeId)>,
        state: &mut Vec<State>,
        stack: &mut Vec<usize>,
        out: &mut Vec<usize>,
        errors: &mut Vec<(TreeId, Diagnostic)>,
    ) {
        state[m] = State::Open;
        stack.push(m);
        for (to, span, tree) in outgoing(Some(m)) {
            match state[to] {
                State::New => visit(to, modules, outgoing, state, stack, out, errors),
                State::Open => {
                    let from = stack.iter().position(|&s| s == to).unwrap_or(0);
                    let names: Vec<String> = stack[from..]
                        .iter()
                        .map(|&s| format!("`{}`", modules[s].name))
                        .collect();
                    let msg = if to == m {
                        format!("`{}` imports itself", modules[m].name)
                    } else {
                        format!(
                            "{}, which imports `{}`: two modules cannot import each other; move what they share \
                             into a module of its own",
                            names.join(" imports "),
                            modules[to].name
                        )
                    };
                    errors.push((tree, Diagnostic::error(span, msg)));
                }
                State::Done => {}
            }
        }
        stack.pop();
        state[m] = State::Done;
        out.push(m);
    }
    let collect = |from: Option<usize>| outgoing(from).map(|e| (e.1, e.2, e.3)).collect::<Vec<_>>();
    for (to, _, _) in collect(None) {
        if state[to] == State::New {
            visit(to, modules, &collect, &mut state, &mut stack, &mut out, &mut errors);
        }
    }
    for (tree, d) in errors {
        push_errors(inc, tree, vec![d]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::ModuleLoadError;
    use crate::program::{LoadError, Loader};
    use qb64rust_base::{FileId, SourceMap};
    use std::collections::HashMap;

    /// Module files from memory, by name in lower case, each added to the map once.
    struct Memory {
        files: HashMap<String, String>,
        added: HashMap<String, FileId>,
    }

    impl Loader for Memory {
        fn load(&mut self, _map: &mut SourceMap, _from: FileId, _path: &[u8]) -> Result<FileId, LoadError> {
            Err(LoadError::NotFound)
        }

        fn load_module(
            &mut self,
            map: &mut SourceMap,
            _from: FileId,
            name: &str,
            _path: Option<&[u8]>,
        ) -> Result<FileId, ModuleLoadError> {
            let file = format!("{}.bas", name.to_ascii_lowercase());
            let Some(text) = self.files.get(&file) else {
                return Err(ModuleLoadError::NotFound {
                    file,
                    searched: vec![".".into()],
                });
            };
            Ok(*self
                .added
                .entry(file.clone())
                .or_insert_with(|| map.add(file, text.clone().into_bytes())))
        }
    }

    /// The module names in the order their statements run, and the program's errors, for a main file and module
    /// files given as (name, imports).
    fn run_order(main: &[&str], modules: &[(&str, &[&str])]) -> (Vec<String>, Vec<String>) {
        let imports = |names: &[&str]| names.iter().map(|n| format!("IMPORT {n}\n")).collect::<String>();
        let files = modules
            .iter()
            .map(|(name, uses)| {
                let text = format!("$EXTENSIONS:MODULES\nMODULE {name}\n{}", imports(uses));
                (format!("{}.bas", name.to_ascii_lowercase()), text)
            })
            .collect();
        let mut loader = Memory {
            files,
            added: HashMap::new(),
        };
        let mut map = SourceMap::new();
        let main = map.add(
            "main.bas",
            format!("$EXTENSIONS:MODULES\n{}", imports(main)).into_bytes(),
        );
        let p = crate::parse_settled(&mut map, main, &mut loader);
        let names = p.module_order.iter().map(|&i| p.modules[i].name.clone()).collect();
        let errors = p.diagnostics().list().iter().map(|d| d.message.clone()).collect();
        (names, errors)
    }

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    /// Spec `language/modules`, "Two modules and a program": `B` imports `A`, and the program imports `B`, then `A`.
    #[test]
    fn imported_modules_come_first() {
        let two: &[(&str, &[&str])] = &[("A", &[]), ("B", &["A"])];
        assert_eq!(run_order(&["B", "A"], two), (names(&["A", "B"]), Vec::new()));
        // Each module once, at the first place the order reaches it; the imports of one in line order.
        let four: &[(&str, &[&str])] = &[("A", &[]), ("B", &["A"]), ("C", &["B", "D"]), ("D", &["A"])];
        assert_eq!(run_order(&["C", "B"], four), (names(&["A", "B", "D", "C"]), Vec::new()));
    }

    #[test]
    fn a_cycle_is_an_error() {
        let three: &[(&str, &[&str])] = &[("A", &["B"]), ("B", &["C"]), ("C", &["A"])];
        let (_, errors) = run_order(&["A"], three);
        assert_eq!(
            errors,
            [
                "`A` imports `B` imports `C`, which imports `A`: two modules cannot import each other; move what they \
                 share into a module of its own"
            ]
        );
    }

    #[test]
    fn a_module_not_found() {
        let (order, errors) = run_order(&["Nope"], &[]);
        assert!(order.is_empty());
        assert_eq!(
            errors,
            ["no file `nope.bas` for the module `Nope`: looked in `.`, and `Nope` is no standard module"]
        );
    }

    /// A module no folder holds that is a standard module: its text comes from the table, under its shown name,
    /// once however many files import it (design D6 of `utf8-strings`).
    #[test]
    fn a_standard_module() {
        let (order, errors) = run_order(&["Text", "Words"], &[("Words", &["Text"])]);
        assert_eq!(errors, Vec::<String>::new());
        assert_eq!(order, ["Text", "Words"]);
    }
}
