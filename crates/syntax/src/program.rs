//! A whole program as parsed: one tree per file at each place it is included (design D9). The parser does no I/O;
//! included files come through a [`Loader`].

use crate::pp::{Feature, FeatureStates, MAX_ROUNDS, PpFlags, PpState, Round, settle_from};
use crate::tree::{GreenNode, Node, TreeId};
use qb64rust_base::edition::Strict;
use qb64rust_base::{Diagnostic, Diagnostics, FileId, Platform, SourceMap, Span};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The lossless tree of one file at one inclusion, with the parse errors found in it.
pub struct Tree {
    pub id: TreeId,
    pub file: FileId,
    pub green: GreenNode,
    pub diagnostics: Diagnostics,
    /// The file's `'$ENCODING` line, if it has one (OpenSpec change `utf8-source`; [`crate::encoding`]).
    pub encoding: Option<crate::encoding::EncodingLine>,
    /// The language extensions on in the file: its project's default, then its own `$EXTENSIONS` lines (OpenSpec
    /// change `extensions-switch-enum`, design D3).
    pub extensions: qb64rust_base::extensions::Extensions,
}

impl Tree {
    pub fn root(&self) -> Node<'_> {
        Node::root(&self.green, self.id, self.file)
    }
}

/// Every tree of a program; tree 0 is the main file's.
pub struct ParsedProgram {
    pub trees: Vec<Tree>,
    /// (tree, offset of an include statement) -> the tree of the file it includes.
    pub includes: HashMap<(TreeId, u32), TreeId>,
    /// The precompiler flags as settled over the whole program ([`parse_settled`]): the values every `$IF` of
    /// these trees was read with at the first line. A feature may be set though the line that sets it is not in
    /// the trees (it stands in a `$IF` branch its own flag switches off).
    pub flags: PpFlags,
    /// A named label that nothing uses is an error (the edition `next`; [`Strict`]).
    pub used_labels: bool,
    /// The older forms that the edition `next` leaves out are errors ([`Strict`]).
    pub no_old_forms: bool,
    /// The forms only the edition `next` allows ([`Strict`]).
    pub next_forms: bool,
    /// (tree, offset of the metacommand token) of each `$IF` and `$ELSEIF` that names a flag where the old
    /// compiler's two passes see different values of it; `sema` marks them "not supported yet".
    pub passes_disagree: HashSet<(TreeId, u32)>,
    /// The block nodes (tree, offset) whose closer stands in another tree (design D8 of
    /// `m4-statements-metacommands`), each with the `CrossCloser` there that ends it, not the end of its node.
    pub cross_open: HashMap<(TreeId, u32), (TreeId, u32)>,
    /// The tree of QB64pe's file included after the last line, when the program needs it (design D7 of
    /// `m3-network-embed`): parsed after the main file and its includes, with the preprocessor state the main file
    /// ended with, as if it stood after the main file's last line.
    pub after_last_line: Option<TreeId>,
    /// The tree of QB64pe's colour file (`color0.bi` or `color32.bi`) when the program has `$COLOR:0` or
    /// `$COLOR:32` (design D8 of `m3-constant-evaluation`): parsed before the main file, as the old compiler's
    /// recompile includes it before the program's first line.
    pub colors: Option<TreeId>,
    /// The libraries the program's `$USELIBRARY` lines registered, in the old compiler's order (design D7 of
    /// `m4-builtins-remaining`; measured, `verification\v58_u00`–`u26`).
    pub libraries: Vec<UsedLibrary>,
    /// The trees of the libraries' `IncAtTop` files in the order they are read (the last library's first), parsed
    /// after the colour file and before the main file.
    pub library_top: Vec<TreeId>,
    /// QB64pe's `aftermain.bas` (an `END`), parsed after the main file when a library has an `IncAfterMain` file,
    /// and the trees of those files after it, in order.
    pub after_main: Option<TreeId>,
    pub library_after_main: Vec<TreeId>,
    /// The trees of the libraries' `IncAtBottom` files, in order, parsed after those and before `afterlastline.bm`.
    pub library_bottom: Vec<TreeId>,
    /// The modules the program imports, directly or through other modules (OpenSpec change `modules`, design D3),
    /// each parsed once as a tree of its own after the main file and its includes.
    pub modules: Vec<crate::modules::ModuleTree>,
    /// The order the modules' top-level statements run in, before the main program's (indices into `modules`).
    pub module_order: Vec<usize>,
    /// (tree, offset of an `IMPORT` statement) -> the module it imports, for the lines that found one.
    pub imports: HashMap<(TreeId, u32), usize>,
}

/// A library a `$USELIBRARY` line registered (design D7 of `m4-builtins-remaining`), kept across the rounds of a
/// compile as the old compiler keeps its list (`qb64pe.bas` 1955–1976): its name as written between the quotes,
/// the file and line that named it (a library named by two lines is registered twice and its files included twice,
/// as the old compiler has it: `verification\v58_u04`, `u05`), and the files its descriptor names, loaded under the
/// compiler root when it was registered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsedLibrary {
    pub name: Vec<u8>,
    pub needy: (FileId, u32),
    pub top: Option<FileId>,
    pub after_main: Option<FileId>,
    pub bottom: Option<FileId>,
}

