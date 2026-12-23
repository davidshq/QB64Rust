//! Dependencies per project (OpenSpec change `project-dependencies`; spec `compiler/dependencies`): the lookup of
//! `$INCLUDE`, `$USELIBRARY` and `IMPORT` in path dependencies, and `qb64rust fetch` from local git repositories the
//! tests make. Each test works in a temporary folder with a cache of its own (`QB64RUST_DEPENDENCIES_HOME`), and
//! runs `git` on local folders only (design D9).

use crate::support::{COMPILER_LIMIT, run};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Writes `text` to `path`, making its folders.
fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A test's folder: the project in `project`, the cache in `cache`, and a compiler root with no libraries in it.
struct Project {
    dir: tempfile::TempDir,
}

impl Project {
    /// A project whose `qb64rust.toml` holds `settings`.
    fn new(settings: &str) -> Project {
        let p = Project {
            dir: tempfile::tempdir().unwrap(),
        };
        write(&p.project().join("qb64rust.toml"), settings);
        std::fs::create_dir_all(p.root()).unwrap();
        p
    }

    /// The project's folder.
    fn project(&self) -> PathBuf {
        self.dir.path().join("project")
    }

    /// The dependency cache.
    fn cache(&self) -> PathBuf {
        self.dir.path().join("cache")
    }

    /// The compiler root the builds are given.
    fn root(&self) -> PathBuf {
        self.dir.path().join("root")
    }

    /// Writes a file at `rel` under the test's folder.
    fn file(&self, rel: &str, text: &str) {
        write(&self.dir.path().join(rel), text);
    }

    /// `qb64rust` with `args` in the project's folder, with the test's cache and local git remotes allowed.
    fn qb64rust(&self, args: &[&str]) -> (Output, String) {
        self.qb64rust_with(args, &[])
    }

    /// [`Project::qb64rust`] with the variables `env` set.
    fn qb64rust_with(&self, args: &[&str], env: &[(&str, &Path)]) -> (Output, String) {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_qb64rust"));
        cmd.current_dir(self.project())
            .env("QB64RUST_DEPENDENCIES_HOME", self.cache())
            .env("QB64RUST_FETCH_ALLOW_FILE", "1")
            .envs(env.iter().copied())
            .args(args);
        let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
        #[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
        let out = format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
        (o, out)
    }

    /// The front end of `main.bas` in the project, warnings on, with the test's compiler root: `-z` writes the
    /// build's inputs without building.
    fn check(&self) -> (bool, String) {
        let root = self.root();
        let (o, out) = self.qb64rust(&["-z", "-w", "main.bas", "--include-root", &root.to_string_lossy()]);
        (o.status.success(), out.replace('\\', "/"))
    }
}

/// Spec `compiler/pipeline`, "Include from a dependency": the file comes from the dependency, and a file it includes
/// by a relative name from its own folder.
#[test]
fn include_from_a_dependency() {
    let p = Project::new("[dependencies]\ntoolbox64 = { path = \"../libs/tb\" }\n");
    p.file("libs/tb/DS/HashTable.bi", "'$INCLUDE:'../IO/File.bi'\nCONST HT = 1\n");
    p.file("libs/tb/IO/File.bi", "CONST FILE = 2\n");
    p.file(
        "project/main.bas",
        "'$INCLUDE:'toolbox64/DS/HashTable.bi'\nPRINT HT + FILE\n",
    );
    let (ok, out) = p.check();
    assert!(ok, "{out}");
}

/// Spec `compiler/pipeline`, "The including file's folder comes first".
#[test]
fn the_including_folder_comes_first() {
    let p = Project::new("[dependencies]\nlib = { path = \"../dep\" }\n");
    // Reading this copy would be an error.
    p.file("dep/a.bi", "CONST = = 1\n");
    p.file("project/lib/a.bi", "CONST BESIDE = 1\n");
    p.file("project/main.bas", "'$INCLUDE:'lib/a.bi'\nPRINT BESIDE\n");
    let (ok, out) = p.check();
    assert!(ok, "{out}");
}

/// Spec `compiler/pipeline`, "A dependency's name with a backslash and in other letter case".
#[test]
fn a_backslash_and_another_letter_case() {
    let p = Project::new("[dependencies]\ntoolbox64 = { path = \"../tb\" }\n");
    p.file("tb/DS/HashTable.bi", "CONST HT = 1\n");
    p.file(
        "project/main.bas",
        "'$INCLUDE:'Toolbox64\\DS\\HashTable.bi'\nPRINT HT\n",
    );
    let (ok, out) = p.check();
    assert!(ok, "{out}");
}

