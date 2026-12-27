//! One parse of a program (design D2): the main document and the files it includes, from the open documents first
//! and the disk second, with what is needed to answer requests about them.

use crate::encoding::{Columns, Encoding};
use crate::uri::{from_path, path_key, to_path};
use lsp_types::{DiagnosticSeverity, Range, Uri};
use qb64rust_base::{Diagnostic, FileId, MAX_SOURCE_LEN, Severity, SourceMap, Span};
use qb64rust_syntax::program::Tree;
use qb64rust_syntax::{LoadError, Loader, ParsedProgram, include_places, parse_settled_strict};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// What the editor shows at `$DEBUG`, as information, in place of the command line's warning.
pub const DEBUG_HINT: &str = "$DEBUG is not needed here: press F5 in VS Code to debug any program. It only sets \
                              `_DEBUG_` and `_SOCKETS_` for `$IF`.";

/// An open document as the parser reads it: the bytes of its text in its encoding.
#[derive(Clone, Debug)]
pub struct OpenFile {
    pub uri: Uri,
    pub bytes: Arc<[u8]>,
    pub encoding: Encoding,
}

/// One file of a parse: where it is, and how its byte columns map to the editor's.
pub struct FileInfo {
    pub uri: Uri,
    pub key: String,
    pub columns: Columns,
    /// The encoding the client names for the file when it is an open document; `None` for a file read from disk.
    pub open: Option<Encoding>,
}

/// The parse of one program.
pub struct Analysis {
    pub map: SourceMap,
    pub parsed: ParsedProgram,
    /// Indexed by [`FileId`]: the main file first, then each included file in the order it was loaded.
    pub files: Vec<FileInfo>,
    /// The settings file's canonical folder, where `IMPORT` looks after the importing file's folder.
    pub project_folder: Option<PathBuf>,
}

impl Analysis {
    pub fn info(&self, file: FileId) -> &FileInfo {
        &self.files[file.0 as usize]
    }

