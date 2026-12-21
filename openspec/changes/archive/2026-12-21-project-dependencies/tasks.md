# Tasks

Standing rules: AGENTS.md. What this change does differently: its CLI tests run `git` on the host, with local
repositories in temporary folders only (design D9). The lookup (group 3) is built and tested with path
dependencies before the fetch (group 4), so that it stands without git.

## 1. Records

- [x] 1.1 Add the `DECISIONS.md` row: dependencies per project are built as the OpenSpec change
  `project-dependencies`, with the answers of 2026-12-21 (user, each the recommended answer): a build never
  fetches, the cache is per user, a dependency's own `[dependencies]` is not read, a git URL may not name a local
  folder; and a dependency's files keep their real paths in messages (the panel's pragmatic engineer). Check: the
  row names the change and the five answers.
- [x] 1.2 `docs\LAYOUT.md`: rows for `crates\driver\src\dependencies.rs` and
  `crates\driver\tests\it\dependencies.rs`. Check: `just quick`'s `lists` step.

## 2. The table, the lock file and the cache (no lookup yet)

- [x] 2.1 `crates\driver\src\dependencies.rs`: `fn table` reads `[dependencies]` into `Vec<Declared>` (name, `Git {
  url, pin }` or `Path`), with every error of the spec's "A bad dependencies table" at its line (design D1). Call it
  from `settings::parse_all_with`; `Parsed` gets the list. Check: unit tests for each scenario of "The dependencies
  table" and "A bad dependencies table", and `cargo test -p qb64rust-driver settings`.