/// A library root in the Libraries Pack's layout, with a descriptor naming a bottom file.
fn library(p: &Project, root: &str, name: &str, value: u32) {
    p.file(
        &format!("{root}/libraries/descriptors/{name}.ini"),
        "[LIBRARY INCLUDES]\nIncAtBottom=lib.bm\n",
    );
    p.file(
        &format!("{root}/libraries/includes/{name}/lib.bm"),
        &format!("FUNCTION LibValue\n    LibValue = {value}\nEND FUNCTION\n"),
    );
}

/// Spec `language/external-libraries`, "A library from a dependency": the descriptor and the files come from the
/// dependency, with no `libraries` folder under the compiler root.
#[test]
fn a_library_from_a_dependency() {
    let p = Project::new("[dependencies]\npack = { path = \"../pack\" }\n");
    library(&p, "pack", "a740g/Catch", 1);
    p.file("project/main.bas", "$USELIBRARY:'a740g/Catch'\nPRINT LibValue\n");
    let (ok, out) = p.check();
    assert!(ok, "{out}");
}

/// Spec `language/external-libraries`, "A dependency's library comes before the compiler root's": the compiler
/// root's library has a file the dependency's descriptor does not name, so reading it from there would fail.
#[test]
fn a_dependencys_library_comes_first() {
    let p = Project::new("[dependencies]\npack = { path = \"../pack\" }\n");
    library(&p, "pack", "test/a", 1);
    p.file(
        "root/libraries/descriptors/test/a.ini",
        "[LIBRARY INCLUDES]\nIncAtBottom=missing.bm\n",
    );
    p.file("project/main.bas", "$USELIBRARY:'test/a'\nPRINT LibValue\n");
    let (ok, out) = p.check();
    assert!(ok, "{out}");
    // The library's file is read from the dependency, shown by its real path.
    let (_, dump) = p.qb64rust(&[
        "--dump",
        "cpp",
        "main.bas",
        "--include-root",
        &p.root().to_string_lossy(),
    ]);
    let dump = dump.replace("\\\\", "/").replace('\\', "/");
    assert!(dump.contains("pack/libraries/includes/test/a/lib.bm"), "{dump}");
}

/// Spec `language/external-libraries`, "A library not fetched": the error names the dependency and says to run
/// `qb64rust fetch`. No git runs: the git dependency has no lock file.
#[test]
fn a_library_not_fetched() {
    let p = Project::new("[dependencies]\npack = { git = \"https://example.invalid/pack\", tag = \"v1\" }\n");
    p.file("project/main.bas", "$USELIBRARY:'test/none'\n");
    let (ok, out) = p.check();
    assert!(!ok, "{out}");
    // No dependency could be searched, so the error names the compiler root alone.
    assert!(
        out.contains("no descriptor of the library `test/none` under the compiler root"),
        "{out}"
    );
    assert!(
        out.contains("the dependency `pack` is not fetched: run `qb64rust fetch`"),
        "{out}"
    );
}

/// A descriptor found nowhere, in a project with a dependency that was searched: the error says both places.
#[test]
fn a_library_in_no_dependency() {
    let p = Project::new("[dependencies]\npack = { path = \"../pack\" }\n");
    library(&p, "pack", "test/a", 1);
    p.file("project/main.bas", "$USELIBRARY:'test/none'\n");
    let (ok, out) = p.check();
    assert!(!ok, "{out}");
    assert!(
        out.contains(
            "no descriptor of the library `test/none` in the project's dependencies or under the compiler root"
        ),
        "{out}"
    );
}

/// A module file of the name, with its extension on.
fn module(name: &str) -> String {
    format!("$EXTENSIONS:MODULES\nMODULE {name}\nEXPORT Hello\nSUB Hello\n    PRINT \"hi\"\nEND SUB\n")
}

/// Spec `language/modules`, "In a dependency".
#[test]
fn a_module_in_a_dependency() {
    let p = Project::new("[dependencies]\nwordlib = { path = \"../wordlib\" }\n");
    p.file("wordlib/words.bas", &module("Words"));
    p.file("project/main.bas", "$EXTENSIONS:MODULES\nIMPORT Words\nWords.Hello\n");
    let (ok, out) = p.check();
    assert!(ok, "{out}");
}

