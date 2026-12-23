//! The compiler pipeline as a library, so that tests can run each stage; `main.rs` is the command line.

pub mod build;
pub mod compile;
pub mod convert;
pub mod cpp_errors;
pub mod dependencies;
pub mod fixes;
pub mod hover;
pub mod init;
pub mod library;
pub mod lints;
pub mod output;
pub mod report;
pub mod serve;
pub mod settings;
pub mod toolchain;
pub mod unit_tests;

use qb64rust_base::edition::Strict;
use qb64rust_base::extensions::Extensions;
use qb64rust_base::fixes::Fixes;
use qb64rust_base::{Diagnostics, FileId, SourceEncoding, SourceMap};
use qb64rust_sema::Program;
use qb64rust_syntax::modules::ModuleLoadError;
use qb64rust_syntax::{Dependency, LoadError, Loader, NoLoader, ParsedProgram, include_places, parse_settled_strict};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub use qb64rust_base::STACK_SIZE;
pub use qb64rust_codegen_cpp::{Linkage, Resolved, ResolvedLibrary};

/// Runs `f` on a new thread with [`STACK_SIZE`] of stack and returns its result. A panic in `f` is passed on.
pub fn with_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let thread = std::thread::Builder::new()
        .stack_size(STACK_SIZE)
        .spawn(f)
        .expect("cannot start the compiler thread");
    match thread.join() {
        Ok(v) => v,
        Err(e) => std::panic::resume_unwind(e),
    }
}

/// The result of the front end for one program: its trees, and the typed program if parsing and checking gave no
/// errors.
pub struct Frontend {
    pub map: SourceMap,
    /// The main file.
    pub file: FileId,
    pub parsed: ParsedProgram,
    pub program: Program,
    pub diagnostics: Diagnostics,
    /// The folder on disk of each file the loader read ([`Loader::folders`]); empty for a program from memory.
    pub folders: HashMap<FileId, PathBuf>,
}

impl Frontend {
    pub fn has_errors(&self) -> bool {
        self.diagnostics.has_errors()
    }

    /// Each error rendered as `<file>:<line>:<col>: error: <message>`, one per line, in source order (the main file
    /// first, then the included files in the order they were loaded). Warnings are left out.
    pub fn render_diagnostics(&self) -> String {
        self.render(false)
    }

    /// The errors and the warnings, in source order (`-w`, spec `compiler/cli`).
    pub fn render_with_warnings(&self) -> String {
        self.render(true)
    }

    fn render(&self, warnings: bool) -> String {
        let mut list: Vec<_> = if warnings {
            self.diagnostics.list().to_vec()
        } else {
            self.diagnostics.errors().cloned().collect()
        };
        list.sort_by_key(|d| (d.span.file.0, d.span.start));
        let mut out = String::new();
        for d in list {
            out.push_str(&d.render(&self.map));
            out.push('\n');
        }
        out
    }
}

/// Finds included files on disk (design D9, measured M7): a path as written (a leading `.\` or `./` dropped) in
/// the including file's folder, then relative to the compiler root; an absolute path as written. Never relative
/// to the working directory. A file found twice (by its canonical path) is the same [`FileId`], so that
/// `$INCLUDEONCE` can recognise it.
pub struct FileLoader {
    root: PathBuf,
    /// The real folder of each file loaded, the main file's first.
    dirs: HashMap<FileId, PathBuf>,
    /// Canonical path -> file, for files loaded already.
    seen: HashMap<PathBuf, FileId>,
    /// The settings file's canonical folder, its `[project]` `encoding` and its `[extensions]`
    /// ([`FileLoader::with_project`]).
    project: Option<qb64rust_lsp::Defaults>,
    /// The project's folder as given to [`FileLoader::with_project`], where `IMPORT` looks after the importing
    /// file's folder (OpenSpec change `modules`, design D3).
    project_folder: Option<PathBuf>,
    /// Canonical path -> the text read in place of the file's own ([`FileLoader::with_text`]).
    texts: HashMap<PathBuf, Vec<u8>>,
    /// The settings file's `strings` key ([`FileLoader::with_strings`]).
    strings: Option<qb64rust_base::StringEncoding>,
    /// The project's dependencies ([`FileLoader::with_dependencies`]).
    dependencies: Vec<Dependency>,
    /// For each library whose descriptor was found, the folder of its files (`libraries/includes/<name>`) and the
    /// root it was found under: a dependency's folder or the compiler root (design D6 of `project-dependencies`).
    library_roots: Vec<(PathBuf, PathBuf)>,
}

impl FileLoader {
    /// `main` is the main file as added to the map, `main_path` where it is on disk, `root` the compiler root.
    pub fn new(root: &Path, main: FileId, main_path: &Path) -> FileLoader {
        let dir = main_path.parent().map_or_else(PathBuf::new, Path::to_path_buf);
        FileLoader {
            root: root.to_path_buf(),
            dirs: HashMap::from([(main, dir)]),
            seen: HashMap::new(),
            project: None,
            project_folder: None,
            texts: HashMap::new(),
            strings: None,
            dependencies: Vec::new(),
            library_roots: Vec::new(),
        }
    }

    /// The loader for a project with the dependencies `dependencies` (OpenSpec change `project-dependencies`): an
    /// include, a `$USELIBRARY` and an `IMPORT` also look there (design D6), and a file in a dependency's folder gets
    /// that dependency's encoding and extensions, not the project's (design D8).
    #[must_use]
    pub fn with_dependencies(mut self, dependencies: Vec<Dependency>) -> FileLoader {
        self.dependencies = dependencies;
        self
    }

    /// The loader for a program whose settings file's `[project]` `strings` key is `strings` (OpenSpec change
    /// `utf8-strings`, design D2). The main file's `$STRINGS` line goes over it.
    #[must_use]
    pub fn with_strings(mut self, strings: Option<qb64rust_base::StringEncoding>) -> FileLoader {
        self.strings = strings;
        self
    }

    /// The loader that reads `bytes` as the text of the file at `path`, wherever a program includes it. The test
    /// runner gives a test file without its `IMPORT` lines, which its entry point holds (`unit_tests/entry.rs`).
    pub fn with_text(mut self, path: &Path, bytes: Vec<u8>) -> FileLoader {
        if let Ok(canonical) = std::fs::canonicalize(path) {
            self.texts.insert(canonical, bytes);
        }
        self
    }

