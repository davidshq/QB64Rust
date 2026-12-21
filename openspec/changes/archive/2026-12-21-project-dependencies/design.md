# Design

## Context

`studies\50` §6 describes how QB64 code shares libraries today and what a better way needs. Its §6.4 step 1 is
this change: a `[dependencies]` table, a lock file and `qb64rust fetch`, with no new syntax and no extension switch
(user, `DECISIONS.md` 2026-12-06). The study names two kinds of dependency:
- a folder of include files: Toolbox64, QB64_GJ_LIB, Steve McNeill's Toolbox;
- a library root in the Libraries Pack's layout (`libraries\descriptors\…`, `libraries\includes\…`). The pack's
  repository has `libraries\` at its top, so a clone of it is such a root as it is.

Modules came after the study (release 0.6.0), so a third kind is a folder of module files that `IMPORT` finds.
The decision of 2026-12-17 asks this design to settle three points about a pinned standard module (D7).

How the compiler finds files today, all of it through the `Loader` trait (`crates\syntax\src\program.rs`):
- `Loader::load` for `$INCLUDE`, with `include_candidates`: the including file's folder, then the compiler root.
- `Loader::library` and `Loader::load_root` for `$USELIBRARY`: the descriptor and the files under the compiler
  root.
- `Loader::load_module` for `IMPORT`, with `find_module_file`: the importing file's folder, then the project's
  folder. `load_modules` (`crates\syntax\src\modules.rs`) falls back to the standard modules.

Two loaders implement it: `FileLoader` for the command line (`crates\driver\src\lib.rs`) and `DocLoader` for the
language server (`crates\lsp\src\analysis.rs`). The settings file is read by `crates\driver\src\settings.rs`. The
language server gets the project's settings through the hook `project_defaults`, which fills
`qb64rust_lsp::Defaults`.

`tools\community\community.py` already fetches pinned git repositories, with git locked down (its design D8):
no symlinks, no `file:` remotes, object checks on, an empty hooks folder, no submodules, no LFS, no prompts, and
git 2.45.1 or newer for CVE-2024-32002.

## Goals / Non-Goals

**Goals:**
- A project declares each library it uses, by a git URL and a pin, or by a folder on disk.
- The exact commit of each library is recorded in a file the project commits, so every checkout builds the same
  code.
- One command fetches them all. No submodule step and no copying into the compiler's folder.
- `$INCLUDE`, `$USELIBRARY` and `IMPORT` find files in the dependencies with no change to the libraries.
- Nothing changes for a program without a `[dependencies]` table.

**Non-Goals:**
- **A dependency's C or C++ part** (`studies\50` §6.3, QB64_GJ_LIB's UX). It needs `qb64rust` to build native
  code it fetched, which is a mechanism of its own: what a manifest lists, which toolchain, where objects are kept.
  `DECLARE LIBRARY` paths in a dependency keep today's rule (from the compiler's folder, `./` the source's folder).
  A later change, after this one. The study recommends Go's model (sources and flags listed in a manifest, no
  build script).
- **A dependency's own dependencies.** A dependency's `[dependencies]` table is not read. The project lists every
  library it needs. Resolving a tree needs rules for two versions of one library, which no project needs yet.
- **Version ranges and a registry.** Pins are commits, tags or branches. The panel's package-manager engineer
  (`studies\50` §8): add ranges only when there is a registry to resolve them.
- **Submodules inside a dependency.** Not followed, as the community fetch does not follow them.
- **The editor's completion, hover and "add library" command**: `studies\50` §6.4 step 2.
- **Removing old checkouts from the cache.** The cache grows until the user deletes it, as Go's module cache
  does (it is never pruned by the `go` command; <https://go.dev/ref/mod>). `qb64rust fetch --clean` can come later.

## Decisions

### D1. The table's form follows Cargo's git dependencies

```toml
[dependencies]
pack = { git = "https://github.com/QB64-Phoenix-Edition/QB64-PE-LibrariesPack", tag = "v1.5.0" }
toolbox64 = { git = "https://github.com/a740g/Toolbox64", rev = "32f2b70" }
gjlib = { git = "https://github.com/grymmjack/QB64_GJ_LIB", branch = "main" }
mylib = { path = "../shared/mylib" }
```

- `git` with at most one of `rev`, `tag` and `branch`. With none, the remote's default branch (`HEAD`). This is
  Cargo's form: "Without `branch`, `tag`, or `rev`, Cargo assumes that we intend to use the latest commit on the
  default branch", and more than one of them is rejected since Cargo 1.50 (the Cargo Book, "Specifying
  Dependencies" and its changelog). People who know Cargo read it at once. `rev` takes a commit, short or full,
  or any other name git resolves.
- `path` alone: a folder, relative to the settings file's folder, `/` between folders as in `[build]`. No lock
  entry and no fetch: it is used as it stands on disk.
- The key is the dependency's name: ASCII letters, digits, `-` and `_`. It is what `$INCLUDE` paths start with,
  so it must be a valid folder name on every system. Two keys that differ only in case are an error, since
  includes ignore case on Windows.
- A git URL is any URL git takes except a local one: `https://`, `ssh://` and `git@host:path`. A `file:` URL or a
  bare folder is refused by git's `protocol.file.allow=never` (D3), and the message says to use `path`. Tests use
  local repositories through the environment variable `QB64RUST_FETCH_ALLOW_FILE=1`, as the community tool's tests
  use `allow_file`.