impl ParsedProgram {
    pub fn main(&self) -> &Tree {
        &self.trees[0]
    }

    /// Whether tree `id` is one the compiler added itself: the colour file, `aftermain.bas`, `afterlastline.bm` or
    /// a library's file.
    pub fn is_auto_tree(&self, id: TreeId) -> bool {
        self.colors == Some(id)
            || self.after_last_line == Some(id)
            || self.after_main == Some(id)
            || self.library_top.contains(&id)
            || self.library_after_main.contains(&id)
            || self.library_bottom.contains(&id)
    }

    /// For a tree of a library's file or of `aftermain.bas`, where the old compiler counts it in the main file
    /// (design D7 of `m4-builtins-remaining`): `Some(true)` for a top file, before the first line (`_ERRORLINE` 0),
    /// `Some(false)` for one after the main module (the main file's last line); `None` for any other tree.
    pub fn library_tree_is_top(&self, id: TreeId) -> Option<bool> {
        if self.library_top.contains(&id) {
            Some(true)
        } else if self.after_main == Some(id)
            || self.library_after_main.contains(&id)
            || self.library_bottom.contains(&id)
        {
            Some(false)
        } else {
            None
        }
    }

    pub fn tree(&self, id: TreeId) -> &Tree {
        &self.trees[id.0 as usize]
    }

    /// The closer of a block whose closer stands in another tree ([`Self::cross_open`]): the node the `CrossCloser`
    /// there holds (`NextStmt`, `LoopStmt`, `BlockEnd` or `ProcEnd`).
    pub fn closer_of(&self, block: Node) -> Option<Node<'_>> {
        let &(tree, offset) = self.cross_open.get(&block.key())?;
        let mut node = self.tree(tree).root();
        loop {
            let span = |n: Node| n.offset..n.offset + n.green.len;
            node = node.child_nodes().find(|n| span(*n).contains(&offset))?;
            if node.offset == offset && node.kind() == crate::SyntaxKind::CrossCloser {
                return node.child_nodes().next();
            }
        }
    }

    /// The tree an include statement brings in.
    pub fn included(&self, include: Node) -> Option<&Tree> {
        self.includes.get(&include.key()).map(|&id| self.tree(id))
    }

    /// The parse errors of all trees, in tree order.
    pub fn diagnostics(&self) -> Diagnostics {
        let mut all = Diagnostics::new();
        for t in &self.trees {
            all.extend(t.diagnostics.clone());
        }
        all
    }
}

/// Why an included file could not be loaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadError {
    NotFound,
    Unreadable(String),
}

/// Finds and reads an included file and adds it to the [`SourceMap`]. `from` is the including file; `path` is the
/// name as written in the include.
pub trait Loader {
    fn load(&mut self, map: &mut SourceMap, from: FileId, path: &[u8]) -> Result<FileId, LoadError>;

    /// Finds and reads a file by its path under the compiler root alone (the files of a `$USELIBRARY` library,
    /// design D7 of `m4-builtins-remaining`) and adds it to the map, named by that path. A loader that knows no
    /// root finds none.
    fn load_root(&mut self, _map: &mut SourceMap, _path: &std::path::Path) -> Result<FileId, LoadError> {
        Err(LoadError::NotFound)
    }

    /// The text of the descriptor of the library `name` under the compiler root
    /// ([`crate::library::descriptor_path`]); `NotFound` when there is none.
    fn library(&mut self, _name: &[u8]) -> Result<Vec<u8>, LoadError> {
        Err(LoadError::NotFound)
    }

    /// The folder on disk of each file the loader read, by file. A file's name in the map is not always its path
    /// from the working directory: a `$USELIBRARY` file is named by its path under the compiler root.
    fn folders(&self) -> std::collections::HashMap<FileId, std::path::PathBuf> {
        std::collections::HashMap::new()
    }

    /// Finds and reads the file of the module `name` that the file `from` imports, and adds it to the map (OpenSpec
    /// change `modules`, design D3). With `path` (the text after `FROM`, without its quotes), the file is that path
    /// from `from`'s folder. Without it, the file named `<name>.bas`, letter case ignored, first in `from`'s folder,
    /// then in the project's folder. A loader with no disk finds none.
    fn load_module(
        &mut self,
        _map: &mut SourceMap,
        _from: FileId,
        name: &str,
        _path: Option<&[u8]>,
    ) -> Result<FileId, crate::modules::ModuleLoadError> {
        Err(crate::modules::ModuleLoadError::NotFound {
            file: format!("{}.bas", name.to_ascii_lowercase()),
            searched: Vec::new(),
            unfetched: Vec::new(),
        })
    }

