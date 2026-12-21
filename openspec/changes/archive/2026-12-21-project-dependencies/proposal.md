# Proposal

## Why

A QB64 program that uses someone else's library gets it in one of four ways today. It copies the library into
the compiler's own folder for `$USELIBRARY`, adds a git submodule (Toolbox64), clones it somewhere and points an
`$INCLUDE` path at it (QB64_GJ_LIB), or copies the file beside the program (Steve McNeill's Toolbox). None of
these is declared per project, and only the submodule pins a version. The four corpus projects that use
Toolbox64 pin four different commits through submodules (`studies\50` §6.1, §6.2).

The user decided on 2026-12-06 that a `[dependencies]` table in `qb64rust.toml`, with a lock file and
`qb64rust fetch`, is built as an OpenSpec change after modules (`DECISIONS.md`). Modules are built (release
0.6.0), so this is the next change in the area. Two later decisions wait on it: an HTTP server and SQLite come as
packages that a project adds through `[dependencies]` (2026-12-17), and a project can pin a newer version of a
standard module (2026-12-17).

## What Changes

- **A `[dependencies]` table in `qb64rust.toml`.** Each key names a dependency. Its value is
  `{ git = "<url>", rev = "<commit>" }` (or `tag =`, or `branch =`), or `{ path = "<folder>" }` for a folder on
  disk. A bad entry is an error at its line, as in the other tables.
- **A lock file, `qb64rust.lock`, beside `qb64rust.toml`.** It records the exact commit of each git
  dependency. Only `qb64rust fetch` writes it, and the project commits it.
- **`qb64rust fetch`**: it resolves each git dependency to a commit, reusing the lock file's commit while the
  entry is unchanged, and checks the commit out into a cache folder of the user's. `--update` resolves again.
  It runs the system's `git`, with the same locked-down options as `tools\community\community.py`.
- **A build never goes to the network.** A git dependency that is not fetched is an error where the program
  uses it, and the error says to run `qb64rust fetch`.
- **Programs find files in their dependencies:**
  - `'$INCLUDE:'toolbox64/DS/HashTable.bi'` finds the file in the dependency named `toolbox64`, after the
    including file's folder and before the compiler root.
  - `$USELIBRARY:'author/library'` looks for the descriptor in each dependency that is a library root in the
    Libraries Pack's layout, then under the compiler root as now. The library's files come from the place
    where its descriptor was found.
  - `IMPORT Words` looks for `words.bas` at the top of each dependency's folder. That happens after the
    importing file's folder and the project's folder, and before the standard modules. So a dependency can
    supply a newer `Text`, and the lint `hides-standard-module` is silent for it.
- **A dependency's files get the dependency's own settings**: the encoding and extensions of a `qb64rust.toml`
  at the top of its folder, or the defaults when it has none. They do not get the depending project's
  settings.
- **The language server finds files in the dependencies too**, as the command line does.
- **No change for a program without a `[dependencies]` table.** Every lookup is as before.

Not in this change (design, "Non-Goals"): the C or C++ part of a dependency, such as QB64_GJ_LIB's UX; a
dependency's own dependencies; version ranges and a registry; git submodules inside a dependency; the editor's
completion, hover and "add library" command (`studies\50` §6.4 step 2).

## Capabilities

### New Capabilities

- `compiler/dependencies`: the `[dependencies]` table, the lock file, `qb64rust fetch` and its cache, what a
  build does with a dependency that is not fetched, and the settings a dependency's files get.

### Modified Capabilities

- `compiler/pipeline`: "Included files" adds the dependency named by the first part of an include's name,
  between the including file's folder and the compiler root.
- `language/external-libraries`: "$USELIBRARY" looks in the project's dependencies before the compiler root.
- `language/modules`: "Finding the module's file" adds the dependencies' folders before the standard modules,
  and a `FROM` path may start with a dependency's name.
- `compiler/lints`: "A file that hides a standard module" is silent for a module found in a dependency.
- `editor/language-server`: "Included files" looks in the dependencies as the compiler does.

## Impact

- New: `crates\driver\src\dependencies.rs` (the table, the lock file, the cache, the fetch), and the `fetch`
  command in `crates\driver\src\main.rs`.
- Changed: `crates\driver\src\settings.rs` (the table read beside the others), `crates\driver\src\lib.rs`
  (`FileLoader`), `crates\syntax\src\program.rs` and `modules.rs` (the shared lookup and the `Loader` hooks),
  `crates\lsp\src\analysis.rs` and `lib.rs` (`DocLoader`, `Defaults`), and `crates\sema\src\lints.rs`.
- The language reference: the pages of `$INCLUDE`, `$USELIBRARY` and `IMPORT`, and the chapter that describes
  `qb64rust.toml`.
- Outside the repository: `qb64rust fetch` runs `git` (2.45.1 or newer) and writes to a cache folder in the
  user's profile. Nothing else in the compiler touches the network.
- No new Rust crate: the lock file is TOML, written and read with the `toml` crate the driver already uses.