    /// The loader for a program whose settings file in the folder `folder` gives `encoding` and `extensions`: each
    /// file in that folder or below it gets them as its [`SourceFile::project_encoding`] (OpenSpec change
    /// `utf8-source`, design D2) and [`SourceFile::project_extensions`] (OpenSpec change `extensions-switch-enum`,
    /// design D2). A file elsewhere, such as a library's under the compiler root, gets neither.
    ///
    /// [`SourceFile::project_encoding`]: qb64rust_base::SourceFile::project_encoding
    /// [`SourceFile::project_extensions`]: qb64rust_base::SourceFile::project_extensions
    #[must_use]
    pub fn with_project(
        mut self,
        folder: &Path,
        encoding: Option<SourceEncoding>,
        extensions: Extensions,
    ) -> FileLoader {
        self.project_folder = Some(folder.to_path_buf());
        self.project = (encoding.is_some() || extensions != Extensions::OFF)
            .then(|| {
                Some(qb64rust_lsp::Defaults {
                    folder: std::fs::canonicalize(folder).ok()?,
                    encoding,
                    extensions,
                    strict: Strict::default(),
                    strings: None,
                    dependencies: Vec::new(),
                })
            })
            .flatten();
        self
    }

    /// The dependency the folder `dir` belongs to, if any.
    fn dependency_of(&self, dir: &Path) -> Option<&Dependency> {
        if self.dependencies.is_empty() {
            return None;
        }
        let dir = qb64rust_syntax::program::canonical(dir)?;
        qb64rust_syntax::program::dependency_holding(&self.dependencies, self.project_folder.as_deref(), &dir)
    }

    /// The project's encoding and extensions for a file in the folder `dir`; a dependency's own for a file in its
    /// folder (design D8 of `project-dependencies`).
    fn defaults_in(&self, dir: &Path) -> (Option<SourceEncoding>, Extensions) {
        let none = (None, Extensions::OFF);
        if let Some(dep) = self.dependency_of(dir) {
            return (dep.encoding, dep.extensions);
        }
        let Some(qb64rust_lsp::Defaults {
            folder,
            encoding,
            extensions,
            ..
        }) = self.project.as_ref()
        else {
            return none;
        };
        // A main file named without a folder (`p.bas`) is in the working directory.
        let dir = if dir.as_os_str().is_empty() {
            Path::new(".")
        } else {
            dir
        };
        match std::fs::canonicalize(dir) {
            Ok(dir) if dir.starts_with(folder) => (*encoding, *extensions),
            _ => none,
        }
    }
}

impl Loader for FileLoader {
    fn load(&mut self, map: &mut SourceMap, from: FileId, path: &[u8]) -> Result<FileId, LoadError> {
        let from_dir = self.dirs.get(&from).cloned().unwrap_or_default();
        let shown_dir = Path::new(&map.file(from).name)
            .parent()
            .map_or_else(PathBuf::new, Path::to_path_buf);
        for place in include_places(path, Some((&from_dir, &shown_dir)), &self.dependencies, &self.root) {
            match place {
                Ok((real, shown)) if real.is_file() => return self.add_file(map, &real, &shown),
                Ok(_) => {}
                Err(why) => return Err(LoadError::Unreadable(why)),
            }
        }
        Err(LoadError::NotFound)
    }

    fn load_root(&mut self, map: &mut SourceMap, path: &Path) -> Result<FileId, LoadError> {
        let found = self.library_roots.iter().find(|(files, _)| path.starts_with(files));
        let root = found.map_or(&self.root, |(_, root)| root).clone();
        let real = root.join(path);
        if !real.is_file() {
            return Err(LoadError::NotFound);
        }
        // Named as the old compiler names a library file: by its path under its folder, as the descriptor spells it.
        // A dependency's file keeps its real path (design, "Risks / Trade-offs", of `project-dependencies`).
        if root == self.root {
            self.add_file(map, &real, path)
        } else {
            self.add_file(map, &real, &real)
        }
    }

    fn library(&mut self, name: &[u8]) -> Result<Vec<u8>, LoadError> {
        let descriptor = qb64rust_syntax::library::descriptor_path(name);
        // Each dependency in the table's order, then the compiler root (design D6 of `project-dependencies`).
        let roots: Vec<PathBuf> = (self.dependencies.iter())
            .filter_map(|d| d.folder.as_ref().ok().cloned())
            .chain([self.root.clone()])
            .collect();
        for root in roots {
            let path = root.join(&descriptor);
            if path.is_file() {
                let files = qb64rust_syntax::library::file_path(name, b"");
                self.library_roots.retain(|(f, _)| *f != files);
                self.library_roots.push((files, root));
                return std::fs::read(&path).map_err(|e| LoadError::Unreadable(e.to_string()));
            }
        }
        Err(LoadError::NotFound)
    }

    fn folders(&self) -> HashMap<FileId, PathBuf> {
        self.dirs.clone()
    }

    fn load_module(
        &mut self,
        map: &mut SourceMap,
        from: FileId,
        name: &str,
        path: Option<&[u8]>,
    ) -> Result<FileId, ModuleLoadError> {
        let from_dir = self.dirs.get(&from).cloned().unwrap_or_default();
        let shown_dir = Path::new(&map.file(from).name)
            .parent()
            .map_or_else(PathBuf::new, Path::to_path_buf);
        let unreadable = |e: LoadError| match e {
            LoadError::NotFound => ModuleLoadError::Unreadable("not found".into()),
            LoadError::Unreadable(why) => ModuleLoadError::Unreadable(why),
        };
        if let Some(path) = path {
            let (real, shown) =
                qb64rust_syntax::modules::module_path_file(path, (&from_dir, &shown_dir), &self.dependencies)?;
            return self.add_file(map, &real, &shown).map_err(unreadable);
        }
        let mut folders = vec![(from_dir.clone(), shown_dir)];
        if let Some(project) = &self.project_folder {
            let same = |a: &Path, b: &Path| {
                let canon = |p: &Path| std::fs::canonicalize(if p.as_os_str().is_empty() { Path::new(".") } else { p });
                matches!((canon(a), canon(b)), (Ok(x), Ok(y)) if x == y)
            };
            if !same(project, &from_dir) {
                folders.push((project.clone(), project.clone()));
            }
        }
        let (real, shown, _) = qb64rust_syntax::modules::find_module_file_in(name, &folders, &self.dependencies)?;
        self.add_file(map, &real, &shown).map_err(unreadable)
    }

    fn unfetched(&self) -> Vec<String> {
        qb64rust_syntax::program::unusable(&self.dependencies)
    }

    fn searches_dependencies(&self) -> bool {
        self.dependencies.iter().any(|d| d.folder.is_ok())
    }