/// Spec `language/modules`, "Two dependencies hold the module".
#[test]
fn two_dependencies_hold_the_module() {
    let p = Project::new("[dependencies]\na = { path = \"../a\" }\nb = { path = \"../b\" }\n");
    p.file("a/words.bas", &module("Words"));
    p.file("b/words.bas", &module("Words"));
    p.file("project/main.bas", "$EXTENSIONS:MODULES\nIMPORT Words\nWords.Hello\n");
    let (ok, out) = p.check();
    assert!(!ok, "{out}");
    assert!(out.contains("two files could be the module `Words`"), "{out}");
    assert!(out.contains("a/words.bas") && out.contains("b/words.bas"), "{out}");
}

/// Spec `language/modules`, "A named file in a dependency".
#[test]
fn a_named_file_in_a_dependency() {
    let p = Project::new("[dependencies]\nwordlib = { path = \"../wordlib\" }\n");
    p.file("wordlib/src/words.bas", &module("Words"));
    p.file(
        "project/main.bas",
        "$EXTENSIONS:MODULES\nIMPORT Words FROM \"wordlib/src/words.bas\"\nWords.Hello\n",
    );
    let (ok, out) = p.check();
    assert!(ok, "{out}");
}

/// Spec `language/modules`, "A newer standard module from a dependency", and spec `compiler/lints`, "A module from
/// a dependency": the dependency's `Text` is imported, and no `hides-standard-module` warning is given.
#[test]
fn a_newer_standard_module_from_a_dependency() {
    let p = Project::new("[dependencies]\ntext = { path = \"../text\" }\n");
    p.file(
        "text/text.bas",
        "$EXTENSIONS:MODULES\nMODULE Text\nEXPORT Newer\nFUNCTION Newer&\n    Newer = 2\nEND FUNCTION\n",
    );
    p.file(
        "project/main.bas",
        "$EXTENSIONS:MODULES\nIMPORT Text\nPRINT Text.Newer\n",
    );
    let hides = "so the standard module `Text` is not used";
    let (ok, out) = p.check();
    assert!(ok, "{out}");
    assert!(!out.contains(hides), "{out}");
    // The same file beside the program gets the warning.
    p.file(
        "project/text.bas",
        "$EXTENSIONS:MODULES\nMODULE Text\nEXPORT Newer\nFUNCTION Newer&\n    Newer = 2\nEND FUNCTION\n",
    );
    let (ok, out) = p.check();
    assert!(ok, "{out}");
    assert!(out.contains(hides), "{out}");
}

/// Spec `compiler/dependencies`, "Not fetched": a git dependency with no lock file is an error at the include,
/// which says to run `qb64rust fetch`; and an `IMPORT` names it too. No git runs.
#[test]
fn a_build_does_not_fetch() {
    let p = Project::new("[dependencies]\ntoolbox64 = { git = \"https://example.invalid/tb\", rev = \"32f2b70\" }\n");
    p.file("project/main.bas", "'$INCLUDE:'toolbox64/DS/HashTable.bi'\n");
    let (ok, out) = p.check();
    assert!(!ok, "{out}");
    assert!(out.contains("main.bas:1:"), "{out}");
    assert!(
        out.contains("the dependency `toolbox64` is not fetched: run `qb64rust fetch`"),
        "{out}"
    );
    assert!(
        !p.project().join("qb64rust.lock").exists(),
        "a build wrote the lock file"
    );
    assert!(!p.cache().exists(), "a build made the cache");
    p.file("project/main.bas", "$EXTENSIONS:MODULES\nIMPORT Words\n");
    let (ok, out) = p.check();
    assert!(!ok, "{out}");
    assert!(
        out.contains("no file `words.bas`") && out.contains("the dependency `toolbox64` is not fetched"),
        "{out}"
    );
    // A program that does not reach the dependency builds.
    p.file("project/main.bas", "PRINT 1\n");
    let (ok, out) = p.check();
    assert!(ok, "{out}");
}

/// Spec `compiler/dependencies`, "A path dependency that is missing".
#[test]
fn a_missing_path_dependency() {
    let p = Project::new("[dependencies]\nmylib = { path = \"../shared/mylib\" }\n");
    p.file("project/main.bas", "'$INCLUDE:'mylib/a.bi'\n");
    let (ok, out) = p.check();
    assert!(!ok, "{out}");
    assert!(
        out.contains("shared/mylib") && out.contains("of the dependency `mylib` does not exist"),
        "{out}"
    );
}