    /// The standard module whose file `file` is (OpenSpec change `utf8-strings`, design D6): its text is in the
    /// compiler, and no file on disk holds it, so no location may point into it.
    pub fn standard_module(&self, file: FileId) -> Option<&'static qb64rust_builtins::StandardModule> {
        qb64rust_builtins::standard_module_file(&self.map.file(file).name)
    }

    /// The file of the document `key` in this parse, when the parse covers it.
    pub fn file_of(&self, key: &str) -> Option<FileId> {
        self.files
            .iter()
            .position(|f| f.key == key)
            .map(|i| FileId(qb64rust_base::to_u32(i)))
    }

    /// The first tree of `file`: for the main file its own (tree 0), for an included file its first inclusion.
    pub fn tree(&self, file: FileId) -> Option<&Tree> {
        self.parsed.trees.iter().find(|t| t.file == file)
    }

    /// The editor range of a span.
    pub fn range(&self, span: Span) -> Range {
        let file = self.map.file(span.file);
        let columns = &self.info(span.file).columns;
        Range::new(columns.position(file, span.start), columns.position(file, span.end))
    }

    /// The parser's diagnostics, as [`Analysis::lsp_diagnostics`] publishes them.
    pub fn parse_diagnostics(&self) -> Vec<(FileId, Vec<lsp_types::Diagnostic>)> {
        let list: Vec<Diagnostic> = self
            .parsed
            .trees
            .iter()
            .flat_map(|t| t.diagnostics.list().iter().cloned())
            .collect();
        self.lsp_diagnostics(&list)
    }

    /// The diagnostics `list` (the parser's, or a check's) for every file this parse covered, each file once (an
    /// empty list for a file without any), in [`FileId`] order; within a file in the order of `list`. A diagnostic
    /// given twice (a file included twice) is published once. The warning at `$DEBUG` is published as [`DEBUG_HINT`].
    pub fn lsp_diagnostics(&self, list: &[Diagnostic]) -> Vec<(FileId, Vec<lsp_types::Diagnostic>)> {
        let mut per_file: Vec<Vec<lsp_types::Diagnostic>> = self.files.iter().map(|_| Vec::new()).collect();
        let mut seen = std::collections::HashSet::new();
        for d in list {
            if !seen.insert((d.span, d.message.clone())) {
                continue;
            }
            let mark = if d.unsupported { "not supported yet: " } else { "" };
            per_file[d.span.file.0 as usize].push(lsp_types::Diagnostic {
                range: self.range(d.span),
                severity: Some(match d.severity {
                    _ if d.is_debug_warning() => DiagnosticSeverity::INFORMATION,
                    Severity::Error => DiagnosticSeverity::ERROR,
                    Severity::Warning => DiagnosticSeverity::WARNING,
                }),
                source: Some("qb64rust".to_string()),
                // A lint warning's code (spec `compiler/lints`, "Codes"), which the editor shows beside the message.
                code: d.code.map(|c| lsp_types::NumberOrString::String(c.to_string())),
                // The old compiler's wording on a line of its own, as the CLI's note (`m3-old-wording-notes`).
                message: match d.old_wording() {
                    _ if d.is_debug_warning() => DEBUG_HINT.to_string(),
                    Some(old) => format!("{mark}{}\nQB64pe: {old}", d.message),
                    None => format!("{mark}{}", d.message),
                },
                ..lsp_types::Diagnostic::default()
            });
        }
        for (i, diags) in per_file.iter_mut().enumerate() {
            if let Some(d) = self.open_as_another_encoding(FileId(qb64rust_base::to_u32(i))) {
                diags.insert(0, d);
            }
        }
        per_file
            .into_iter()
            .enumerate()
            .map(|(i, d)| (FileId(qb64rust_base::to_u32(i)), d))
            .collect()
    }

    /// The warning for a UTF-8 file that the client has open in a single-byte encoding, at its first line (spec
    /// `editor/language-server`, "A UTF-8 file open in another encoding"; design D10 of `utf8-source`). The parse
    /// still reads the bytes that encoding gives, which for `cp437` are the file's own.
    fn open_as_another_encoding(&self, file: FileId) -> Option<lsp_types::Diagnostic> {
        let Some(open @ Encoding::Table(..)) = self.info(file).open else {
            return None;
        };
        let tree = self.tree(file)?;
        let found = qb64rust_syntax::encoding::file_encoding(&self.map, file, tree.encoding);
        if !found.is_utf8() {
            return None;
        }
        let how = match found.by {
            qb64rust_syntax::encoding::DeclaredBy::Line(_) => "by its `'$ENCODING:UTF8` line",
            _ => "by `encoding = \"utf-8\"` in `qb64rust.toml`",
        };
        let (start, end) = self.map.file(file).line_content(0).unwrap_or((0, 0));
        Some(lsp_types::Diagnostic {
            range: self.range(Span::new(file, start, end)),
            severity: Some(DiagnosticSeverity::WARNING),
            source: Some("qb64rust".to_string()),
            message: format!(
                "this file is declared UTF-8 {how}, but it is open as `{}`: reopen it with the encoding UTF-8 \
                 (Reopen with Encoding)",
                open.name()
            ),
            ..lsp_types::Diagnostic::default()
        })
    }
}