- [x] 2.2 `dependencies.rs`: `fn read_lock` and `fn write_lock` for `qb64rust.lock` (design D2): `version = 1`,
  one `[[dependency]]` per git dependency sorted by name, strings escaped as TOML basic strings, and a lock file
  of a newer `version` refused with a message. Check: a unit test writes a lock with a name, URL and pin holding
  `"` and `\` and reads it back equal; one reads an entry with no pin.
- [x] 2.3 `dependencies.rs`: `fn cache_home` (design D4: `QB64RUST_DEPENDENCIES_HOME`, else per system) and
  `fn checkout_dir` (`checkouts\<name>-<16 hex of SHA-256 of the URL>\<first 12 hex of the commit>`). Check: unit
  tests with the variable set, that two URLs of one name give two folders, and the commit folder's 12 digits.
- [x] 2.4 `dependencies.rs`: `fn resolve` (design D5): table + lock + cache → `Vec<Dependency { name, folder:
  Result<PathBuf, String> }>`, the error text "the dependency `x` is not fetched: run `qb64rust fetch`" or "the
  folder `…` of the dependency `x` does not exist". It also reads each dependency's own `qb64rust.toml` for its
  `encoding` and `[extensions]` (design D8). `settings::load_with` fills `Build::dependencies`. Check: unit tests
  for a current entry, a changed pin, a missing entry, a checkout without `.qb64rust-ok`, a path dependency, and a
  dependency's settings file read.

## 3. The lookup: `$INCLUDE`, `$USELIBRARY`, `IMPORT`

- [x] 3.1 `crates\syntax\src\program.rs`: `pub fn dependency_part(written) -> Option<(String, PathBuf)>` (design
  D6): the first part of a relative name, before `/` or `\`, and the rest; `None` for an absolute name, a name with
  a drive, or one with no separator. Check: unit tests with `/`, `\`, a leading `./`, an absolute name and a drive.
- [x] 3.2 `crates\driver\src\lib.rs`: `FileLoader::with_dependencies(Vec<Dependency>)`; `load` tries the
  dependency between the including file's folder and the compiler root; a dependency not fetched gives
  `LoadError::Unreadable` with its message. A dependency's file keeps its real path as its name (design, "Risks /
  Trade-offs"). `defaults_in` gives a file in a dependency's folder that dependency's encoding and extensions
  (design D8). Pass the list in both places of `main.rs` that make a `FileLoader` (`with_project`'s two calls).
  Check: the CLI tests of task 3.6.
- [x] 3.3 `FileLoader::library` and `load_root`: each dependency's folder, in table order, then the compiler root;
  the root where a descriptor was found is remembered by the library's name and used for its files (design D6).
  When no descriptor is found and a git dependency is not fetched, the "descriptor not found" error names it
  (find where `crates\syntax\src\parser\meta.rs` or `library.rs` makes that error, and add the hint there through
  a new `Loader` hook `unfetched() -> Vec<String>`, empty by default).
- [x] 3.4 `FileLoader::load_module`: the dependencies' folders after the project's folder, two matches across
  dependencies an error (`ModuleLoadError::Ambiguous`), an unfetched dependency named in the folders searched;
  `FROM` with a dependency's name as its first part (design D6). New hook `Loader::is_dependency_file`, and
  `ModuleTree::from_dependency` set in `crates\syntax\src\modules.rs` (design D7).
- [x] 3.5 `crates\sema\src\lints.rs`, `hides_standard_module`: skip a module with `from_dependency` (design D7).
- [x] 3.6 CLI tests in `crates\driver\tests\it\dependencies.rs`, with path dependencies only, and a git entry with
  no lock file for "not fetched" (no git runs): every new scenario of the delta specs `compiler/pipeline`
  ("Include from a dependency", "The including file's folder comes first", "A dependency's name with a backslash
  and in other letter case"), `language/external-libraries` (the three new ones), `language/modules` (the four new
  ones), `compiler/lints` ("A module from a dependency") and `compiler/dependencies` ("A build does not fetch", "A
  dependency's own settings", "No table"). Check: `cargo test -p qb64rust-driver --test it dependencies`, and
  `cargo test -p qb64rust-syntax` and `-p qb64rust-sema`.
- [x] 3.7 The language reference (`AGENTS.md` working rule 16): `docs\reference\entries\meta-include.md`,
  `meta-uselibrary.md` and `import.md` say where a dependency comes in the order; the chapter
  `docs\reference\chapters\modules.md` if it states the search order. Then `tools\reference\reference.py render`
  and `--check`, and `reference.py evidence` for each of the three words. Merge the delta specs' text into the
  pages only where a page states the order.

## 4. `qb64rust fetch`

- [x] 4.1 `dependencies.rs`: `struct Git` with the options and environment of design D3, `core.longpaths=true`
  among them, and the version check (2.45.1). Check: a unit test of the version parser with
  `git version 2.46.0.windows.1` and `2.39.5`; one that a missing `git` gives the spec's message (a `PATH` with no
  git).
- [x] 4.2 `dependencies.rs`: `fn fetch(settings_file, update: Update)`: the bare clone per URL, `rev-parse` of the
  pin, the checkout made by a plain local clone from `db\` (no `--shared`) with `protocol.file.allow=always` on
  that one command, `.qb64rust-ok` written last, the lock file written only when every dependency resolved (design
  D3). `QB64RUST_FETCH_ALLOW_FILE=1` sets `protocol.file.allow=always` on the commands that reach the remote, for
  the tests.
- [x] 4.3 `crates\driver\src\main.rs`: the command `qb64rust fetch [folder] [--update [name…]]`, dispatched as
  `toolchain` and `init` are, with its help text and one line per dependency. Add it to the help of
  `qb64rust --help`.
- [x] 4.4 `crates\driver\tests\it\dependencies.rs`: a helper makes a local repository (`git init`, a commit, a tag
  `v1`, a second commit on `main`). Tests: the spec's scenarios of "The lock file", "The fetch command", "Updating
  dependencies", "The dependency cache" (two projects, one checkout; a checkout without its marker made again) and
  "Fetching runs git safely" (a symlink checked out as a file; a `post-checkout` hook that writes a file does not
  run). Also: a fetched dependency used by `$INCLUDE`; a build that still works after `db\` is deleted; and on
  Windows a file whose path in the cache is longer than 260 characters, fetched and included (design D9). Check:
  `cargo test -p qb64rust-driver --test it dependencies`.
- [x] 4.5 `docs\MANUAL.md`: in "The settings file", the `[dependencies]` table with an example of each kind, the
  lock file, and `qb64rust fetch` with `--update`; in "Options" or "Setting up a project", the command. Check: read
  the section against the spec.

## 5. The language server

- [x] 5.1 `crates\lsp\src\lib.rs`: `Defaults` gets `dependencies`; `crates\driver\src\settings.rs`,
  `project_defaults`, fills it through `dependencies::resolve` (design D6). `crates\lsp\src\analysis.rs`,
  `DocLoader`: `load`, `library`, `load_root` and `load_module` as `FileLoader`'s, with `dependency_part`;
  `set_encoding` gives a dependency's file its own settings; `is_dependency_file`. Check: a test in
  `crates\lsp\tests\it\server.rs` for the two scenarios of the delta spec `editor/language-server`, and
  `cargo test -p qb64rust-lsp`.

## 6. Closing

- [x] 6.1 `docs\todo\STATUS.md`, "Next": replace the line on dependencies per project with this change's state,
  and name the steps after it (`studies\50` §6.4 step 2, the editor's part; a dependency's C or C++ part). Update
  `studies\50`'s header: step 1 built. Add a `CHANGELOG.md` entry under "Unreleased". Check: read the three.
- [x] 6.2 `just quick` in the background; report what ran and what stood. The change's large run is the next
  merge into `main` (`docs\rules\testing.md`).

## Workflow follow-up

- Archive the change after the next merge into `main` with the skill `openspec-archive-change`, which merges the
  delta specs into `openspec\specs\`.