/// Spec `compiler/dependencies`, "A module library with its own settings" and "A library without settings": a
/// dependency's own `qb64rust.toml` turns `MODULES` on for its files, and the project's settings do not reach a
/// dependency without one.
#[test]
fn a_dependencys_own_settings() {
    let p = Project::new(
        "[project]\nedition = \"next\"\n\n[dependencies]\nwordlib = { path = \"../wordlib\" }\nold = { path = \"../old\" }\n",
    );
    p.file("wordlib/qb64rust.toml", "[project]\nedition = \"next\"\n");
    p.file(
        "wordlib/words.bas",
        "MODULE Words\nEXPORT Hello\nSUB Hello\n    PRINT \"hi\"\nEND SUB\n",
    );
    // `Import` is a word of the extension `MODULES`; with no extensions it is a SUB's name.
    p.file("old/a.bi", "SUB Import\nEND SUB\n");
    p.file("project/main.bas", "IMPORT Words\n'$INCLUDE:'old/a.bi'\nWords.Hello\n");
    let (ok, out) = p.check();
    assert!(ok, "{out}");
}

/// Spec `compiler/dependencies`, "A library's own example": the project's settings reach its own files, though its
/// folder lies in the dependency's, and the library's files keep the library's.
#[test]
fn a_project_inside_its_dependency() {
    let p = Project::new("");
    p.file("project/words.bas", &module("Words"));
    p.file("project/old.bi", "SUB Import\nEND SUB\n");
    p.file(
        "project/examples/demo/qb64rust.toml",
        "[project]\nedition = \"next\"\n\n[dependencies]\nlib = { path = \"../..\" }\n",
    );
    p.file(
        "project/examples/demo/main.bas",
        "IMPORT Words\n'$INCLUDE:'lib/old.bi'\nDIM n AS LONG = 5\nPRINT n\nWords.Hello()\n",
    );
    let root = p.root();
    let (o, out) = p.qb64rust(&[
        "-z",
        "examples/demo/main.bas",
        "--include-root",
        &root.to_string_lossy(),
    ]);
    assert!(o.status.success(), "{out}");
}

/// Runs `git` with `args` in `dir`, with an author and no system or user settings in the way; its output.
fn git(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "core.autocrlf=false",
            "-c",
            "init.defaultBranch=main",
            "-c",
            "core.longpaths=true",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "tag.gpgsign=false",
        ])
        .args(args)
        .output()
        .expect("git runs");
    #[expect(clippy::disallowed_methods, reason = "git's own output")]
    let (out, err) = (String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    assert!(o.status.success(), "git {args:?}: {out}{err}");
    out.trim().to_string()
}

/// A local repository at `dir` (design D9): `a.bi` committed and tagged `v1`, then changed in a second commit on
/// `main`. Gives the two commits.
fn repository(dir: &Path) -> (String, String) {
    std::fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "--quiet"]);
    write(&dir.join("a.bi"), "CONST A = 1\n");
    git(dir, &["add", "a.bi"]);
    git(dir, &["commit", "--quiet", "-m", "first"]);
    git(dir, &["tag", "v1"]);
    let first = git(dir, &["rev-parse", "HEAD"]);
    let second = commit(dir, "CONST A = 2\n");
    (first, second)
}

/// A new commit on the repository's `main` that sets `a.bi` to `text`; gives the commit.
fn commit(dir: &Path, text: &str) -> String {
    write(&dir.join("a.bi"), text);
    git(dir, &["commit", "--quiet", "-am", "next"]);
    git(dir, &["rev-parse", "HEAD"])
}

/// The URL of a local repository as the settings file writes it.
fn url(dir: &Path) -> String {
    dir.to_string_lossy().replace('\\', "/")
}

/// The lock file of a project.
fn lock(p: &Project) -> String {
    let bytes = std::fs::read(p.project().join("qb64rust.lock")).unwrap_or_default();
    #[expect(clippy::disallowed_methods, reason = "a lock file is TOML, which is UTF-8")]
    let text = String::from_utf8_lossy(&bytes).into_owned();
    text
}