    fn is_dependency_file(&self, file: FileId) -> bool {
        self.dirs.get(&file).is_some_and(|d| self.dependency_of(d).is_some())
    }

    fn main_encoding(&self, main: FileId) -> Option<SourceEncoding> {
        self.defaults_in(self.dirs.get(&main)?).0
    }

    fn main_extensions(&self, main: FileId) -> Extensions {
        self.dirs
            .get(&main)
            .map_or(Extensions::OFF, |dir| self.defaults_in(dir).1)
    }

    fn project_strings(&self) -> Option<qb64rust_base::StringEncoding> {
        self.strings
    }

    fn use_strings(&mut self, _map: &mut SourceMap, main: FileId, strings: qb64rust_base::StringEncoding) {
        if strings != qb64rust_base::StringEncoding::Utf8 {
            return;
        }
        match &mut self.project {
            Some(defaults) => {
                defaults.encoding.get_or_insert(SourceEncoding::Utf8);
            }
            None => {
                let folder = self
                    .project_folder
                    .clone()
                    .or_else(|| self.dirs.get(&main).cloned())
                    .unwrap_or_default();
                let folder = if folder.as_os_str().is_empty() {
                    PathBuf::from(".")
                } else {
                    folder
                };
                self.project = std::fs::canonicalize(folder).ok().map(|folder| qb64rust_lsp::Defaults {
                    folder,
                    encoding: Some(SourceEncoding::Utf8),
                    extensions: Extensions::OFF,
                    strict: Strict::default(),
                    strings: None,
                    dependencies: Vec::new(),
                });
            }
        }
    }
}

impl FileLoader {
    /// Reads the file at `real` into the map as `shown`, once per file.
    fn add_file(&mut self, map: &mut SourceMap, real: &Path, shown: &Path) -> Result<FileId, LoadError> {
        let canonical = std::fs::canonicalize(real).map_err(|e| LoadError::Unreadable(e.to_string()))?;
        if let Some(&id) = self.seen.get(&canonical) {
            return Ok(id);
        }
        let bytes = match self.texts.get(&canonical) {
            Some(text) => text.clone(),
            None => std::fs::read(real).map_err(|e| LoadError::Unreadable(e.to_string()))?,
        };
        if bytes.len() > qb64rust_base::MAX_SOURCE_LEN {
            return Err(LoadError::Unreadable(format!(
                "larger than {} bytes",
                qb64rust_base::MAX_SOURCE_LEN
            )));
        }
        let id = map.add(shown.to_string_lossy().into_owned(), bytes);
        let dir = real.parent().map_or_else(PathBuf::new, Path::to_path_buf);
        let (encoding, extensions) = self.defaults_in(&dir);
        map.set_project_encoding(id, encoding);
        map.set_project_extensions(id, extensions);
        self.seen.insert(canonical, id);
        self.dirs.insert(id, dir);
        Ok(id)
    }
}

/// Lexes, parses and checks a file that includes no other (`$INCLUDE` finds no file). `name` is how the file is
/// shown in diagnostics and `#line` directives. The program is read as compiled on Windows (`$IF WIN`), so that a
/// test sees one result on either host.
pub fn frontend(name: &str, bytes: Vec<u8>) -> Frontend {
    frontend_with(name, bytes, |_| Box::new(NoLoader))
}

/// [`frontend`] with included files found by the loader `loader` makes for the main file's id. The checks that
/// read the disk are left out: [`frontend_at`] makes them.
pub fn frontend_with(name: &str, bytes: Vec<u8>, loader: impl FnOnce(FileId) -> Box<dyn Loader>) -> Frontend {
    frontend_at(qb64rust_base::Platform::Windows, name, bytes, loader, None, Fixes::OFF)
}

/// [`frontend_with`] for a program compiled on `platform` (the compiler's is the host's), with the main file on
/// disk, if given (`disk`: its path and the compiler root): then the checks of [`check_program`] that read the disk
/// are made too, as for a compile run. `fixes`: the program's fixes.
pub fn frontend_at(
    platform: qb64rust_base::Platform,
    name: &str,
    bytes: Vec<u8>,
    loader: impl FnOnce(FileId) -> Box<dyn Loader>,
    disk: Option<(&Path, &Path)>,
    fixes: Fixes,
) -> Frontend {
    frontend_strict(platform, Strict::default(), name, bytes, loader, disk, fixes)
}

/// [`frontend_at`], with `OPTION _EXPLICIT` forced when `strict.explicit` (`-e`, spec `compiler/cli`): the program is
/// checked as if it began with `OPTION _EXPLICIT`, its included files too. `strict.used_labels` makes an unused label an
/// error (the edition `next`).
pub fn frontend_strict(
    platform: qb64rust_base::Platform,
    strict: Strict,
    name: &str,
    bytes: Vec<u8>,
    loader: impl FnOnce(FileId) -> Box<dyn Loader>,
    disk: Option<(&Path, &Path)>,
    fixes: Fixes,
) -> Frontend {
    let mut map = SourceMap::new();
    let file = map.add(name, bytes);
    let mut loader = loader(file);
    let parsed = parse_settled_strict(platform, strict, &mut map, file, loader.as_mut());
    let (program, mut diagnostics) = check_program(&map, &parsed, disk, fixes);
    // Not when the `MODULE` line has an error of its own.
    if let Some(d) = module_as_main(&map, &parsed)
        && !diagnostics
            .list()
            .iter()
            .any(|e| e.span.file == d.span.file && d.span.start <= e.span.start && e.span.end <= d.span.end)
    {
        diagnostics.push(d);
    }
    let folders = loader.folders();
    Frontend {
        map,
        file,
        parsed,
        program,
        diagnostics,
        folders,
    }
}

/// The error of a module file built or checked as the main file (spec `language/modules`, "A module file is not a
/// program"; design D3 of `modules`): tree 0's first statement is a `MODULE` line. The language server reads such a
/// file as a module and does not call this.
fn module_as_main(map: &SourceMap, parsed: &ParsedProgram) -> Option<qb64rust_base::Diagnostic> {
    use qb64rust_syntax::SyntaxKind::{InactiveCode, MetaCommentStmt, MetaStmt, ModuleStmt};
    let main = parsed.main();
    let first = main
        .root()
        .child_nodes()
        .find(|n| !matches!(n.kind(), MetaStmt | MetaCommentStmt | InactiveCode))?;
    (first.kind() == ModuleStmt).then(|| {
        let name = &map.file(main.file).name;
        let msg = format!("`{name}` is a module, not a program: a program `IMPORT`s it, and that program is built");
        qb64rust_base::Diagnostic::error(first.span(), msg)
    })
}