/// Parses the program whose main file is `main` (key `key`). Included files are looked up as the compiler does
/// (the including file's folder, then `root`); at each place, an open document of that name is used before the
/// disk. A file read from disk is taken to be in `default`.
pub fn analyze(
    key: &str,
    main: &OpenFile,
    open: &HashMap<String, OpenFile>,
    root: &Path,
    default: Encoding,
    project: crate::ProjectDefaults,
) -> Analysis {
    let mut map = SourceMap::new();
    let path = to_path(&main.uri);
    let name = path
        .as_ref()
        .map_or_else(|| main.uri.as_str().to_string(), |p| p.to_string_lossy().into_owned());
    let id = map.add(name, main.bytes.to_vec());
    // The settings file's encoding and extensions, for the files in its folder and below it, as the compiler gives
    // them (design D2 of `utf8-source` and of `extensions-switch-enum`).
    let project = path.as_deref().and_then(project).and_then(|d| {
        Some(crate::Defaults {
            folder: std::fs::canonicalize(&d.folder).ok()?,
            ..d
        })
    });
    // Declared variables and used labels, for the whole program as a build gives them (design D4 of `edition-next`).
    let strict = project.as_ref().map(|d| d.strict).unwrap_or_default();
    let mut loader = DocLoader {
        open,
        root,
        default,
        files: Vec::new(),
        dirs: Vec::new(),
        seen: HashMap::new(),
        project,
        library_roots: Vec::new(),
    };
    loader.set_encoding(&mut map, id, path.as_deref());
    loader.record(
        &map,
        id,
        main.uri.clone(),
        key.to_string(),
        path.as_deref(),
        main.encoding,
    );
    let parsed = parse_settled_strict(qb64rust_base::Platform::host(), strict, &mut map, id, &mut loader);
    loader.record_builtins(&map, map.files().count());
    Analysis {
        map,
        parsed,
        project_folder: loader.project.map(|d| d.folder),
        files: loader.files,
    }
}

/// The [`Loader`] of a parse (design D2).
struct DocLoader<'a> {
    open: &'a HashMap<String, OpenFile>,
    root: &'a Path,
    default: Encoding,
    files: Vec<FileInfo>,
    /// The folder of each file, by [`FileId`]; `None` for a document that is not a file (`untitled:`).
    dirs: Vec<Option<PathBuf>>,
    /// Key -> file, for files loaded already (the main file is not among them, as in the driver's loader).
    seen: HashMap<String, FileId>,
    /// The settings file's canonical folder and the encoding and extensions it gives ([`DocLoader::set_encoding`]),
    /// and the project's dependencies.
    project: Option<crate::Defaults>,
    /// For each library whose descriptor was found, the folder of its files and the root it was found under, as the
    /// command line's loader keeps them (design D6 of `project-dependencies`).
    library_roots: Vec<(PathBuf, PathBuf)>,
}

impl DocLoader<'_> {
    fn record(&mut self, map: &SourceMap, id: FileId, uri: Uri, key: String, path: Option<&Path>, enc: Encoding) {
        assert_eq!(
            id.0 as usize,
            self.files.len(),
            "files are recorded in the order they are added"
        );
        let columns = enc.columns(map.file(id));
        let open = self.open.get(&key).map(|f| f.encoding);
        self.files.push(FileInfo {
            uri,
            key,
            columns,
            open,
        });
        self.dirs.push(path.and_then(Path::parent).map(Path::to_path_buf));
    }

    /// Records the files the parser added to the map itself, up to the file `end` (QB64pe's built-in files: the
    /// constants of `$COLOR`, `afterlastline.bm`). Each is named under the compiler root, as the CLI names it
    /// relative to it; it is no file of the editor's.
    fn record_builtins(&mut self, map: &SourceMap, end: usize) {
        while self.files.len() < end {
            let id = FileId(qb64rust_base::to_u32(self.files.len()));
            let path = self.root.join(&map.file(id).name);
            self.record(map, id, from_path(&path), path_key(&path), None, Encoding::DEFAULT);
        }
    }
}

impl DocLoader<'_> {
    /// The project's dependencies, as the command line finds them (never fetched).
    fn dependencies(&self) -> &[qb64rust_syntax::Dependency] {
        self.project.as_ref().map_or(&[], |d| &d.dependencies)
    }

    /// The dependency the folder `dir` belongs to, if any.
    fn dependency_of(&self, dir: Option<&Path>) -> Option<&qb64rust_syntax::Dependency> {
        let dir = qb64rust_syntax::program::canonical(dir?)?;
        let project = self.project.as_ref().map(|p| p.folder.as_path());
        qb64rust_syntax::program::dependency_holding(self.dependencies(), project, &dir)
    }

    /// Gives the file `id` at `path` the settings file's encoding and extensions when it is in that file's folder or
    /// below it; a dependency's own when it is in a dependency's folder (design D8 of `project-dependencies`).
    fn set_encoding(&self, map: &mut SourceMap, id: FileId, path: Option<&Path>) {
        let Some(project) = &self.project else {
            return;
        };
        if let Some(dep) = self.dependency_of(path.and_then(Path::parent)) {
            map.set_project_encoding(id, dep.encoding);
            map.set_project_extensions(id, dep.extensions);
            return;
        }
        let dir = path.and_then(Path::parent).and_then(|d| std::fs::canonicalize(d).ok());
        if dir.is_some_and(|d| d.starts_with(&project.folder)) {
            map.set_project_encoding(id, project.encoding);
            map.set_project_extensions(id, project.extensions);
        }
    }
}