/// Spec `compiler/dependencies`, "Written by fetch", "The lock file's commit is kept", "A branch moved on" and "A
/// changed pin"; and a fetched dependency used by `$INCLUDE`.
#[test]
fn fetch_writes_and_keeps_the_lock_file() {
    let p = Project::new("");
    let remote = p.dir.path().join("remote");
    let (first, second) = repository(&remote);
    let settings = |pin: &str| format!("[dependencies]\ntb = {{ git = \"{}\", {pin} }}\n", url(&remote));
    p.file("project/qb64rust.toml", &settings("tag = \"v1\""));
    let (o, out) = p.qb64rust(&["fetch"]);
    assert!(o.status.success(), "{out}");
    assert_eq!(out.trim(), format!("tb {} fetched", &first[..8]));
    let text = lock(&p);
    assert!(
        text.contains("name = \"tb\"") && text.contains("tag = \"v1\""),
        "{text}"
    );
    assert!(text.contains(&format!("commit = \"{first}\"")), "{text}");
    // The fetched file is included.
    p.file("project/main.bas", "'$INCLUDE:'tb/a.bi'\nPRINT A\n");
    let (ok, out) = p.check();
    assert!(ok, "{out}");
    // A branch: its commit is kept while `main` moves on, until `--update`.
    p.file("project/qb64rust.toml", &settings("branch = \"main\""));
    let (o, out) = p.qb64rust(&["fetch"]);
    assert!(o.status.success(), "{out}");
    assert!(lock(&p).contains(&format!("commit = \"{second}\"")), "{}", lock(&p));
    let third = commit(&remote, "CONST A = 3\n");
    let (_, out) = p.qb64rust(&["fetch"]);
    assert_eq!(out.trim(), format!("tb {} cached", &second[..8]));
    assert!(lock(&p).contains(&format!("commit = \"{second}\"")), "{}", lock(&p));
    let (o, out) = p.qb64rust(&["fetch", "--update"]);
    assert!(o.status.success(), "{out}");
    assert_eq!(out.trim(), format!("tb {} updated", &third[..8]));
    assert!(lock(&p).contains(&format!("commit = \"{third}\"")), "{}", lock(&p));
    // A changed pin is resolved again.
    p.file(
        "project/qb64rust.toml",
        &settings(&format!("rev = \"{}\"", &first[..7])),
    );
    let (o, out) = p.qb64rust(&["fetch"]);
    assert!(o.status.success(), "{out}");
    let text = lock(&p);
    assert!(
        text.contains(&format!("rev = \"{}\"", &first[..7])) && text.contains(&first),
        "{text}"
    );
}

/// Spec `compiler/dependencies`, "Entries removed", "A pin that names nothing" and "An unknown name".
#[test]
fn fetch_errors_and_removed_entries() {
    let p = Project::new("");
    let remote = p.dir.path().join("remote");
    repository(&remote);
    let settings = |pin: &str| format!("[dependencies]\ntb = {{ git = \"{}\", {pin} }}\n", url(&remote));
    p.file("project/qb64rust.toml", &settings("tag = \"v1\""));
    let (o, out) = p.qb64rust(&["fetch"]);
    assert!(o.status.success(), "{out}");
    let before = lock(&p);
    p.file("project/qb64rust.toml", &settings("tag = \"v9\""));
    let (o, out) = p.qb64rust(&["fetch"]);
    assert!(!o.status.success(), "{out}");
    assert!(
        out.contains("the dependency `tb`") && out.contains("tag = \"v9\""),
        "{out}"
    );
    assert_eq!(lock(&p), before, "a failed fetch changed the lock file");
    let (o, out) = p.qb64rust(&["fetch", "--update", "nosuch"]);
    assert!(!o.status.success(), "{out}");
    assert!(out.contains("`nosuch`") && out.contains("`tb`"), "{out}");
    p.file(
        "project/qb64rust.toml",
        "[dependencies]\nmine = { path = \"../mine\" }\n",
    );
    let (o, out) = p.qb64rust(&["fetch"]);
    assert!(o.status.success(), "{out}");
    assert!(!lock(&p).contains("tb"), "{}", lock(&p));
}

/// Spec `compiler/dependencies`, "Run from a git hook": git sets `GIT_DIR` there, and the fetch leaves that
/// repository alone. Its branch `mine`, which the remote has not, was deleted before.
#[test]
fn fetch_from_a_git_hook() {
    let p = Project::new("");
    let remote = p.dir.path().join("remote");
    repository(&remote);
    let own = p.dir.path().join("own");
    repository(&own);
    git(&own, &["branch", "mine"]);
    git(&own, &["remote", "add", "origin", &url(&remote)]);
    let refs = git(&own, &["for-each-ref"]);
    p.file(
        "project/qb64rust.toml",
        &format!("[dependencies]\ntb = {{ git = \"{}\" }}\n", url(&remote)),
    );
    for args in [&["fetch"][..], &["fetch", "--update"]] {
        let env = [("GIT_DIR", &*own.join(".git")), ("GIT_WORK_TREE", &*own)];
        let (o, out) = p.qb64rust_with(args, &env);
        assert!(o.status.success(), "{out}");
        assert_eq!(git(&own, &["for-each-ref"]), refs, "{args:?}");
    }
}