/// The front end after the parse, for the CLI and the language server's check alike (design D2 of
/// `extension-diagnostics`): `sema`, then, when the main file's path and the compiler root are given (`disk`), the
/// checks that read the disk ([`check_exe_icon`], [`check_embedded_files`]). The diagnostics are the parse's first,
/// then the others. `fixes`: the fixes the program is built with (spec `compiler/fixes`), worked out by the caller.
pub fn check_program(
    map: &SourceMap,
    parsed: &ParsedProgram,
    disk: Option<(&Path, &Path)>,
    fixes: Fixes,
) -> (Program, Diagnostics) {
    // QB64RUST_NO_FOLD=1 turns integer constant folding off (test use only, design D5).
    let fold = std::env::var_os("QB64RUST_NO_FOLD").is_none_or(|v| v != "1");
    let (program, sema_diags) = qb64rust_sema::check_with(map, parsed, fold, fixes);
    let mut diagnostics = parsed.diagnostics();
    diagnostics.extend(sema_diags);
    // What the target does not have (design D5 of `wasm-console`); nothing for Windows and Linux.
    qb64rust_sema::check_target(&program, parsed.flags.platform(), map, &mut diagnostics);
    if let Some((path, root)) = disk {
        check_exe_icon_on(parsed.flags.platform(), &program, &mut diagnostics, path, root);
        check_embedded_files(&program, &mut diagnostics, path, root);
    }
    (program, diagnostics)
}

/// [`check_program`] for the language server, with the settings the compiler would build the program with: those of
/// the settings file found from the main file `main_path` on disk, none for a document that is not a file (design D3
/// of `fixes-switch`; design D3 and D5 of `project-settings`). The warnings of the lints that are off are dropped. A
/// settings file that cannot be used is an error on the main file's first line, `qb64rust.toml:<line>: <message>`,
/// and the program is checked with no settings, so that its other diagnostics still show; the settings returned are
/// then `None`.
fn check_with_settings(
    map: &SourceMap,
    parsed: &ParsedProgram,
    main_path: Option<&Path>,
    root: &Path,
) -> (Program, Diagnostics, Option<settings::Project>) {
    let (project, error) = match main_path.map(|m| settings::load(m, false)) {
        Some(Ok((project, _, _))) => (project, None),
        Some(Err(e)) => (settings::Project::default(), Some(e)),
        None => (settings::Project::default(), None),
    };
    let (program, mut diagnostics) = check_program(map, parsed, main_path.map(|m| (m, root)), project.fixes);
    project.lints.drop_from(&mut diagnostics);
    if let Some(e) = &error {
        let name = e.file.file_name().map_or_else(
            || settings::SETTINGS_FILE.to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        let at = e.line.map_or_else(String::new, |l| format!(":{l}"));
        let main = qb64rust_base::Span::new(parsed.main().file, 0, 0);
        diagnostics.error(main, format!("{name}{at}: {}", e.message));
    }
    (program, diagnostics, error.is_none().then_some(project))
}

/// [`check_program`] for the language server (`qb64rust_lsp::Check`): the diagnostics alone, for the main file at
/// `main_path` on disk (none for a document that is not a file) and the compiler root `root`, with the program's
/// settings ([`check_with_settings`]).
pub fn check_for_server(map: &SourceMap, parsed: &ParsedProgram, main_path: Option<&Path>, root: &Path) -> Diagnostics {
    check_with_settings(map, parsed, main_path, root).1
}

/// The main file of a checked program (one the parser reports no error in) laid out as `qb64pe -y` lays it out,
/// with `settings` (spec `compiler/format`): every line followed by CRLF. `complete`: [`format_complete`].
pub fn format_program(fe: &Frontend, settings: &qb64rust_base::layout::Settings, complete: bool) -> Vec<u8> {
    format_program_file(fe, fe.file, settings, complete)
}

/// [`format_program`] for the file `file` of the program, the main file or one it includes (`-y --program`).
pub fn format_program_file(
    fe: &Frontend,
    file: FileId,
    settings: &qb64rust_base::layout::Settings,
    complete: bool,
) -> Vec<u8> {
    qb64rust_format::format_file(&fe.map, &fe.parsed, &fe.program, file, settings, complete)
}

/// The file of `fe`'s program that is `path` on disk: the main file or an included one, as [`FileLoader`] names them
/// (each by a path to it). `None` when the program does not include it.
pub fn program_file(fe: &Frontend, path: &Path) -> Option<FileId> {
    let want = std::fs::canonicalize(path).ok()?;
    fe.map
        .files()
        .find(|(_, f)| std::fs::canonicalize(&f.name).is_ok_and(|p| p == want))
        .map(|(id, _)| id)
}

/// Whether the formatter may take the spelling of every symbol (design D3 of `include-file-program`): the front
/// end reported no error, and the main file at `main_path` is a `.bas` file (any letter case) or no file at all
/// (`None`, a document that is not a file). An include file checked alone may pass the check, but a variable made
/// by its first use there may be a declared one of its program.
pub fn format_complete(diagnostics: &Diagnostics, main_path: Option<&Path>) -> bool {
    !diagnostics.has_errors() && main_path.is_none_or(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("bas")))
}

/// [`check_program`] then [`format_program`]'s layout for the language server (`qb64rust_lsp::Format`, design D5 of
/// `m5b-formatter`): the file `file` of the program formatted, or the diagnostics when the parser reports an error
/// or the settings file cannot be used (design D5 of `project-settings`). An error of a later stage does not stop
/// it (design D1 and D4 of `include-file-program`). The `[format]` table of the program's settings file goes over
/// the client's `settings` (design D2 of `project-settings`). The output comes line by line, so that the server can
/// replace one line with the several a rewrite makes of it (design D8 of `format-statement-lines`). With `forced`
/// (a code action's edit), the two rewrite settings of `settings` win over the settings file's.
pub fn format_for_server(
    map: &SourceMap,
    parsed: &ParsedProgram,
    main_path: Option<&Path>,
    root: &Path,
    settings: &qb64rust_base::layout::Settings,
    forced: bool,
    file: FileId,
) -> Result<qb64rust_lsp::Formatted, Diagnostics> {
    let (program, diagnostics, project) = check_with_settings(map, parsed, main_path, root);
    let Some(project) = project.filter(|_| !parsed.diagnostics().has_errors()) else {
        return Err(diagnostics);
    };
    let given = *settings;
    let mut settings = given;
    settings.apply(&project.format);
    if forced {
        settings.one_statement_per_line = given.one_statement_per_line;
        settings.block_if = given.block_if;
    }
    let complete = format_complete(&diagnostics, main_path);
    let lines = qb64rust_format::format_lines(map, parsed, &program, file, &settings, complete);
    Ok(qb64rust_lsp::Formatted {
        lines,
        settings,
        diagnostics,
    })
}