**Code:** `crates\driver\src\dependencies.rs`, `fn table` (parse and check), called from
`settings::parse_all_with` beside `build_table`. `Parsed` and `Build` get `dependencies: Vec<Declared>`.

### D2. The lock file: `qb64rust.lock`, TOML, written only by `fetch`

```toml
# Written by `qb64rust fetch`. Commit it with the project.
version = 1

[[dependency]]
name = "toolbox64"
git = "https://github.com/a740g/Toolbox64"
rev = "32f2b70"
commit = "32f2b70e1c0d…"  # 40 hex digits
```

- One entry per git dependency, sorted by name, so that a diff of the file is small.
- The pin is recorded as written (`rev`, `tag`, `branch`, or none). An entry is current while its URL and pin
  equal the table's. Then a build uses the entry's commit and `fetch` keeps it. Cargo works the same way: it
  "locks the commits of git dependencies … and checks for updates only when you run `cargo update`" (the Cargo
  Book, "Cargo.toml vs Cargo.lock").
- `version = 1` lets a later compiler change the form and still read this one.
- **Written by hand-formatted lines, read with the `toml` crate's parser.** The workspace builds `toml` with
  `parse` only (`Cargo.toml`, `toml = { …, features = ["std", "parse"] }`). The file has four string keys per
  entry, and a string is written with TOML's basic-string escapes. Turning on `serde` and `display` would add
  code to every build for one small file. A unit test reads back what is written.

**Code:** `dependencies.rs`, `fn read_lock`, `fn write_lock`.

### D3. `qb64rust fetch` runs the system's git, locked down as the community fetch

- `qb64rust fetch [folder]`: the `qb64rust.toml` nearest the folder (default `.`). `--update` resolves every
  pin again; `--update a b` only those. It prints one line per git dependency: its name, its commit's first 8
  digits, and `fetched`, `cached` or `updated`.
- **Git, not an HTTP download of an archive.** An archive is a GitHub feature (and each other host has its own),
  while every host serves git. A short `rev` also needs the history to be resolved. Cargo uses its own git
  library by default and has `net.git-fetch-with-cli` to run `git` (the Cargo Book, "Configuration"). A git
  library in Rust (`git2` needs libgit2 in C, `gix` is large) would add much to the binary for one command. A
  user who fetches libraries from git has git.