/// Spec `compiler/dependencies`, "Another default branch": renamed, and then another one chosen while the old one
/// stays.
#[test]
fn fetch_follows_the_default_branch() {
    let p = Project::new("");
    let remote = p.dir.path().join("remote");
    repository(&remote);
    p.file(
        "project/qb64rust.toml",
        &format!("[dependencies]\ntb = {{ git = \"{}\" }}\n", url(&remote)),
    );
    let (o, out) = p.qb64rust(&["fetch"]);
    assert!(o.status.success(), "{out}");
    for change in [&["branch", "-m", "trunk"][..], &["switch", "--quiet", "-c", "v2"]] {
        git(&remote, change);
        let now = commit(&remote, &format!("CONST A = {}\n", change.len()));
        let (o, out) = p.qb64rust(&["fetch", "--update"]);
        assert!(o.status.success(), "{change:?}: {out}");
        assert_eq!(out.trim(), format!("tb {} updated", &now[..8]), "{change:?}");
    }
}

/// Spec `compiler/dependencies`, "A damaged lock file" and "A lock file of a newer version": `fetch` leaves both as
/// they are, and `fetch --update` writes only the damaged one anew.
#[test]
fn a_lock_file_that_cannot_be_used() {
    let p = Project::new("");
    let remote = p.dir.path().join("remote");
    let (first, _) = repository(&remote);
    p.file(
        "project/qb64rust.toml",
        &format!("[dependencies]\ntb = {{ git = \"{}\", tag = \"v1\" }}\n", url(&remote)),
    );
    let damaged = "<<<<<<< HEAD\nversion = 1\n";
    p.file("project/qb64rust.lock", damaged);
    for args in [&["fetch"][..], &["fetch", "--update", "tb"]] {
        let (o, out) = p.qb64rust(args);
        assert!(!o.status.success(), "{out}");
        assert!(out.contains("run `qb64rust fetch --update`"), "{out}");
        assert_eq!(lock(&p), damaged);
    }
    let (o, out) = p.qb64rust(&["fetch", "--update"]);
    assert!(o.status.success(), "{out}");
    assert!(lock(&p).contains(&format!("commit = \"{first}\"")), "{}", lock(&p));
    p.file("project/qb64rust.lock", "version = 2\n");
    let (o, out) = p.qb64rust(&["fetch", "--update"]);
    assert!(!o.status.success(), "{out}");
    assert!(out.contains("use a newer qb64rust"), "{out}");
    assert_eq!(lock(&p), "version = 2\n");
}

/// A repository whose commits are SHA-256's 64 digits is fetched, kept and included.
#[test]
fn a_sha256_repository() {
    let p = Project::new("");
    let remote = p.dir.path().join("remote");
    std::fs::create_dir_all(&remote).unwrap();
    git(&remote, &["init", "--quiet", "--object-format=sha256"]);
    write(&remote.join("a.bi"), "CONST A = 1\n");
    git(&remote, &["add", "a.bi"]);
    git(&remote, &["commit", "--quiet", "-m", "first"]);
    p.file(
        "project/qb64rust.toml",
        &format!("[dependencies]\ntb = {{ git = \"{}\" }}\n", url(&remote)),
    );
    for status in ["fetched", "cached"] {
        let (o, out) = p.qb64rust(&["fetch"]);
        assert!(o.status.success() && out.contains(status), "{out}");
    }
    p.file("project/main.bas", "'$INCLUDE:'tb/a.bi'\nPRINT A\n");
    let (ok, out) = p.check();
    assert!(ok, "{out}");
}

/// Spec `compiler/dependencies`, "A repository with line ending attributes": each file holds the commit's bytes.
#[test]
fn a_checkout_holds_the_commits_bytes() {
    let p = Project::new("");
    let remote = p.dir.path().join("remote");
    repository(&remote);
    write(
        &remote.join(".gitattributes"),
        "* text=auto\nb.bi text eol=crlf\nc.bi ident\n",
    );
    write(&remote.join("b.bi"), "CONST B = 1\n");
    write(&remote.join("c.bi"), "' $Id$\n");
    git(&remote, &["add", "."]);
    git(&remote, &["commit", "--quiet", "-m", "attributes"]);
    p.file(
        "project/qb64rust.toml",
        &format!("[dependencies]\ntb = {{ git = \"{}\" }}\n", url(&remote)),
    );
    let (o, out) = p.qb64rust(&["fetch"]);
    assert!(o.status.success(), "{out}");
    let dir = checkout(&p);
    for (file, bytes) in [
        ("a.bi", "CONST A = 2\n"),
        ("b.bi", "CONST B = 1\n"),
        ("c.bi", "' $Id$\n"),
    ] {
        assert_eq!(std::fs::read(dir.join(file)).unwrap(), bytes.as_bytes(), "{file}");
    }
}