/// [`check_program`] turned into the language server's semantic index (`qb64rust_lsp::Index`, design D1 of
/// `m5b-language-features`): every symbol with its hover text and scope, and the first error. The paths as for
/// [`check_for_server`].
pub fn index_for_server(
    map: &SourceMap,
    parsed: &ParsedProgram,
    main_path: Option<&Path>,
    root: &Path,
) -> qb64rust_lsp::index::SymbolIndex {
    let (program, diagnostics, _) = check_with_settings(map, parsed, main_path, root);
    hover::symbol_index(map, &program, &diagnostics)
}

/// The hooks the language server runs the front end through (`qb64rust_lsp::Hooks`): the check, the formatter,
/// the semantic index, the settings file's main program, whether a document is excluded, and what the rewrites can do.
pub fn server_hooks() -> qb64rust_lsp::Hooks {
    qb64rust_lsp::Hooks {
        check: check_for_server,
        format: format_for_server,
        index: index_for_server,
        main_of: settings::main_of,
        excluded: settings::excluded,
        rewritable: qb64rust_format::rewritable,
        project_defaults: settings::project_defaults,
    }
}

/// Which stages [`probe`] runs an input through (OpenSpec change `fuzz-front-end`, design D3): one per fuzz target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    /// The lexer and the parser, and the exact round trip of the tree.
    Parse,
    /// [`frontend`] and the round trip, then lowering and C++ generation for an accepted program of at most
    /// [`PROBE_EMIT_MAX_LEN`] bytes.
    Compile,
    /// The language server's three calls on a document that is not a file: check, format, index.
    Server,
}

/// How far [`probe`] took an input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reached {
    /// C++ was generated (`Probe::Compile` only).
    pub emitted: bool,
}

/// An input larger than this skips C++ generation in `Probe::Compile`. Only `g12_game` (160 KB) of the corpus is
/// larger: its mutants took about 5 s each to lower and emit, and add size rather than variety.
pub const PROBE_EMIT_MAX_LEN: usize = 32 * 1024;

/// Runs `bytes` as a program through the stages of `kind` and checks the properties the fuzz targets, the
/// mutation test and the fuzz regression test share (spec `testing/fuzzing`). `Err` names a property that failed.
/// A panic is not caught: the tests catch it, and libFuzzer reports it itself. Nothing is read from the disk
/// (`$INCLUDE` finds no file), and the program is read as compiled on Windows, so that both hosts agree.
pub fn probe(kind: Probe, bytes: &[u8]) -> Result<Reached, &'static str> {
    const NAME: &str = "probe.bas";
    let round_trip = |parsed: &ParsedProgram| {
        if qb64rust_syntax::tree::print(&parsed.main().green, bytes) == bytes {
            Ok(())
        } else {
            Err("round trip failed")
        }
    };
    let parse = || {
        let mut map = SourceMap::new();
        let file = map.add(NAME, bytes.to_vec());
        let parsed = parse_settled_strict(
            qb64rust_base::Platform::Windows,
            Strict::default(),
            &mut map,
            file,
            &mut NoLoader,
        );
        (map, file, parsed)
    };
    match kind {
        Probe::Parse => {
            let (_, _, parsed) = parse();
            round_trip(&parsed)?;
            Ok(Reached::default())
        }
        Probe::Compile => {
            let fe = frontend(NAME, bytes.to_vec());
            round_trip(&fe.parsed)?;
            let emitted = !fe.has_errors() && bytes.len() <= PROBE_EMIT_MAX_LEN;
            if emitted {
                // The emission that runs the most of the emitter: a debug build's, with coverage counters, the
                // record calls of a value-trace build and the frames of a call-trace build.
                let instrument = Instrument {
                    coverage: true,
                    trace: true,
                    call_trace: true,
                };
                emit_ir_debug(&fe, &lower(&fe), &Resolved::default(), instrument, None);
            }
            Ok(Reached { emitted })
        }
        Probe::Server => {
            let (map, file, parsed) = parse();
            let hooks = server_hooks();
            let root = Path::new("");
            (hooks.check)(&map, &parsed, None, root);
            let _ = (hooks.format)(
                &map,
                &parsed,
                None,
                root,
                &qb64rust_base::layout::Settings::default(),
                false,
                file,
            );
            (hooks.index)(&map, &parsed, None, root);
            Ok(Reached::default())
        }
    }
}

/// Where the icon `$EXEICON` names lies ([`named_file`]). `None` for a program without one.
pub fn exe_icon_path(fe: &Frontend, main_path: &Path, root: &Path) -> Option<PathBuf> {
    icon_path(&fe.program, main_path, root)
}

fn icon_path(program: &Program, main_path: &Path, root: &Path) -> Option<PathBuf> {
    let icon = program.settings.exe_icon.as_ref()?;
    Some(named_file(&icon.name, main_path, root))
}

/// Where a file `$EXEICON` or `$EMBED` names lies: a name that starts with `./` or `.\` in the folder of the main
/// source file `main_path` (design D4 of `m3-sound`), an absolute name as written, and any other relative name under
/// the compiler root `root`, as the old compiler looks in its own folder (design D3 of `m4-devices-continue-paths`);
/// joined onto the root, a name with one leading slash names the root of the root's drive, the old compiler's
/// reading. The rest of a `./` name is added to the folder as text, as the old compiler does (`qb64pe.bas` 3853),
/// not joined as a path: a rest that starts with a slash (`.//icons/game.ico`) stays inside the folder. (`sema`
/// keeps a drive with no slash after it, `C:icon.ico`, marked.)
fn named_file(name: &str, main_path: &Path, root: &Path) -> PathBuf {
    match qb64rust_sema::ExeIcon::beside_source(name) {
        Some(rest) => beside(main_path, &host_path(rest).to_string_lossy()),
        None if host_path(name).is_absolute() => host_path(name),
        None => root.join(host_path(name)),
    }
}

pub use qb64rust_base::host_path;