impl Loader for DocLoader<'_> {
    fn project_strings(&self) -> Option<qb64rust_base::StringEncoding> {
        self.project.as_ref().and_then(|d| d.strings)
    }

    /// As the command line's loader: in a UTF-8 program the files of the project's folder are UTF-8 when nothing
    /// else declares them (design D2 of `utf8-strings`). The main file was given its settings before the parse, so
    /// it is given them again here.
    fn use_strings(&mut self, map: &mut SourceMap, main: FileId, strings: qb64rust_base::StringEncoding) {
        use qb64rust_base::{SourceEncoding, StringEncoding};
        if strings != StringEncoding::Utf8 {
            return;
        }
        let dir = self.dirs[main.0 as usize]
            .as_deref()
            .and_then(|d| std::fs::canonicalize(if d.as_os_str().is_empty() { Path::new(".") } else { d }).ok());
        match &mut self.project {
            Some(defaults) => {
                defaults.encoding.get_or_insert(SourceEncoding::Utf8);
            }
            None => {
                let Some(folder) = dir.clone() else {
                    return;
                };
                self.project = Some(crate::Defaults {
                    folder,
                    encoding: Some(SourceEncoding::Utf8),
                    extensions: qb64rust_base::extensions::Extensions::OFF,
                    strict: qb64rust_base::edition::Strict::default(),
                    // No settings file, so no `strings` key: the main file's line chose.
                    strings: None,
                    dependencies: Vec::new(),
                });
            }
        }
        if let (Some(project), Some(dir)) = (&self.project, dir)
            && dir.starts_with(&project.folder)
        {
            map.set_project_encoding(main, project.encoding);
        }
    }

    fn load(&mut self, map: &mut SourceMap, from: FileId, path: &[u8]) -> Result<FileId, LoadError> {
        let dir = self.dirs[from.0 as usize].clone();
        let places = include_places(path, dir.as_deref().map(|d| (d, d)), self.dependencies(), self.root);
        for place in places {
            match place {
                Ok((candidate, _)) => {
                    if let Some(id) = self.take(map, &candidate, None)? {
                        return Ok(id);
                    }
                }
                Err(why) => return Err(LoadError::Unreadable(why)),
            }
        }
        Err(LoadError::NotFound)
    }

    fn load_root(&mut self, map: &mut SourceMap, path: &Path) -> Result<FileId, LoadError> {
        let found = self.library_roots.iter().find(|(files, _)| path.starts_with(files));
        match found.map(|(_, root)| root.join(path)) {
            // A dependency's file, by its real path (design, "Risks / Trade-offs", of `project-dependencies`).
            Some(real) => self.take(map, &real, None)?.ok_or(LoadError::NotFound),
            None => {
                // Named as the old compiler names a library file: by its path under the compiler root.
                let shown = path.to_string_lossy().into_owned();
                self.take(map, &self.root.join(path), Some(shown))?
                    .ok_or(LoadError::NotFound)
            }
        }
    }

    fn unfetched(&self) -> Vec<String> {
        qb64rust_syntax::program::unusable(self.dependencies())
    }

    fn searches_dependencies(&self) -> bool {
        self.dependencies().iter().any(|d| d.folder.is_ok())
    }

    fn is_dependency_file(&self, file: FileId) -> bool {
        let dir = self.dirs.get(file.0 as usize).and_then(Option::as_deref);
        self.dependency_of(dir).is_some()
    }

    /// As the command line finds a module's file (spec `language/modules`, "Finding the module's file"): beside the
    /// importing file, then in the settings file's folder; a `FROM` path from the importing file's folder.
    fn load_module(
        &mut self,
        map: &mut SourceMap,
        from: FileId,
        name: &str,
        path: Option<&[u8]>,
    ) -> Result<FileId, qb64rust_syntax::modules::ModuleLoadError> {
        use qb64rust_syntax::modules::{ModuleLoadError, find_module_file_in, module_path_file};
        let dir = self.dirs[from.0 as usize].clone().unwrap_or_default();
        let unreadable = |e: LoadError| match e {
            LoadError::NotFound => ModuleLoadError::Unreadable("not found".into()),
            LoadError::Unreadable(why) => ModuleLoadError::Unreadable(why),
        };
        let real = match path {
            Some(path) => module_path_file(path, (&dir, &dir), self.dependencies())?.0,
            None => {
                let mut folders = vec![(dir.clone(), dir.clone())];
                if let Some(project) = &self.project
                    && std::fs::canonicalize(&dir).ok().as_ref() != Some(&project.folder)
                {
                    folders.push((project.folder.clone(), project.folder.clone()));
                }
                find_module_file_in(name, &folders, self.dependencies())?.0
            }
        };
        self.take(map, &real, None)
            .map_err(unreadable)?
            .ok_or_else(|| unreadable(LoadError::NotFound))
    }

    /// As the command line finds a descriptor: in each dependency in the table's order, then under the compiler
    /// root (design D6 of `project-dependencies`).
    fn library(&mut self, name: &[u8]) -> Result<Vec<u8>, LoadError> {
        let descriptor = qb64rust_syntax::library::descriptor_path(name);
        let deps: Vec<PathBuf> = (self.dependencies().iter())
            .filter_map(|d| d.folder.as_ref().ok().cloned())
            .collect();
        for (root, is_dep) in deps
            .into_iter()
            .map(|d| (d, true))
            .chain([(self.root.to_path_buf(), false)])
        {
            let path = root.join(&descriptor);
            let text = match self.open.get(&path_key(&path)) {
                Some(f) => f.bytes.to_vec(),
                None if path.is_file() => std::fs::read(&path).map_err(|e| LoadError::Unreadable(e.to_string()))?,
                None => continue,
            };
            let files = qb64rust_syntax::library::file_path(name, b"");
            self.library_roots.retain(|(f, _)| *f != files);
            if is_dep {
                self.library_roots.push((files, root));
            }
            return Ok(text);
        }
        Err(LoadError::NotFound)
    }
}