/// A checkout made for a lock file that is right already writes that file again, unchanged, so that an editor that
/// watches it sees the fetch. A fetch that makes nothing leaves it alone.
#[test]
fn a_checkout_touches_the_lock_file() {
    let p = Project::new("");
    let remote = p.dir.path().join("remote");
    repository(&remote);
    p.file(
        "project/qb64rust.toml",
        &format!("[dependencies]\ntb = {{ git = \"{}\", tag = \"v1\" }}\n", url(&remote)),
    );
    let (o, out) = p.qb64rust(&["fetch"]);
    assert!(o.status.success(), "{out}");
    let (file, text) = (p.project().join("qb64rust.lock"), lock(&p));
    let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    let set_old = || {
        let f = std::fs::File::options().write(true).open(&file).unwrap();
        f.set_modified(old).unwrap();
    };
    let modified = || std::fs::metadata(&file).unwrap().modified().unwrap();
    set_old();
    p.qb64rust(&["fetch"]);
    assert_eq!(modified(), old);
    std::fs::remove_file(checkout(&p).join(".qb64rust-ok")).unwrap();
    p.qb64rust(&["fetch"]);
    assert_ne!(modified(), old);
    assert_eq!(lock(&p), text);
}

/// The one checkout in a project's cache.
fn checkout(p: &Project) -> PathBuf {
    std::fs::read_dir(p.cache().join("checkouts"))
        .unwrap()
        .flat_map(|repo| std::fs::read_dir(repo.unwrap().path()).unwrap())
        .map(|c| c.unwrap().path())
        .next()
        .unwrap()
}

/// Spec `compiler/dependencies`, "No git": a path with no `git` on it.
#[test]
fn fetch_without_git() {
    let p = Project::new("[dependencies]\ntb = { git = \"https://example.invalid/tb\" }\n");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_qb64rust"));
    cmd.current_dir(p.project())
        .env("QB64RUST_DEPENDENCIES_HOME", p.cache())
        .env("PATH", p.dir.path().join("empty"))
        .arg("fetch");
    let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
    #[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(!o.status.success(), "{out}");
    assert!(
        out.contains("git 2.45.1 or newer is needed to fetch dependencies"),
        "{out}"
    );
}

/// Spec `compiler/dependencies`, "Two projects, one commit" and "A checkout that did not finish"; and a build that
/// still works after the bare clones are deleted (no `--shared`, design D3).
#[test]
fn the_cache_is_shared_and_checkouts_finish() {
    let p = Project::new("");
    let remote = p.dir.path().join("remote");
    let (first, _) = repository(&remote);
    let settings = format!("[dependencies]\ntb = {{ git = \"{}\", tag = \"v1\" }}\n", url(&remote));
    p.file("project/qb64rust.toml", &settings);
    let (o, out) = p.qb64rust(&["fetch"]);
    assert!(o.status.success(), "{out}");
    // A second project with the same lock file reuses the checkout.
    p.file("other/qb64rust.toml", &settings);
    p.file("other/qb64rust.lock", &lock(&p));
    let checkouts = p.cache().join("checkouts");
    let marker = std::fs::read_dir(&checkouts)
        .unwrap()
        .flat_map(|repo| std::fs::read_dir(repo.unwrap().path()).unwrap())
        .map(|c| c.unwrap().path().join(".qb64rust-ok"))
        .next()
        .unwrap();
    let made = std::fs::metadata(&marker).unwrap().modified().unwrap();
    let (o, out) = p.qb64rust(&["fetch", "../other"]);
    assert!(o.status.success(), "{out}");
    assert_eq!(out.trim(), format!("tb {} cached", &first[..8]));
    assert_eq!(std::fs::metadata(&marker).unwrap().modified().unwrap(), made);
    // A checkout without its marker is made again.
    std::fs::remove_file(&marker).unwrap();
    let (o, out) = p.qb64rust(&["fetch"]);
    assert!(o.status.success(), "{out}");
    assert_eq!(out.trim(), format!("tb {} fetched", &first[..8]));
    assert!(marker.is_file());
    // The bare clones are not needed by a build.
    std::fs::remove_dir_all(p.cache().join("db")).unwrap();
    p.file("project/main.bas", "'$INCLUDE:'tb/a.bi'\nPRINT A\n");
    let (ok, out) = p.check();
    assert!(ok, "{out}");
}