/// `rest` added as text to the folder of the file `main_path`.
fn beside(main_path: &Path, rest: &str) -> PathBuf {
    let mut path = main_path
        .parent()
        .map_or_else(std::ffi::OsString::new, |p| p.as_os_str().to_os_string());
    // A source file named without a folder lies in the working directory.
    if path.is_empty() {
        path.push(".");
    }
    // Not after a drive alone (`C:game.bas`): a separator there would name the drive's root.
    if !path.to_string_lossy().ends_with(['/', '\\', ':']) {
        path.push(std::path::MAIN_SEPARATOR_STR);
    }
    path.push(rest);
    PathBuf::from(path)
}

/// The check `sema` cannot make, since it reads no file: the icon `$EXEICON` names is there. A missing file is an
/// error at the metacommand's line, counted with the others. It names the file as the program writes it, where
/// the old compiler names the folder it looked in (`DIVERGENCES-QB64PE.md`): no diagnostic holds a folder of the machine.
/// A file that is there but is no icon ([`is_icon`]) is an error too, where both compilers' C++ build fails
/// (`verification\v29_e16_not_an_icon`; design D1 of `cpp-failure-errors`). A file that cannot be read is left to
/// the build. On Linux the icon goes into no resource, and the old compiler builds with any file there (measured,
/// task 3.2 of `m7-linux`), so only a missing one is an error.
pub fn check_exe_icon(program: &Program, diagnostics: &mut Diagnostics, main_path: &Path, root: &Path) {
    check_exe_icon_on(qb64rust_base::Platform::host(), program, diagnostics, main_path, root);
}

/// [`check_exe_icon`] for a build on `platform`, so that the front-end tests see one result on either host.
pub fn check_exe_icon_on(
    platform: qb64rust_base::Platform,
    program: &Program,
    diagnostics: &mut Diagnostics,
    main_path: &Path,
    root: &Path,
) {
    let (Some(path), Some(icon)) = (icon_path(program, main_path, root), &program.settings.exe_icon) else {
        return;
    };
    if !path.is_file() {
        let msg = format!("the file `{}` of `$EXEICON` is not found", icon.shown);
        diagnostics.error(icon.span, msg);
    } else if platform == qb64rust_base::Platform::Windows && std::fs::read(&path).is_ok_and(|bytes| !is_icon(&bytes)) {
        let msg = format!("the file `{}` of `$EXEICON` is not an icon file", icon.shown);
        diagnostics.error(icon.span, msg);
    }
}

/// The bytes start with an icon directory that `llvm-rc` can read the images of: reserved word 0, type 1, at least
/// one image, each image's 16-byte entry inside the file and its bytes (size at entry offset 8, offset at 12)
/// too. What the images hold is not looked at.
pub fn is_icon(bytes: &[u8]) -> bool {
    let word = |at: usize| bytes.get(at..at + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let dword = |at: usize| {
        bytes
            .get(at..at + 4)
            .map(|b| u64::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]])))
    };
    let (Some(0), Some(1), Some(count)) = (word(0), word(2), word(4)) else {
        return false;
    };
    count > 0
        && (0..usize::from(count)).all(|i| {
            let entry = 6 + 16 * i;
            matches!((dword(entry + 8), dword(entry + 12)),
                (Some(size), Some(offset)) if offset + size <= bytes.len() as u64)
        })
}

/// Where a file a `$EMBED` line names lies, as for the icon ([`named_file`]; design D3 of `m3-network-embed`).
pub fn embedded_path(file: &qb64rust_sema::EmbeddedFile, main_path: &Path, root: &Path) -> PathBuf {
    named_file(&file.name, main_path, root)
}

/// The check `sema` cannot make: each file a `$EMBED` line names is a file (measured, `verification\v44_x07`,
/// `x27`: a missing file and a folder). An error at the line that names the file as the program writes it, where
/// the old compiler names the folder it looked in (`DIVERGENCES-QB64PE.md` D-015).
pub fn check_embedded_files(program: &Program, diagnostics: &mut Diagnostics, main_path: &Path, root: &Path) {
    for f in &program.settings.embedded {
        if !embedded_path(f, main_path, root).is_file() {
            diagnostics.error(f.span, format!("the file `{}` of `$EMBED` is not found", f.shown));
        }
    }
}

/// The handle and bytes of each file a compiled `_EMBEDDED$` names, in file order, for the build
/// (`build::write_embedded`).
pub fn used_embedded_files(fe: &Frontend, main_path: &Path, root: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    fe.program
        .settings
        .embedded
        .iter()
        .filter(|f| f.used)
        .map(|f| {
            let path = embedded_path(f, main_path, root);
            let bytes =
                std::fs::read(&path).map_err(|e| format!("reading the embedded file {}: {e}", path.display()))?;
            Ok((f.handle.clone(), bytes))
        })
        .collect()
}

/// The IR of a checked program (one without errors). Everything the front end accepts lowers and is emitted.
pub fn lower(fe: &Frontend) -> qb64rust_ir::Program {
    qb64rust_ir::lower(&fe.program)
}

/// `--dump ir`.
pub fn dump_ir(fe: &Frontend) -> String {
    qb64rust_ir::dump(&lower(fe))
}

/// The C++ fragments of a checked program; `#line` directives name each file as the front end was given it or
/// found it. `resolved`: the files of its `DECLARE LIBRARY` blocks.
pub fn emit(fe: &Frontend, resolved: &Resolved) -> qb64rust_codegen_cpp::Fragments {
    emit_ir(fe, &lower(fe), resolved)
}

/// The C++ fragments of `ir`, the IR of `fe`'s program.
pub fn emit_ir(fe: &Frontend, ir: &qb64rust_ir::Program, resolved: &Resolved) -> qb64rust_codegen_cpp::Fragments {
    emit_ir_with(fe, ir, resolved, Instrument::NONE, None)
}

/// What a build adds to the program's C++ to watch it run. The two combine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Instrument {
    /// `--coverage`: a counter at each source statement (design D1 of `cws-whole-game`).
    pub coverage: bool,
    /// `--trace-values`: a record call at each store into a variable (OpenSpec change `value-trace`).
    pub trace: bool,
    /// `--call-trace`: a call stack in a runtime error's message (OpenSpec change `call-trace`).
    pub call_trace: bool,
}

impl Instrument {
    pub const NONE: Instrument = Instrument {
        coverage: false,
        trace: false,
        call_trace: false,
    };
    pub const COVERAGE: Instrument = Instrument {
        coverage: true,
        ..Instrument::NONE
    };
    pub const TRACE: Instrument = Instrument {
        trace: true,
        ..Instrument::NONE
    };
    pub const CALL_TRACE: Instrument = Instrument {
        call_trace: true,
        ..Instrument::NONE
    };
}

