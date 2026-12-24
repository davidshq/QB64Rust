//! `TestLoader` (design D3 of `basic-unit-tests`): the loader of a test build. The library's two files come from
//! memory under their reserved names; every other include is found as [`FileLoader`] finds it, from the virtual main
//! file's folder, which is the test file's.

use super::entry::{LIBRARY_BI, LIBRARY_BI_TEXT, LIBRARY_BM, LIBRARY_BM_TEXT};
use crate::FileLoader;
use qb64rust_base::{FileId, SourceMap};
use qb64rust_syntax::{LoadError, Loader, include_name};
use std::collections::HashMap;
use std::path::Path;

pub struct TestLoader {
    files: FileLoader,
    /// The library's files added to the map already, by name.
    library: HashMap<&'static str, FileId>,
}

impl TestLoader {
    /// As [`FileLoader::new`]: `main` the virtual main file, `main_path` its path beside the test file. `project`:
    /// the settings file's folder, its encoding and its extensions, as [`FileLoader::with_project`] takes them.
    pub fn new(
        root: &Path,
        main: FileId,
        main_path: &Path,
        project: (
            &Path,
            Option<qb64rust_base::SourceEncoding>,
            qb64rust_base::extensions::Extensions,
        ),
    ) -> TestLoader {
        TestLoader {
            files: FileLoader::new(root, main, main_path).with_project(project.0, project.1, project.2),
            library: HashMap::new(),
        }
    }

    /// As [`FileLoader::with_strings`]: the settings file's `strings` key.
    pub fn with_strings(mut self, strings: Option<qb64rust_base::StringEncoding>) -> TestLoader {
        self.files = self.files.with_strings(strings);
        self
    }

    /// As [`FileLoader::with_dependencies`]: the project's dependencies.
    pub fn with_dependencies(mut self, dependencies: Vec<qb64rust_syntax::Dependency>) -> TestLoader {
        self.files = self.files.with_dependencies(dependencies);
        self
    }

    /// As [`FileLoader::with_text`]: the test file without the `IMPORT` lines its entry point holds.
    pub fn with_text(mut self, path: &Path, bytes: Vec<u8>) -> TestLoader {
        self.files = self.files.with_text(path, bytes);
        self
    }
}

/// The library file an include names, if it names one: its name and text.
fn library_file(path: &[u8]) -> Option<(&'static str, &'static str)> {
    let name = include_name(path).to_string_lossy().replace('\\', "/");
    [(LIBRARY_BI, LIBRARY_BI_TEXT), (LIBRARY_BM, LIBRARY_BM_TEXT)]
        .into_iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(&name))
}

impl Loader for TestLoader {
    fn load(&mut self, map: &mut SourceMap, from: FileId, path: &[u8]) -> Result<FileId, LoadError> {
        let Some((name, text)) = library_file(path) else {
            return self.files.load(map, from, path);
        };
        Ok(*self
            .library
            .entry(name)
            .or_insert_with(|| map.add(name, text.as_bytes().to_vec())))
    }

    fn load_root(&mut self, map: &mut SourceMap, path: &Path) -> Result<FileId, LoadError> {
        self.files.load_root(map, path)
    }

    fn library(&mut self, name: &[u8]) -> Result<Vec<u8>, LoadError> {
        self.files.library(name)
    }

    fn folders(&self) -> HashMap<FileId, std::path::PathBuf> {
        self.files.folders()
    }

    fn load_module(
        &mut self,
        map: &mut SourceMap,
        from: FileId,
        name: &str,
        path: Option<&[u8]>,
    ) -> Result<FileId, qb64rust_syntax::modules::ModuleLoadError> {
        self.files.load_module(map, from, name, path)
    }

    fn main_encoding(&self, main: FileId) -> Option<qb64rust_base::SourceEncoding> {
        self.files.main_encoding(main)
    }

    fn main_extensions(&self, main: FileId) -> qb64rust_base::extensions::Extensions {
        self.files.main_extensions(main)
    }

    fn project_strings(&self) -> Option<qb64rust_base::StringEncoding> {
        self.files.project_strings()
    }

    fn use_strings(&mut self, map: &mut SourceMap, main: FileId, strings: qb64rust_base::StringEncoding) {
        self.files.use_strings(map, main, strings);
    }

    fn unfetched(&self) -> Vec<String> {
        self.files.unfetched()
    }

    fn searches_dependencies(&self) -> bool {
        self.files.searches_dependencies()
    }

    fn is_dependency_file(&self, file: FileId) -> bool {
        self.files.is_dependency_file(file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_library_comes_from_memory_and_the_rest_from_disk() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("math.bm"), "SUB Helper\nEND SUB\n").unwrap();
        let main_path = d.path().join("math_test.bas.test-entry.bas");
        let mut map = SourceMap::new();
        let main = map.add(main_path.to_string_lossy(), Vec::new());
        let mut loader = TestLoader::new(
            d.path(),
            main,
            &main_path,
            (d.path(), None, qb64rust_base::extensions::Extensions::OFF),
        );
        let bi = loader.load(&mut map, main, b"qb64rust-test/qbtest.bi").unwrap();
        assert_eq!(&*map.file(bi).bytes, LIBRARY_BI_TEXT.as_bytes());
        // The same file again, whatever the separator or case.
        assert_eq!(loader.load(&mut map, main, b"QB64RUST-TEST\\QBTEST.BI").unwrap(), bi);
        let bm = loader.load(&mut map, main, b"qb64rust-test/qbtest.bm").unwrap();
        assert_eq!(&*map.file(bm).bytes, LIBRARY_BM_TEXT.as_bytes());
        let helper = loader.load(&mut map, main, b"math.bm").unwrap();
        assert_eq!(&*map.file(helper).bytes, b"SUB Helper\nEND SUB\n");
        assert!(loader.load(&mut map, main, b"none.bm").is_err());
    }
}