    /// The encoding a settings file gives the main file `main` (OpenSpec change `utf8-source`, design D2), which
    /// the parse sets on the file before it starts. A loader sets it on each file it adds itself. A loader that
    /// knows no settings file gives none.
    fn main_encoding(&self, _main: FileId) -> Option<qb64rust_base::SourceEncoding> {
        None
    }

    /// The language extensions a settings file turns on for the main file `main` (OpenSpec change
    /// `extensions-switch-enum`, design D2), set as [`Loader::main_encoding`] is. None by default.
    fn main_extensions(&self, _main: FileId) -> qb64rust_base::extensions::Extensions {
        qb64rust_base::extensions::Extensions::OFF
    }

    /// What a settings file's `strings` key says the program's strings hold (OpenSpec change `utf8-strings`, design
    /// D2). The main file's `$STRINGS` line goes over it. None by default.
    fn project_strings(&self) -> Option<qb64rust_base::StringEncoding> {
        None
    }

    /// Told what the program's strings hold, before the parse and before [`Loader::main_encoding`] is asked. In a
    /// UTF-8 program a loader gives the files in the project's folder UTF-8 when nothing else declares their
    /// encoding (spec `compiler/source-encoding`, "A file's encoding", step 4). The project's folder is the settings
    /// file's, or the main file's when there is none. Nothing by default.
    fn use_strings(&mut self, _map: &mut SourceMap, _main: FileId, _strings: qb64rust_base::StringEncoding) {}

    /// Why each of the project's dependencies that cannot be used cannot (OpenSpec change `project-dependencies`,
    /// design D5): "the dependency `x` is not fetched: run `qb64rust fetch`". A `$USELIBRARY` whose descriptor is
    /// found nowhere adds them to its error. None by default.
    fn unfetched(&self) -> Vec<String> {
        Vec::new()
    }

    /// Whether a `$USELIBRARY` descriptor is also looked for in the project's dependencies: at least one of them can
    /// be used. The error of a descriptor found nowhere then names them. False by default.
    fn searches_dependencies(&self) -> bool {
        false
    }

    /// Whether the file `file` lies in one of the project's dependencies (design D7 of `project-dependencies`): a
    /// module found there is a version the project chose, and the lint `hides-standard-module` is silent for it.
    /// False by default.
    fn is_dependency_file(&self, _file: FileId) -> bool {
        false
    }
}

/// One of the project's dependencies as a loader uses it (spec `compiler/dependencies`): its name as the
/// `[dependencies]` table spells it, its folder on disk (canonical) or why it cannot be used, and the encoding and
/// extensions of the `qb64rust.toml` at the top of its folder, which its files get (design D8 of
/// `project-dependencies`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    pub name: String,
    pub folder: Result<PathBuf, String>,
    pub encoding: Option<qb64rust_base::SourceEncoding>,
    pub extensions: qb64rust_base::extensions::Extensions,
}

/// The canonical form of `path` as [`Dependency::folder`] holds it: on Windows without the `\\?\` that
/// `canonicalize` puts before a drive, so that it reads as a plain path in messages. An empty path is the working
/// directory. `None` when the path does not exist.
pub fn canonical(path: &Path) -> Option<PathBuf> {
    let path = if path.as_os_str().is_empty() {
        Path::new(".")
    } else {
        path
    };
    let full = std::fs::canonicalize(path).ok()?;
    let text = full.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => Some(PathBuf::from(rest)),
        _ => Some(full),
    }
}

/// The dependency of `deps` named `name`, letter case ignored.
pub fn find_dependency<'a>(deps: &'a [Dependency], name: &str) -> Option<&'a Dependency> {
    deps.iter().find(|d| d.name.eq_ignore_ascii_case(name))
}

/// The dependency the folder `dir` (canonical) belongs to, if any. The innermost folder that holds it decides, of the
/// dependencies' and the project's (`project`, its settings file's): a library's own example, a project in
/// `examples/demo` with the dependency `path = "../.."`, keeps its files, and so does a dependency inside another.
pub fn dependency_holding<'a>(deps: &'a [Dependency], project: Option<&Path>, dir: &Path) -> Option<&'a Dependency> {
    let depth = |folder: &Path| dir.starts_with(folder).then(|| folder.components().count());
    let (at, dep) = deps
        .iter()
        .filter_map(|d| Some((depth(d.folder.as_ref().ok()?)?, d)))
        .max_by_key(|(at, _)| *at)?;
    let project = project.and_then(canonical).and_then(|p| depth(&p));
    project.is_none_or(|p| p < at).then_some(dep)
}

/// Why each dependency of `deps` that cannot be used cannot ([`Loader::unfetched`]).
pub fn unusable(deps: &[Dependency]) -> Vec<String> {
    deps.iter().filter_map(|d| d.folder.as_ref().err().cloned()).collect()
}