- The options of every git command copy `community.py`'s `Git` class: `core.symlinks=false`,
  `protocol.file.allow=never`, `transfer.fsckObjects=true`, `core.hooksPath=<an empty folder in the cache>`,
  `submodule.recurse=false`, `core.longpaths=true`, `core.autocrlf=false`, and the environment `GIT_TERMINAL_PROMPT=0`,
  `GIT_LFS_SKIP_SMUDGE=1`. git older than 2.45.1 is refused (CVE-2024-32002, as `community.py`'s `MIN_GIT`).
  `core.longpaths` lets git on Windows check out a path longer than 260 characters; QB64_GJ_LIB nests deep, and
  the cache's own folders take about 100 characters (D4). Other systems ignore it. `core.autocrlf=false` keeps a
  user's own setting from changing the line endings of a checkout, so a commit gives the same files everywhere.
- **The URL and the folders of each `git clone` come after `--`**, and a URL, `rev`, `tag` or `branch` that starts with `-` is an
  error in the table (D1), so that git never reads one as an option such as `--upload-pack`.
- **The steps, as Cargo's database and checkouts**: a bare clone per URL (`db\`), fetched when a pin is not in it;
  `git rev-parse <pin>^{commit}` gives the commit; a checkout per commit made with
  `git clone --no-checkout <db> <dir>` then `git checkout --detach <commit>`. A file `.qb64rust-ok`
  written last marks a checkout complete. A folder without it is removed and made again, as Go's `.partial`
  marker works (`cmd/go/internal/modfetch/cache.go`).
- **The clone from `db\` is a plain local clone, not `--shared`.** A shared clone borrows its objects from `db\`,
  so deleting `db\` would break every checkout without a word. A plain local clone hard-links the objects where
  the file system allows it, so it costs about the same disk and stands on its own.
- **That one command runs with `protocol.file.allow=always`.** git's `file` protocol covers "any local file-based
  path (including file:// URLs, or local paths)" (<https://git-scm.com/docs/git-config>, `protocol.allow`), so
  `never` would refuse the clone from our own `db\`. The source there is a folder the fetch made, and submodules
  stay off, which is what `never` guards against. Every command that reaches a remote keeps `never`.
- The lock file is written only when every dependency resolved. A failure leaves it as it was.

**Code:** `dependencies.rs`, `fn fetch`, `struct Git`; the command in `crates\driver\src\main.rs`, dispatched as
`toolchain` and `init` are (`main`, line 472).

### D4. The cache is per user, shared by every project

- Windows: `%LOCALAPPDATA%\qb64rust\dependencies`, beside the toolchain's `%LOCALAPPDATA%\qb64rust\toolchain`.
  Linux: `$XDG_CACHE_HOME/qb64rust/dependencies`, else `~/.cache/qb64rust/dependencies`. macOS:
  `~/Library/Caches/qb64rust/dependencies`. `QB64RUST_DEPENDENCIES_HOME` replaces all of them (the tests use it).
- Inside: `db\<name>-<16 hex digits of SHA-256 of the URL>.git` and `checkouts\<same>\<first 12 hex digits of the
  commit>\`. The name makes the folder easy to find, and the hash keeps two URLs apart. `sha2` is a dependency of
  the driver already. The commit's folder has 12 digits, not 40, to keep paths short on Windows (D3), where g++
  also reads the files. 12 digits tell the commits of one repository apart; git itself shows 7 to 12.
- **Not a folder in the project** (as `node_modules`). A per-user cache fetches a commit once for all projects. It
  also keeps a project's folder free of other people's code, which `qb64rust format`, the language server's
  workspace and `[project]` `exclude` would otherwise have to skip. Go (`GOMODCACHE`, <https://go.dev/ref/mod>)
  and Cargo (`~/.cargo/git`) do the same.

**Code:** `dependencies.rs`, `fn cache_home`, `fn checkout_dir`.

### D5. A build never fetches

- A build, `qb64rust check`, `-y` and the language server read the lock file and the cache and never run git. A
  git dependency is available when the lock file has a current entry (D2) and its checkout is complete (D3).
  Otherwise it is not fetched.
- **An unfetched dependency is an error only where it is used**, not when the settings file is read. A program
  that does not reach the dependency builds, and `-y` still formats. The error names the dependency and says to
  run `qb64rust fetch`. It goes through `LoadError::Unreadable` for `$INCLUDE`. For `IMPORT` it goes through
  `ModuleLoadError::NotFound`, whose list of folders searched names the dependency as
  `` `toolbox64` (not fetched: run `qb64rust fetch`) ``. For `$USELIBRARY` it is added to the "descriptor not
  found" error.
- Why not fetch on build, as Cargo and Go do: a build is run by the editor on each save, by the test runner, and
  in the suites VM, where downloads arrive corrupted (`docs\rules\testing.md`). A build that goes to the network
  could then fail or wait in any of them. One explicit command is easier to see and to rule out (user, 2026-12-21).

**Code:** `dependencies.rs`, `fn resolve` (table + lock + cache → `Vec<Dependency { name, folder: Result<PathBuf,
String> }>`), called by `settings::load_with`. `Build` gets `dependencies: Vec<Dependency>`.

### D6. Where each lookup looks, in order

- **`$INCLUDE`**: (1) the including file's folder, as now; (2) for a relative name whose first part names a
  dependency (case ignored, `/` or `\` after it), the rest in the dependency's folder; (3) the compiler root, as
  now. The including file's folder comes first, so that a program that ships a copy of a library beside it, the
  way Steve McNeill's Toolbox is used, keeps it. A file inside a dependency includes its own neighbors through
  (1), so Toolbox64's `'$INCLUDE:'../IO/File.bi'` works unchanged.
- **`$USELIBRARY`**: each dependency in the table's order, then the compiler root. The loader remembers where each
  descriptor was found, and `load_root` reads the library's files from there. A library's files from one root
  and its descriptor from another would be a library nobody wrote.
- **`IMPORT Words`**: the importing file's folder, the project's folder, then the top of each dependency's folder,
  then the standard modules. Two dependencies that hold `words.bas` are an error, as two files in one folder are
  (`ModuleLoadError::Ambiguous`). The table's order is not a ranking that a user would think of. `FROM "path"`
  reads the path from the importing file's folder; when nothing is there and its first part names a dependency,
  from that dependency.
- Only the top of a dependency's folder is searched for a module. A library with modules in a subfolder is named
  with `FROM "lib/src/words.bas"`. Searching every folder would be slow and could find a test's copy.
- The rule is one function in `qb64rust-syntax`, used by both loaders, so that the command line and the editor
  cannot disagree: `program::dependency_part(written) -> Option<(&str, PathBuf)>` (the dependency's name and the
  rest), and `find_module_file` called with the dependencies' folders added. The loaders hold the list as
  `Vec<(String, Result<PathBuf, String>)>`.

**Code:** `crates\syntax\src\program.rs` (`dependency_part`), `crates\driver\src\lib.rs` (`FileLoader::load`,
`library`, `load_root`, `load_module`, `FileLoader::with_dependencies`), `crates\lsp\src\analysis.rs` (the same
methods of `DocLoader`), `crates\lsp\src\lib.rs` (`Defaults` gets `dependencies`), and
`crates\driver\src\settings.rs` (`project_defaults` fills it).

### D7. A pinned standard module: the three points of 2026-12-17

1. **`IMPORT` searches the dependencies before the standard modules** (D6). A dependency that holds `text.bas`
   with `MODULE Text` replaces the standard `Text` for that project.
2. **The lint `hides-standard-module` is silent for a module found in a dependency.** A project that names a
   dependency chose it. `ModuleTree` gets `from_dependency: bool`, which `load_modules` takes from a new hook
   `Loader::is_dependency_file(FileId) -> bool` (false by default). `hides_standard_module` in
   `crates\sema\src\lints.rs` skips such a module.
3. **Its errors are raised at its own lines, not at the caller's.** The caller's line is used for an embedded
   standard module because the user has no copy of its file (`DECISIONS.md` 2026-12-09). A dependency's file is in
   the cache, and the editor opens it. When the standard modules get their own folders and versions
   (`DECISIONS.md` 2026-12-17, not built), a pinned one may be marked as standard again. That is a change of its
   own.

### D8. A dependency's files get the dependency's own settings

- A file in a dependency's folder gets the `[project]` `encoding` and the `[extensions]` of a `qb64rust.toml` at
  the top of that folder (its edition's defaults included). Without one, it gets nothing, as a library under the
  compiler root gets nothing today (`FileLoader::with_project`).
- This is what lets a library of modules work: a module file needs `MODULES` on, from its own `$EXTENSIONS`
  line or its project's default (spec `language/modules`, "A module file SHALL have its own extensions"). The
  library's own settings file says so once. Cargo does the same with each package's own `edition`.
- The depending project's settings do not reach a dependency's files: the project's edition must not change how
  someone else's library reads. The program's string encoding stays the main file's choice (one per program,
  `DECISIONS.md` 2026-12-06 item 3).
- Only `encoding` and `[extensions]` are read. Its `[fixes]`, `[lints]` and `[dependencies]` are not: the fixes
  and the lints are the program's, and the Non-Goals leave out a dependency's dependencies.

**Code:** `FileLoader::defaults_in` and `DocLoader::set_encoding` look up the dependency whose folder holds the
file before the project's folder. `dependencies::resolve` reads each dependency's settings file once.

### D9. Tests

- `dependencies.rs` unit tests: the table's form and each error at its line; the lock file written and read back;
  an entry current or not; the cache folders. `settings.rs` tests for the table read beside the others.
- `qb64rust-syntax` unit tests of `dependency_part`.
- CLI tests in `crates\driver\tests\it\dependencies.rs`, each in a temporary folder, with
  `QB64RUST_DEPENDENCIES_HOME` set to a folder of the test:
  - a path dependency used by `$INCLUDE`, `$USELIBRARY` (a library root with a descriptor) and `IMPORT`;
  - a git dependency in a local repository made by the test (`git init`, one commit, then a tag and a second
    commit), fetched with `QB64RUST_FETCH_ALLOW_FILE=1`: the lock file, the kept commit, `--update`, a bad pin, and
    a build before the fetch;
  - a checkout that still builds after `db\` is deleted (no `--shared`), and a file at a path of more than 260
    characters in the cache, fetched and included on Windows (`core.longpaths`, D3);
  - a dependency's own `qb64rust.toml` turning `MODULES` on;
  - the lint silent for a dependency's `text.bas`.
  These run git on the host with local folders only. No network, no window, no `SHELL`
  (`docs\rules\testing.md`).
- A language server test in `crates\lsp\tests\it\server.rs`: an include from a path dependency.
- No verification program: QB64pe has no dependencies, so there is nothing to record from it. The behavior is
  this project's own (`AGENTS.md` working rule 20).

## Risks / Trade-offs

- **A message about a file in the cache names its long path there**, such as
  `C:\Users\…\AppData\Local\qb64rust\dependencies\checkouts\toolbox64-…\…\DS\HashTable.bi`. → Accepted. A
  dependency's files keep their real paths in the source map, as a path dependency's and a library's under the
  compiler root do. Showing them as `toolbox64/DS/HashTable.bi` was considered and dropped (user, 2026-12-21):
  the name would no longer be a path on disk, and `program_file` (`-y --program`) and the `#line` directives
  that the debugger finds files by both rely on it being one. No profile path reaches a recorded output, since the
  tests put the cache in a temporary folder (D9).

- **Git must be installed to fetch.** → The error says which version is needed. A path dependency needs no git,
  so a user without git can clone by other means and use `path`.
- **A tag or branch can be moved by its owner.** → The lock file holds the commit, so a build does not change
  until `fetch --update`. A `rev` that a force-push removed from the remote still builds from the cache, and
  `fetch` on a new machine fails with the dependency's name and pin.
- **The cache's checkouts can be edited by hand**, and a build then uses the edited files. → Go makes its cache
  read-only for this reason (<https://go.dev/ref/mod>). Here a checkout stays writable, so that the user can
  delete the cache with any tool. Not checking the files on every build keeps builds fast. `fetch` does not
  check them either. A later `fetch --verify` could.
- **The include lookup gains a place between two old ones**, which could change which file a program gets. → Only
  for a name whose first part is a dependency's name, in a project that has the table. A program without the table
  takes the old path through the same code. The CLI test of a program without the table checks that.
- **Only the top of a dependency is searched for modules.** → `FROM` names any other place.

## Migration Plan

Nothing to migrate: the table is new and optional. A project that uses Toolbox64 as a submodule can replace it
with a `[dependencies]` entry and change `'$INCLUDE:'include/DS/HashTable.bi'` to
`'$INCLUDE:'toolbox64/DS/HashTable.bi'`. Or it can name the dependency `include`, and its lines stay as they are.

## Open Questions

None. The user answered four on 2026-12-21, each with the recommended answer and the panel's view, and the
decisions above say them:
- a build never fetches; only `qb64rust fetch` does (D5);
- the cache is per user, not a folder in the project (D4);
- a dependency's own `[dependencies]` table is not read (Non-Goals);
- a git URL may not name a local folder; that is a `path` dependency (D1).