/// Spec `compiler/dependencies`, "A repository with a hook and a symlink": the symlink is checked out as a plain
/// file, and a `post-checkout` hook that git's template would put into each clone does not run.
#[test]
fn fetch_runs_git_safely() {
    let p = Project::new("");
    let remote = p.dir.path().join("remote");
    repository(&remote);
    // A symlink committed without making one on disk, which Windows may not allow.
    let blob = {
        let mut c = Command::new("git");
        c.current_dir(&remote).args(["hash-object", "-w", "--stdin"]);
        c.stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped());
        let mut child = c.spawn().unwrap();
        std::io::Write::write_all(&mut child.stdin.take().unwrap(), b"a.bi").unwrap();
        #[expect(clippy::disallowed_methods, reason = "git's own output")]
        let out = String::from_utf8_lossy(&child.wait_with_output().unwrap().stdout)
            .trim()
            .to_string();
        out
    };
    git(
        &remote,
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("120000,{blob},link.bi"),
        ],
    );
    git(&remote, &["commit", "--quiet", "-m", "link"]);
    let template = p.dir.path().join("template");
    let hook_ran = p.dir.path().join("hook-ran");
    write(
        &template.join("hooks").join("post-checkout"),
        &format!("#!/bin/sh\necho ran > \"{}\"\n", url(&hook_ran)),
    );
    p.file(
        "project/qb64rust.toml",
        &format!("[dependencies]\ntb = {{ git = \"{}\" }}\n", url(&remote)),
    );
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_qb64rust"));
    cmd.current_dir(p.project())
        .env("QB64RUST_DEPENDENCIES_HOME", p.cache())
        .env("QB64RUST_FETCH_ALLOW_FILE", "1")
        .env("GIT_TEMPLATE_DIR", &template)
        .arg("fetch");
    let o = run(&mut cmd, None, COMPILER_LIMIT, "compiler");
    #[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(o.status.success(), "{out}");
    assert!(!hook_ran.exists(), "the hook ran");
    let link = std::fs::read_dir(p.cache().join("checkouts"))
        .unwrap()
        .flat_map(|repo| std::fs::read_dir(repo.unwrap().path()).unwrap())
        .map(|c| c.unwrap().path().join("link.bi"))
        .next()
        .unwrap();
    let meta = std::fs::symlink_metadata(&link).unwrap();
    assert!(meta.file_type().is_file(), "the symlink was checked out as one");
    assert_eq!(std::fs::read(&link).unwrap(), b"a.bi");
}

/// A file whose path in the cache is longer than 260 characters, fetched and included on Windows (design D3,
/// `core.longpaths`).
#[cfg(windows)]
#[test]
fn a_long_path_in_the_cache() {
    let p = Project::new("");
    let remote = p.dir.path().join("remote");
    repository(&remote);
    let deep: Vec<String> = (0..4).map(|i| format!("{i}{}", "d".repeat(59))).collect();
    let rel = format!("{}/x.bi", deep.join("/"));
    write(&remote.join(&rel), "CONST X = 1\n");
    git(&remote, &["add", "."]);
    git(&remote, &["commit", "--quiet", "-m", "deep"]);
    p.file(
        "project/qb64rust.toml",
        &format!("[dependencies]\ntb = {{ git = \"{}\" }}\n", url(&remote)),
    );
    let (o, out) = p.qb64rust(&["fetch"]);
    assert!(o.status.success(), "{out}");
    p.file("project/main.bas", &format!("'$INCLUDE:'tb/{rel}'\nPRINT X\n"));
    let (ok, out) = p.check();
    assert!(ok, "{out}");
    let full = std::fs::read_dir(p.cache().join("checkouts"))
        .unwrap()
        .flat_map(|repo| std::fs::read_dir(repo.unwrap().path()).unwrap())
        .map(|c| c.unwrap().path().join(&rel))
        .next()
        .unwrap();
    assert!(full.to_string_lossy().len() > 260, "{}", full.display());
}

/// Spec `compiler/dependencies`, "No table": a project without the table finds its includes as before, from the
/// including file's folder and the compiler root, also for a name whose first part is a folder.
#[test]
fn no_table() {
    let p = Project::new("[fixes]\nall = false\n");
    p.file("project/lib/a.bi", "CONST A = 1\n");
    p.file("root/extra/x.bi", "CONST X = 2\n");
    p.file(
        "project/main.bas",
        "'$INCLUDE:'lib/a.bi'\n'$INCLUDE:'extra/x.bi'\nPRINT A + X\n",
    );
    let (ok, out) = p.check();
    assert!(ok, "{out}");
}