/// A relative name's first part and the rest (design D6 of `project-dependencies`): `toolbox64/DS/HashTable.bi`
/// gives `toolbox64` and `DS/HashTable.bi` (the rest with the host's separators). A leading `./` or `.\` is dropped
/// first, as [`include_name`] drops it. `None` for an absolute name, a name with a drive or a leading slash, and a
/// name with no separator or nothing after it.
pub fn dependency_part(written: &[u8]) -> Option<(String, PathBuf)> {
    let name = include_name(written).to_string_lossy().into_owned();
    if name.starts_with(['/', '\\']) || name.contains(':') {
        return None;
    }
    let cut = name.find(['/', '\\'])?;
    let (first, rest) = (&name[..cut], &name[cut + 1..]);
    if first.is_empty() || first == "." || first == ".." || rest.is_empty() {
        return None;
    }
    Some((first.to_string(), qb64rust_base::host_path(rest)))
}

/// One place to look for an included file ([`include_places`]): a path on disk with the name it is shown by, or
/// the reason the place cannot be used (a dependency that is not fetched).
pub type IncludePlace = Result<(PathBuf, PathBuf), String>;

/// [`include_candidates`] with the project's dependencies (spec `compiler/pipeline`, "Included files"): the including
/// file's folder, then, for a relative name whose first part names a dependency, the rest in that dependency's
/// folder (shown by its real path), then the compiler root. A dependency that cannot be used is a place of its own
/// that gives its reason, so that the include is an error rather than a file of the compiler root.
pub fn include_places(
    written: &[u8],
    from: Option<(&Path, &Path)>,
    deps: &[Dependency],
    root: &Path,
) -> Vec<IncludePlace> {
    let mut found: Vec<IncludePlace> = include_candidates(written, from, root).into_iter().map(Ok).collect();
    let dependency = dependency_part(written).and_then(|(name, rest)| Some((find_dependency(deps, &name)?, rest)));
    if let Some((dep, rest)) = dependency {
        let place = dep
            .folder
            .as_ref()
            .map(|f| (f.join(&rest), f.join(&rest)))
            .map_err(Clone::clone);
        // Before the compiler root's place, the last.
        found.insert(found.len() - 1, place);
    }
    found
}

/// The file name an include statement gives, as the old compiler reads it: the name as written (taken as UTF-8; the
/// inputs use ASCII names), a leading `.\` or `./` dropped. A loader looks a relative name up in the including
/// file's folder, then relative to the compiler root, never the working directory; an absolute name as written
/// (design D9, measured M7).
pub fn include_name(written: &[u8]) -> PathBuf {
    #[expect(clippy::disallowed_methods, reason = "a file name, not BASIC source")]
    let written = String::from_utf8_lossy(written).into_owned();
    let name = written
        .strip_prefix(".\\")
        .or_else(|| written.strip_prefix("./"))
        .unwrap_or(&written);
    PathBuf::from(name)
}

/// Where a loader looks for the file an include statement names (`written`), in order, as pairs of the path on
/// disk and the name the file is shown by ([`include_name`]). First the including file's folder (`from`: on disk,
/// and as shown; `None` for a document that is no file), with the name added to it as text, as the old compiler
/// does (`qb64pe.bas` line 3133): a name that starts with a slash, `/sub/b.bi`, stays inside that folder
/// (`verification\v78_a1`). A name with a drive (`C:\x.bi`) gets no such place. Then an absolute name as written,
/// or a relative one under the compiler root `root`. On Linux every `\` of the name is a `/`
/// ([`qb64rust_base::host_path`]).
pub fn include_candidates(written: &[u8], from: Option<(&Path, &Path)>, root: &Path) -> Vec<(PathBuf, PathBuf)> {
    let rel = qb64rust_base::host_path(&include_name(written).to_string_lossy());
    let has_drive = matches!(rel.components().next(), Some(std::path::Component::Prefix(_)));
    let beside = from
        .filter(|_| !has_drive)
        .map(|(real, shown)| (added_to(real, &rel), added_to(shown, &rel)));
    let after = if rel.is_absolute() {
        (rel.clone(), rel)
    } else {
        (root.join(&rel), root.join(&rel))
    };
    beside.into_iter().chain([after]).collect()
}

/// `rel` added as text to the folder `dir`, with a separator between them unless `dir` ends with one or with a
/// drive's colon. A folder that is empty is the working directory.
fn added_to(dir: &Path, rel: &Path) -> PathBuf {
    let starts_with_separator = rel.as_os_str().to_string_lossy().starts_with(['/', '\\']);
    if dir.as_os_str().is_empty() && !starts_with_separator {
        return rel.to_path_buf();
    }
    let mut path = if dir.as_os_str().is_empty() {
        std::ffi::OsString::from(".")
    } else {
        dir.as_os_str().to_os_string()
    };
    if !starts_with_separator && !path.to_string_lossy().ends_with(['/', '\\', ':']) {
        path.push(std::path::MAIN_SEPARATOR_STR);
    }
    path.push(rel.as_os_str());
    PathBuf::from(path)
}

/// A loader that finds no file, for tests of single files.
pub struct NoLoader;