impl DocLoader<'_> {
    /// Loads `candidate` from the open documents or the disk into the map, as `shown` (its own path when `None`);
    /// `Ok(None)` when there is no such file.
    fn take(
        &mut self,
        map: &mut SourceMap,
        candidate: &Path,
        shown: Option<String>,
    ) -> Result<Option<FileId>, LoadError> {
        let key = path_key(candidate);
        if let Some(&id) = self.seen.get(&key) {
            return Ok(Some(id));
        }
        let (uri, bytes, enc) = if let Some(f) = self.open.get(&key) {
            (f.uri.clone(), f.bytes.to_vec(), f.encoding)
        } else if candidate.is_file() {
            let bytes = std::fs::read(candidate).map_err(|e| LoadError::Unreadable(e.to_string()))?;
            (from_path(candidate), bytes, self.default)
        } else {
            return Ok(None);
        };
        if bytes.len() > MAX_SOURCE_LEN {
            return Err(LoadError::Unreadable(format!("larger than {MAX_SOURCE_LEN} bytes")));
        }
        self.record_builtins(map, map.files().count());
        let id = map.add(shown.unwrap_or_else(|| candidate.to_string_lossy().into_owned()), bytes);
        self.set_encoding(map, id, Some(candidate));
        self.seen.insert(key.clone(), id);
        self.record(map, id, uri, key, Some(candidate), enc);
        Ok(Some(id))
    }
}