/// [`emit_ir`], with what `instrument` adds (`--coverage`, `--trace-values`), and the folder put before a relative
/// file name in a log statement's entry (`log_folder`, the working folder with its separator for a build; design D2
/// of `m4-handlers-logging-checking`).
pub fn emit_ir_with(
    fe: &Frontend,
    ir: &qb64rust_ir::Program,
    resolved: &Resolved,
    instrument: Instrument,
    log_folder: Option<&str>,
) -> qb64rust_codegen_cpp::Fragments {
    emit_ir_all(fe, ir, resolved, instrument, log_folder, false).0
}

/// [`emit_ir_with`], and with `debug` the debug symbol file of the same emitter.
fn emit_ir_all(
    fe: &Frontend,
    ir: &qb64rust_ir::Program,
    resolved: &Resolved,
    instrument: Instrument,
    log_folder: Option<&str>,
    debug: bool,
) -> (qb64rust_codegen_cpp::Fragments, Option<qb64rust_codegen_cpp::DebugInfo>) {
    let included = fe
        .map
        .files()
        .filter(|&(id, _)| id != fe.file)
        .map(|(id, f)| (id, f.name.clone()))
        .collect();
    let position = |span: qb64rust_base::Span| fe.map.file(span.file).line_col(span.start);
    let coverage = instrument.coverage.then(|| qb64rust_codegen_cpp::Coverage {
        files: coverage_files(fe),
        position: &position,
        builtins: coverage_builtins(fe),
    });
    // The same file table and hashes as a coverage record (design D7 of `value-trace`).
    let trace = instrument.trace.then(|| qb64rust_codegen_cpp::Trace {
        files: coverage_files(fe),
    });
    // The paths of a coverage record, and each procedure's header line for its name as declared (OpenSpec change
    // `call-trace`, design D6).
    let line = |file: qb64rust_base::FileId, line: u32| {
        let bytes = &fe.map.file(file).bytes;
        let text = bytes
            .split(|&b| b == b'\n')
            .nth(usize::try_from(line).ok()?.checked_sub(1)?)?;
        Some(qb64rust_base::show_bytes(text))
    };
    let call_trace = instrument.call_trace.then(|| qb64rust_codegen_cpp::CallTrace {
        files: coverage_files(fe).into_iter().map(|(path, _)| path).collect(),
        main: fe.file,
        line: &line,
    });
    let source_name = &fe.map.file(fe.file).name;
    let watch = qb64rust_codegen_cpp::Watch {
        coverage: coverage.as_ref(),
        trace: trace.as_ref(),
        call_trace: call_trace.as_ref(),
    };
    if debug {
        let (fragments, info) = qb64rust_codegen_cpp::emit_debug(
            ir,
            source_name,
            &included,
            resolved,
            watch,
            log_folder,
            &debug_files(fe),
        );
        return (fragments, Some(info));
    }
    let fragments = qb64rust_codegen_cpp::emit_with(ir, source_name, &included, resolved, watch, log_folder);
    (fragments, None)
}

/// The log folder of [`emit_ir_with`] for a build from `dir`: the folder with a separator after it unless it ends
/// in one (a drive's root, `C:\`), as the old compiler's `_STARTDIR$` gives it (libqb's `func__cwd`). A name that
/// is not ASCII is written as UTF-8, where the old compiler has the bytes of the system's code page
/// (`DIVERGENCES-QB64PE.md`).
pub fn log_folder(dir: &Path) -> String {
    let mut folder = dir.display().to_string();
    if !folder.ends_with(['/', '\\']) {
        folder.push(std::path::MAIN_SEPARATOR);
    }
    folder
}

/// Each file of the program by its index, for a coverage record: its path relative to the main file's folder (an
/// included file found elsewhere, in the compiler root, as it was found), with `/` between folders, and the FNV-1a
/// 64 hash of its bytes as 16 hex digits, which `tools\coverage\coverage.py` checks against the file it reads. A
/// standard module's file, which no disk holds, has an empty path and hash, and a record leaves it out (design D6
/// of `utf8-strings`).
pub fn coverage_files(fe: &Frontend) -> Vec<(String, String)> {
    let main_dir = Path::new(&fe.map.file(fe.file).name)
        .parent()
        .map_or_else(PathBuf::new, Path::to_path_buf);
    fe.map
        .files()
        .map(|(_, f)| {
            if qb64rust_builtins::standard_module_file(&f.name).is_some() {
                return (String::new(), String::new());
            }
            let name = Path::new(&f.name);
            let rel = name.strip_prefix(&main_dir).unwrap_or(name);
            (
                rel.to_string_lossy().replace('\\', "/"),
                format!("{:016x}", fnv1a64(&f.bytes)),
            )
        })
        .collect()
}

/// Each name token of the program's trees that stands for a built-in `sema` compiles
/// ([`qb64rust_sema::builtins::coverage_name`]), for the names of a coverage record (design D1 of
/// `m4-coverage-review`). A name after a member's dot (`r.left`) is the member's, and the name of one of the
/// program's own SUBs and FUNCTIONs is the procedure's (`FUNCTION beep`, `tests\corpus\slice\s24_proc_names`).
pub fn coverage_builtins(fe: &Frontend) -> Vec<(qb64rust_base::Span, &'static str)> {
    use qb64rust_syntax::SyntaxKind;
    let own = |name: &str| {
        let bare = name.strip_suffix('$').unwrap_or(name);
        fe.program.procs.iter().any(|p| p.name == bare)
    };
    let mut out = Vec::new();
    for tree in &fe.parsed.trees {
        let bytes = &fe.map.file(tree.file).bytes;
        let mut after_dot = false;
        for tok in tree.root().tokens() {
            if tok.kind == SyntaxKind::Ident && !after_dot {
                let text = &bytes[tok.span.start as usize..tok.span.end as usize];
                if let Some(name) = qb64rust_sema::builtins::coverage_name(text).filter(|n| !own(n)) {
                    out.push((tok.span, name));
                }
            }
            if tok.kind != SyntaxKind::Whitespace {
                after_dot = tok.kind == SyntaxKind::Dot;
            }
        }
    }
    out
}

/// The 64-bit FNV-1a hash.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// `--dump cpp`; with `instrument`, the C++ of a `--coverage` or `--trace-values` build.
pub fn dump_cpp(fe: &Frontend, resolved: &Resolved, instrument: Instrument) -> String {
    qb64rust_codegen_cpp::dump(&emit_ir_with(fe, &lower(fe), resolved, instrument, None))
}