impl Loader for NoLoader {
    fn load(&mut self, _map: &mut SourceMap, _from: FileId, _path: &[u8]) -> Result<FileId, LoadError> {
        Err(LoadError::NotFound)
    }
}

/// What the parser needs to include files (design D9): the source map and loader, the trees made so far (by id;
/// a tree's slot is filled when its file is done, so an including tree's id comes before its includes'), the
/// include map, the files that hold `$INCLUDEONCE`, and how deep the inclusion is.
pub(crate) struct Includer<'h> {
    pub(crate) map: &'h mut SourceMap,
    pub(crate) loader: &'h mut dyn Loader,
    pub(crate) trees: Vec<Option<Tree>>,
    pub(crate) includes: HashMap<(TreeId, u32), TreeId>,
    pub(crate) once: HashSet<FileId>,
    pub(crate) depth: u32,
    /// [`ParsedProgram::passes_disagree`], as the parser fills it.
    pub(crate) passes_disagree: HashSet<(TreeId, u32)>,
    /// [`ParsedProgram::cross_open`], as the parser fills it.
    pub(crate) cross_open: HashMap<(TreeId, u32), (TreeId, u32)>,
    /// The libraries registered so far, across rounds ([`UsedLibrary`]), and whether this round added one (the
    /// program is then parsed again, [`Round::again`]).
    pub(crate) libraries: &'h mut Vec<UsedLibrary>,
    pub(crate) libraries_added: bool,
}

impl<'h> Includer<'h> {
    pub(crate) fn new(
        map: &'h mut SourceMap,
        loader: &'h mut dyn Loader,
        libraries: &'h mut Vec<UsedLibrary>,
    ) -> Includer<'h> {
        Includer {
            map,
            loader,
            trees: Vec::new(),
            includes: HashMap::new(),
            once: HashSet::new(),
            depth: 0,
            passes_disagree: HashSet::new(),
            cross_open: HashMap::new(),
            libraries,
            libraries_added: false,
        }
    }

    /// Reserves the next tree id.
    pub(crate) fn next_tree(&mut self) -> TreeId {
        self.trees.push(None);
        TreeId(qb64rust_base::to_u32(self.trees.len() - 1))
    }
}

/// Parses one of QB64pe's own files or a library's (in the map already) as a tree of its own, with the
/// preprocessor state as it stands; gives the tree and the state it leaves.
fn parse_auto(inc: &mut Includer<'_>, file: FileId, pp: PpState) -> (TreeId, PpState) {
    let id = inc.next_tree();
    let bytes = inc.map.file(file).bytes.clone();
    let (tree, end, _) = crate::parser::parse_tree_with(id, file, &bytes, pp, inc, false, Vec::new());
    inc.trees[id.0 as usize] = Some(tree);
    (id, end)
}

/// Parses the main file and the files it includes through `loader`, in file order, with one preprocessor state
/// for all of them, in a round where the precompiler flags are `flags`. Also gives the settings the round met
/// and whether a condition named a flag.
/// `auto` is the source file of QB64pe's file included after the last line once a round has added it to the map;
/// `after_main_file` that of its `aftermain.bas`; `libraries` the `$USELIBRARY` libraries registered so far, whose
/// files this round parses where the old compiler includes them (design D7 of `m4-builtins-remaining`).
#[expect(clippy::too_many_arguments, reason = "the state the rounds of one compile share")]
fn parse_round(
    map: &mut SourceMap,
    main: FileId,
    loader: &mut dyn Loader,
    flags: PpFlags,
    auto: &mut Option<FileId>,
    color_file: &mut Option<FileId>,
    after_main_file: &mut Option<FileId>,
    libraries: &mut Vec<UsedLibrary>,
) -> Round<ParsedProgram> {
    let bytes = map.file(main).bytes.clone();
    let mut inc = Includer::new(map, loader, libraries);
    let id = inc.next_tree();
    let mut pp = PpState::with_flags(flags);
    let mut colors = None;
    if let Some((name, text)) = match flags.get(crate::pp::Feature::Color) {
        1 => Some((qb64rust_builtins::COLOR0_NAME, qb64rust_builtins::COLOR0)),
        2 => Some((qb64rust_builtins::COLOR32_NAME, qb64rust_builtins::COLOR32)),
        _ => None,
    } {
        let file = *color_file.get_or_insert_with(|| inc.map.add(name, text.to_vec()));
        let cid = inc.next_tree();
        let (tree, end, _) = crate::parser::parse_tree_with(cid, file, text, pp, &mut inc, false, Vec::new());
        inc.trees[cid.0 as usize] = Some(tree);
        pp = end;
        colors = Some(cid);
    }
    // The libraries' top files, the last library's first (`qb64pe.bas` 1740–1744: dependencies, registered from
    // a library's own file, come before it).
    let tops: Vec<FileId> = inc.libraries.iter().rev().filter_map(|l| l.top).collect();
    let mut library_top = Vec::new();
    // A library file read once already that held `$INCLUDEONCE` is not read again, as with `$INCLUDE`: a library
    // named twice, or pulled in by two others, is then read once (measured, `verification\v70_i1`, `i2`; the
    // Libraries Pack's `a740g/QBDS-*`). Without `$INCLUDEONCE` it is read twice (`v58_u04`).
    for file in tops {
        if inc.once.contains(&file) {
            continue;
        }
        let (tid, end) = parse_auto(&mut inc, file, pp);
        pp = end;
        library_top.push(tid);
    }
    let (tree, mut pp, _) = crate::parser::parse_tree_with(id, main, &bytes, pp, &mut inc, false, Vec::new());
    inc.trees[0] = Some(tree);
    let modules = crate::modules::load_modules(&mut inc, flags);
    // After the main module: `aftermain.bas` (an `END`), then the libraries' after-main files in order (1755–1761);
    // then their bottom files in order (1776–1780), before `afterlastline.bm`.
    let after_mains: Vec<FileId> = inc.libraries.iter().filter_map(|l| l.after_main).collect();
    let mut after_main = None;
    let mut library_after_main = Vec::new();
    if !after_mains.is_empty() {
        let file = *after_main_file.get_or_insert_with(|| {
            inc.map.add(
                qb64rust_builtins::AFTER_MAIN_NAME,
                qb64rust_builtins::AFTER_MAIN.to_vec(),
            )
        });
        let (tid, end) = parse_auto(&mut inc, file, pp);
        pp = end;
        after_main = Some(tid);
        for file in after_mains {
            if inc.once.contains(&file) {
                continue;
            }
            let (tid, end) = parse_auto(&mut inc, file, pp);
            pp = end;
            library_after_main.push(tid);
        }
    }
    let bottoms: Vec<FileId> = inc.libraries.iter().filter_map(|l| l.bottom).collect();
    let mut library_bottom = Vec::new();
    for file in bottoms {
        if inc.once.contains(&file) {
            continue;
        }
        let (tid, end) = parse_auto(&mut inc, file, pp);
        pp = end;
        library_bottom.push(tid);
    }
    let mut after_last_line = None;
    if pp.needs_after_last_line() {
        let file = *auto.get_or_insert_with(|| {
            inc.map.add(
                qb64rust_builtins::AFTER_LAST_LINE_NAME,
                qb64rust_builtins::AFTER_LAST_LINE.to_vec(),
            )
        });
        let id = inc.next_tree();
        let (tree, end, _) = crate::parser::parse_tree_with(
            id,
            file,
            qb64rust_builtins::AFTER_LAST_LINE,
            pp,
            &mut inc,
            false,
            Vec::new(),
        );
        inc.trees[id.0 as usize] = Some(tree);
        pp = end;
        after_last_line = Some(id);
    }
    let (settings, flag_named) = pp.round_facts();
    let libraries = inc.libraries.clone();
    Round {
        again: inc.libraries_added,
        result: ParsedProgram {
            trees: inc
                .trees
                .into_iter()
                .map(|t| t.expect("every tree is filled when its file is done"))
                .collect(),
            includes: inc.includes,
            flags,
            used_labels: false,
            no_old_forms: false,
            next_forms: false,
            passes_disagree: inc.passes_disagree,
            cross_open: inc.cross_open,
            after_last_line,
            colors,
            libraries,
            library_top,
            after_main,
            library_after_main,
            library_bottom,
            modules: modules.modules,
            module_order: modules.order,
            imports: modules.imports,
        },
        settings,
        flag_named,
    }
}

/// Parses a program as the old compiler compiles it: again and again until the precompiler flags no longer
/// change ([`settle`]; design D7 of `m2-console-screenhide`). Almost every program is parsed once: only one with
/// a `$IF` that names a flag can read differently in another round. The trees and diagnostics are the last
/// round's. A loader must give the same file for the same name in every round. The program is read as compiled on
/// Windows (`$IF WIN`); [`parse_settled_on`] names the platform.
pub fn parse_settled(map: &mut SourceMap, main: FileId, loader: &mut dyn Loader) -> ParsedProgram {
    parse_settled_on(Platform::Windows, map, main, loader)
}

/// [`parse_settled`] for a program compiled on `platform`, which sets the preprocessor's `WIN` and `LINUX`.
pub fn parse_settled_on(
    platform: Platform,
    map: &mut SourceMap,
    main: FileId,
    loader: &mut dyn Loader,
) -> ParsedProgram {
    parse_settled_strict(platform, Strict::default(), map, main, loader)
}