/// Each file of the program by its index, for the debug symbol file: its path as the `#line` directives name it (as
/// the front end was given it or found it) and the FNV-1a 64 hash of its bytes, as in a coverage record.
pub fn debug_files(fe: &Frontend) -> Vec<qb64rust_codegen_cpp::DebugFile> {
    fe.map
        .files()
        .map(|(_, f)| qb64rust_codegen_cpp::DebugFile {
            path: f.name.clone(),
            hash: format!("{:016x}", fnv1a64(&f.bytes)),
        })
        .collect()
}

/// [`emit_ir_with`], and the debug symbol file of the program (design D3 of `m5-debug-build-symbols`): its fragments
/// are [`emit_ir_with`]'s.
pub fn emit_ir_debug(
    fe: &Frontend,
    ir: &qb64rust_ir::Program,
    resolved: &Resolved,
    instrument: Instrument,
    log_folder: Option<&str>,
) -> (qb64rust_codegen_cpp::Fragments, qb64rust_codegen_cpp::DebugInfo) {
    let (fragments, info) = emit_ir_all(fe, ir, resolved, instrument, log_folder, true);
    (fragments, info.expect("asked for"))
}

/// `--dump debug-info`: the debug symbol file of a debug build, with the files' paths as given to the compiler.
pub fn dump_debug_info(fe: &Frontend, resolved: &Resolved) -> String {
    emit_ir_debug(fe, &lower(fe), resolved, Instrument::NONE, None)
        .1
        .to_json()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An icon directory with `count` entries, each of `size` bytes at `offset`, padded with zeros to `len` bytes.
    fn icon(kind: u16, count: u16, size: u32, offset: u32, len: usize) -> Vec<u8> {
        let mut b = [0u16.to_le_bytes(), kind.to_le_bytes(), count.to_le_bytes()].concat();
        for _ in 0..count {
            b.extend([0u8; 8]);
            b.extend(size.to_le_bytes());
            b.extend(offset.to_le_bytes());
        }
        b.resize(len.max(b.len()), 0);
        b
    }

    /// What an icon file is for `$EXEICON` (design D1 of `cpp-failure-errors`).
    #[test]
    fn icon_files() {
        assert!(is_icon(&icon(1, 1, 40, 22, 62)));
        assert!(is_icon(&icon(1, 5, 40, 86, 126)));
        assert!(!is_icon(b"this file is text, not an icon\r\n"));
        assert!(!is_icon(&[0, 0, 1, 0]));
        assert!(!is_icon(&icon(2, 1, 40, 22, 62)), "a cursor");
        assert!(!is_icon(&icon(1, 0, 0, 0, 6)), "no image");
        assert!(!is_icon(&icon(1, 1, 40, 22, 61)), "an image past the end");
        // Two entries end at byte 38; cut at 30, the first (an empty image) is inside, the second is not.
        let mut cut = icon(1, 2, 0, 0, 0);
        cut.truncate(30);
        assert!(!is_icon(&cut), "an entry past the end");
    }

    /// The repo's icons are icon files.
    #[test]
    fn repo_icons_are_icons() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for f in [
            "tests/programs/civil-war-strategy/cws.ico",
            "tests/frontend/inc/exeicon.ico",
            "verification/v29_inc/icon.ico",
        ] {
            assert!(is_icon(&std::fs::read(repo.join(f)).unwrap()), "{f}");
        }
        assert!(!is_icon(
            &std::fs::read(repo.join("verification/v29_inc/not_an_icon.ico")).unwrap()
        ));
    }

    /// Where a file of `$EXEICON` or `$EMBED` lies by the form of its name (design D3 of
    /// `m4-devices-continue-paths`): beside the source, as written, or under the compiler root; one leading slash
    /// is the root of the compiler root's drive.
    #[test]
    fn named_file_by_the_form_of_the_name() {
        let sep = std::path::MAIN_SEPARATOR_STR;
        // An absolute name by the host's rules: a drive on Windows, a leading slash on Linux.
        let (root, elsewhere) = if cfg!(windows) {
            ("C:/root/does/not/exist", "D:/does/not/exist/a.ico")
        } else {
            ("/root/does/not/exist", "/does/not/exist/a.ico")
        };
        let (main, root) = (Path::new("dir/p.bas"), Path::new(root));
        assert_eq!(
            named_file("./a.ico", main, root),
            PathBuf::from(format!("dir{sep}a.ico"))
        );
        assert_eq!(named_file(elsewhere, main, root), PathBuf::from(elsewhere));
        assert_eq!(named_file("icons/a.ico", main, root), root.join("icons/a.ico"));
        if cfg!(windows) {
            assert_eq!(
                named_file("/does/not/exist/a.ico", main, root),
                PathBuf::from("C:/does/not/exist/a.ico")
            );
            let slashed = r"\does\not\exist\a.ico";
            assert_eq!(named_file(slashed, main, root), PathBuf::from(format!("C:{slashed}")));
        }
    }

    /// Where a `./` name of `$EXEICON` lies, by the form of the source file's name.
    #[test]
    fn beside_adds_the_rest_as_text() {
        let sep = std::path::MAIN_SEPARATOR_STR;
        for (main, rest, expected) in [
            ("p.bas", "a.ico", format!(".{sep}a.ico")),
            ("dir/p.bas", "a.ico", format!("dir{sep}a.ico")),
            ("dir/p.bas", "/sub/a.ico", format!("dir{sep}/sub/a.ico")),
        ] {
            assert_eq!(beside(Path::new(main), rest), PathBuf::from(expected), "{main} {rest}");
        }
        // A drive is Windows' only.
        if cfg!(windows) {
            for (main, rest, expected) in [("C:p.bas", "a.ico", "C:a.ico"), ("C:/p.bas", "a.ico", "C:/a.ico")] {
                assert_eq!(beside(Path::new(main), rest), PathBuf::from(expected), "{main} {rest}");
            }
        }
    }

    /// The log folder takes one separator, none at a drive's root, which already ends in one.
    #[test]
    fn log_folder_ends_in_one_separator() {
        let sep = std::path::MAIN_SEPARATOR;
        assert_eq!(log_folder(Path::new("C:/work")), format!("C:/work{sep}"));
        assert_eq!(log_folder(Path::new("C:\\")), "C:\\");
        assert_eq!(log_folder(Path::new("/")), "/");
    }
}