/// [`parse_settled_on`], with `OPTION _EXPLICIT` forced when `strict.explicit` (`qb64pe -e`): every round reads
/// `_EXPLICIT_` and `_EXPLICITARRAY_` as set, and the program is checked as if it began with `OPTION _EXPLICIT`
/// (measured with `qb64pe.exe -e`, 2026-11-04, the included files too).
pub fn parse_settled_strict(
    platform: Platform,
    strict: Strict,
    map: &mut SourceMap,
    main: FileId,
    loader: &mut dyn Loader,
) -> ParsedProgram {
    // What the program's strings hold: the main file's line, the settings file's key, code page 437 (design D2 of
    // `utf8-strings`).
    let strings = crate::strings::strings_line(&map.file(main).bytes)
        .or_else(|| loader.project_strings())
        .unwrap_or_default();
    map.set_strings(strings);
    loader.use_strings(map, main, strings);
    if let Some(encoding) = loader.main_encoding(main) {
        map.set_project_encoding(main, Some(encoding));
    }
    let extensions = loader.main_extensions(main);
    if extensions != qb64rust_base::extensions::Extensions::OFF {
        map.set_project_extensions(main, extensions);
    }
    let mut auto = None;
    let mut color_file = None;
    let mut after_main_file = None;
    let mut libraries = Vec::new();
    let forced: &[(Feature, u8)] = if strict.explicit {
        &[(Feature::Explicit, 1)]
    } else {
        &[]
    };
    match settle_from(FeatureStates::forcing(forced), MAX_ROUNDS, |flags| {
        parse_round(
            map,
            main,
            loader,
            flags
                .on(platform)
                .strict_conditions(strict.no_old_forms)
                .next_forms(strict.next_forms),
            &mut auto,
            &mut color_file,
            &mut after_main_file,
            &mut libraries,
        )
    }) {
        Ok((mut program, flags)) => {
            program.flags = flags.on(platform);
            program.used_labels = strict.used_labels;
            program.no_old_forms = strict.no_old_forms;
            program.next_forms = strict.next_forms;
            program
        }
        Err(mut program) => {
            // Every round but the last locks one of the seven features or adds a library, so only a program (with
            // its libraries' files) naming about 60 libraries reaches this: the last ones' files are then left out.
            let at = Span::new(main, 0, 0);
            let msg = format!(
                "the program was parsed {MAX_ROUNDS} times without settling: it names too many `$USELIBRARY` \
                 libraries (each adds a round), and those added last are left out"
            );
            program.trees[0].diagnostics.push(Diagnostic::error(at, msg));
            program
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn include_candidates_are_the_folder_then_the_root() {
        let (real, shown, root) = (Path::new("disk/src"), Path::new("src"), Path::new("root"));
        let found = include_candidates(b".\\lib.bi", Some((real, shown)), root);
        assert_eq!(
            found,
            [
                (real.join("lib.bi"), shown.join("lib.bi")),
                (root.join("lib.bi"), root.join("lib.bi"))
            ]
        );
        // A document that is no file has no folder: only the root.
        assert_eq!(
            include_candidates(b"lib.bi", None, root),
            [(root.join("lib.bi"), root.join("lib.bi"))]
        );
    }

    #[test]
    fn include_candidates_take_a_backslash_as_the_host_does() {
        let root = Path::new("root");
        let found = include_candidates(b"inc\\lib.bi", None, root);
        let rel = if cfg!(windows) { "inc\\lib.bi" } else { "inc/lib.bi" };
        assert_eq!(found, [(root.join(rel), root.join(rel))]);
    }

    /// A name with a drive is only itself. On Linux an absolute name is first added to the including file's
    /// folder as text, as the old compiler does, then taken as written.
    #[test]
    fn an_absolute_include_is_taken_as_written() {
        let abs = std::env::temp_dir().join("lib.bi");
        let found = include_candidates(
            abs.to_string_lossy().as_bytes(),
            Some((Path::new("a"), Path::new("b"))),
            Path::new("r"),
        );
        if cfg!(windows) {
            assert_eq!(found, [(abs.clone(), abs)]);
        } else {
            let (a, b) = (format!("a{}", abs.display()), format!("b{}", abs.display()));
            assert_eq!(found, [(PathBuf::from(a), PathBuf::from(b)), (abs.clone(), abs)]);
        }
    }

    /// A leading slash or backslash keeps the name inside the including file's folder (`verification\v78_a1`):
    /// the name is added to the folder as text, not joined as a path, which would start again at the root.
    #[test]
    fn a_leading_slash_stays_in_the_including_folder() {
        let (real, shown, root) = (Path::new("disk/inc"), Path::new("inc"), Path::new("root"));
        for written in ["/sub/b.bi", "\\sub\\b.bi"] {
            let found = include_candidates(written.as_bytes(), Some((real, shown)), root);
            let rel = qb64rust_base::host_path(written).display().to_string();
            assert_eq!(
                found[0],
                (
                    PathBuf::from(format!("disk/inc{rel}")),
                    PathBuf::from(format!("inc{rel}"))
                )
            );
            assert_eq!(found.len(), 2, "{found:?}");
        }
        // A folder that already ends with a separator gets none added.
        let found = include_candidates(b"b.bi", Some((Path::new("disk/"), Path::new("x/"))), root);
        assert_eq!(found[0], (PathBuf::from("disk/b.bi"), PathBuf::from("x/b.bi")));
        // A main file named without a folder is in the working directory: `./` before a leading slash.
        let found = include_candidates(b"/b.bi", Some((Path::new(""), Path::new(""))), root);
        assert_eq!(found[0], (PathBuf::from("./b.bi"), PathBuf::from("./b.bi")));
        let found = include_candidates(b"b.bi", Some((Path::new(""), Path::new(""))), root);
        assert_eq!(found[0], (PathBuf::from("b.bi"), PathBuf::from("b.bi")));
    }

    /// A relative name's first part and the rest (design D6 of `project-dependencies`).
    #[test]
    fn dependency_part_of_a_name() {
        let part = |s: &str| dependency_part(s.as_bytes());
        let rest = |s: &str| qb64rust_base::host_path(s);
        assert_eq!(
            part("toolbox64/DS/HashTable.bi"),
            Some(("toolbox64".into(), rest("DS/HashTable.bi")))
        );
        assert_eq!(
            part("Toolbox64\\DS\\HashTable.bi"),
            Some(("Toolbox64".into(), rest("DS\\HashTable.bi")))
        );
        assert_eq!(part("./lib/a.bi"), Some(("lib".into(), rest("a.bi"))));
        assert_eq!(part(".\\lib\\a.bi"), Some(("lib".into(), rest("a.bi"))));
        for none in [
            "a.bi",
            "/lib/a.bi",
            "\\lib\\a.bi",
            "C:/lib/a.bi",
            "C:lib\\a.bi",
            "lib/",
            "../lib/a.bi",
        ] {
            assert_eq!(part(none), None, "{none}");
        }
    }

    /// The dependency's place stands between the including file's folder and the compiler root; one that cannot be
    /// used gives its reason.
    #[test]
    fn include_places_with_a_dependency() {
        let dep = |name: &str, folder: Result<PathBuf, String>| Dependency {
            name: name.into(),
            folder,
            encoding: None,
            extensions: qb64rust_base::extensions::Extensions::OFF,
        };
        let (dir, root) = (Path::new("src"), Path::new("root"));
        let deps = [
            dep("tb", Ok(PathBuf::from("cache/tb"))),
            dep("gone", Err("not fetched".into())),
        ];
        let places = include_places(b"TB/x.bi", Some((dir, dir)), &deps, root);
        let rel = qb64rust_base::host_path("TB/x.bi");
        assert_eq!(
            places,
            [
                Ok((dir.join(&rel), dir.join(&rel))),
                Ok((Path::new("cache/tb").join("x.bi"), Path::new("cache/tb").join("x.bi"))),
                Ok((root.join(&rel), root.join(&rel))),
            ]
        );
        let places = include_places(b"gone/x.bi", None, &deps, root);
        assert_eq!(places[0], Err("not fetched".into()));
        // A name whose first part is no dependency's has the old places only.
        assert_eq!(include_places(b"other/x.bi", None, &deps, root).len(), 1);
    }

    /// The innermost folder decides whose a file is: a project inside its own dependency, a dependency inside another
    /// and inside the project, and a dependency that is the project's own folder.
    #[test]
    fn the_innermost_folder_holds_a_file() {
        let top = std::env::temp_dir().join(format!("qb64rust-holding-{}", std::process::id()));
        for sub in ["lib/examples/demo/src", "lib/vendor/inner", "lib/src"] {
            std::fs::create_dir_all(top.join(sub)).unwrap();
        }
        let at = |sub: &str| canonical(&top.join(sub)).unwrap();
        let dep = |name: &str, sub: &str| Dependency {
            name: name.into(),
            folder: Ok(at(sub)),
            encoding: None,
            extensions: qb64rust_base::extensions::Extensions::OFF,
        };
        let deps = [dep("lib", "lib"), dep("inner", "lib/vendor/inner")];
        let holds = |project: &str, dir: &str| {
            dependency_holding(&deps, Some(&top.join(project)), &at(dir)).map(|d| d.name.clone())
        };
        let demo = "lib/examples/demo";
        assert_eq!(holds(demo, demo), None);
        assert_eq!(holds(demo, "lib/examples/demo/src"), None);
        assert_eq!(holds(demo, "lib/src").as_deref(), Some("lib"));
        assert_eq!(holds(demo, "lib/vendor/inner").as_deref(), Some("inner"));
        assert_eq!(holds("lib", "lib/src"), None);
        assert_eq!(holds("lib", "lib/vendor/inner").as_deref(), Some("inner"));
        assert_eq!(dependency_holding(&deps, None, &top), None);
        std::fs::remove_dir_all(&top).unwrap();
    }

    /// A name with a drive is never added to the including file's folder.
    #[cfg(windows)]
    #[test]
    fn a_name_with_a_drive_is_not_added_to_the_folder() {
        let found = include_candidates(b"C:x.bi", Some((Path::new("a"), Path::new("b"))), Path::new("r"));
        assert_eq!(
            found,
            [(PathBuf::from("r").join("C:x.bi"), PathBuf::from("r").join("C:x.bi"))]
        );
    }
}
