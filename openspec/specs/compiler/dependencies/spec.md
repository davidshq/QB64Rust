# compiler/dependencies Specification

## Purpose
A project declares the libraries it uses in its settings file, pins each one, and fetches them with one command.
The compiler then finds the libraries' files when a program includes, uses or imports them.

## Requirements

### Requirement: The dependencies table
The `[dependencies]` table of `qb64rust.toml` SHALL name each dependency by a key of letters, digits, `-` and `_`.
Its value SHALL be an inline table with `git` and at most one of `rev`, `tag` and `branch`, or with `path` alone.
Two keys that differ only in letter case SHALL be an error. A project without the table SHALL build as before.

#### Scenario: A git dependency and a path dependency
- **WHEN** `qb64rust.toml` holds `[dependencies]`, `toolbox64 = { git = "https://github.com/a740g/Toolbox64",
  rev = "32f2b70" }` and `mylib = { path = "../shared/mylib" }`
- **THEN** the program has two dependencies, `toolbox64` and `mylib`

#### Scenario: No table
- **WHEN** `qb64rust.toml` has no `[dependencies]` table
- **THEN** every `$INCLUDE`, `$USELIBRARY` and `IMPORT` of the program finds the same file as before

### Requirement: A bad dependencies table
An entry that breaks the table's form SHALL be an error at its line in `qb64rust.toml`, as a bad entry of the other
tables is, and the program SHALL NOT be built. The message SHALL say what the entry may hold.

#### Scenario: Two sources
- **WHEN** an entry holds both `git` and `path`
- **THEN** the build fails with an error at that entry's line that says an entry has `git` or `path`, not both

#### Scenario: Two pins
- **WHEN** a git entry holds `rev` and `tag`
- **THEN** the build fails with an error at that line that says an entry has at most one of `rev`, `tag` and
  `branch`

#### Scenario: An unknown key
- **WHEN** an entry holds `version = "1.0"`
- **THEN** the build fails with an error at that line that names `version` and lists the keys an entry may hold

#### Scenario: A bad name
- **WHEN** the table holds the key `"my lib"`, or both `Lib` and `lib`
- **THEN** the build fails with an error at that key's line

#### Scenario: A backslash in a path
- **WHEN** an entry holds `path = '..\shared'`
- **THEN** the build fails with an error that says paths use `/` between folders

#### Scenario: A value that starts with a dash
- **WHEN** an entry's `git`, `rev`, `tag` or `branch` starts with `-`, such as `git = "-uhost:x"`
- **THEN** the build fails with an error at its line that says the value must not start with `-`, since git would
  read it as an option

### Requirement: The lock file
`qb64rust fetch` SHALL write `qb64rust.lock` beside `qb64rust.toml`. For each git dependency it SHALL record the
name, the URL, the pin as written and the full commit. No other command SHALL write the file. A path dependency
SHALL have no entry. A lock file whose `commit` is not a full commit, 40 hex digits (64 in a SHA-256
repository), SHALL be refused.

#### Scenario: A commit that is not a full commit
- **WHEN** a hand-edited lock file holds `commit = "32f2b70"` or `commit = "../x"`
- **THEN** a build that uses the dependency, and `qb64rust fetch`, fail with an error that names the lock file and
  says `commit` is 40 or 64 hex digits

#### Scenario: A damaged lock file
- **WHEN** the lock file is not in its form, as when it holds a merge's conflict markers
- **THEN** `qb64rust fetch` and `qb64rust fetch --update <name>` leave it as it is and fail with an error that says
  to repair it or to run `qb64rust fetch --update`, which resolves every pin again and writes it anew

#### Scenario: A lock file of a newer version
- **WHEN** the lock file holds `version = 2`
- **THEN** every command that reads it, `qb64rust fetch --update` too, fails with an error that says to use a newer
  qb64rust, and leaves it as it is

#### Scenario: Written by fetch
- **WHEN** `qb64rust fetch` runs in a project with a git dependency pinned by `tag = "v1.5.0"`
- **THEN** `qb64rust.lock` holds an entry with the dependency's name, its URL, `tag = "v1.5.0"` and the
  40-digit commit the tag names

#### Scenario: A build does not write it
- **WHEN** a program with dependencies is built
- **THEN** `qb64rust.lock` is neither created nor changed

### Requirement: The fetch command
`qb64rust fetch [folder]` SHALL read the `qb64rust.toml` nearest the folder (the current one by default). It SHALL
resolve each git dependency to a commit and check that commit out into the cache. It SHALL keep the lock file's
commit for each entry whose URL and pin are unchanged.

#### Scenario: The lock file's commit is kept
- **WHEN** the lock file records commit `C` for `toolbox64` pinned by `branch = "main"`, and `main` has moved on
- **THEN** `qb64rust fetch` checks out `C` and leaves the lock file's entry as it was

#### Scenario: A changed pin
- **WHEN** the entry's `rev` in `qb64rust.toml` no longer matches the lock file's pin
- **THEN** `qb64rust fetch` resolves the new pin and records its commit

#### Scenario: Entries removed
- **WHEN** a dependency is removed from `qb64rust.toml`
- **THEN** `qb64rust fetch` removes its entry from the lock file

#### Scenario: A pin that names nothing
- **WHEN** an entry's `rev`, `tag` or `branch` names nothing in the repository
- **THEN** `qb64rust fetch` fails with an error that names the dependency and its pin, and leaves the lock file
  as it was

### Requirement: Updating dependencies
`qb64rust fetch --update` SHALL resolve every git dependency's pin again and record the new commits.
`--update <name>…` SHALL do so for the named dependencies only.

#### Scenario: A branch moved on
- **WHEN** the lock file records commit `C` for a dependency pinned by `branch = "main"`, `main` is now at `D`,
  and `qb64rust fetch --update` runs
- **THEN** the lock file records `D`, and `D` is checked out

#### Scenario: Another default branch
- **WHEN** a dependency has no pin, its repository's default branch was renamed or another one was chosen, and
  `qb64rust fetch --update` runs
- **THEN** the lock file records the commit of the branch that is the default now

#### Scenario: An unknown name
- **WHEN** `qb64rust fetch --update nosuch` runs and no dependency has that name
- **THEN** the command fails with an error that names `nosuch` and lists the project's dependencies

### Requirement: Fetching runs git safely
The fetch SHALL run the system's `git`, version 2.45.1 or newer, and stop with an error that names the version
needed when it is older or missing. It SHALL NOT run a repository's hooks, check out symlinks, follow submodules,
fetch LFS files or prompt for a password. A checkout SHALL hold the commit's bytes whatever the user's git settings
(`core.autocrlf`) and the repository's `.gitattributes` say about line endings. It SHALL change no repository but
those in the cache.

#### Scenario: Run from a git hook
- **WHEN** a git hook of the user's repository, where git sets `GIT_DIR`, runs `qb64rust fetch`
- **THEN** the dependencies are fetched into the cache, and the user's repository is unchanged

#### Scenario: A repository with line ending attributes
- **WHEN** a dependency's `.gitattributes` holds `* text=auto` or `*.bi text eol=crlf`, and its files are committed
  with LF
- **THEN** the checkout's files have LF on Windows too

#### Scenario: No git
- **WHEN** `qb64rust fetch` runs and no `git` is on the path
- **THEN** it fails with an error that says git 2.45.1 or newer is needed to fetch dependencies

#### Scenario: A repository with a hook and a symlink
- **WHEN** a dependency's repository holds a symlink and a `post-checkout` hook in its history
- **THEN** the checkout holds the symlink as a plain file, and the hook does not run

### Requirement: The dependency cache
The fetch SHALL check out each commit into a folder of its own in a cache in the user's profile, shared by every
project. Once a checkout is complete, it SHALL be reused as it is. `QB64RUST_DEPENDENCIES_HOME` SHALL name another
cache folder.

#### Scenario: Two projects, one commit
- **WHEN** two projects lock the same URL at the same commit and both run `qb64rust fetch`
- **THEN** the second fetch neither clones nor checks out anything

#### Scenario: A checkout that did not finish
- **WHEN** a fetch was stopped while it checked a commit out
- **THEN** the next `qb64rust fetch` checks that commit out again from the start

### Requirement: A build does not fetch
A build, a check and the language server SHALL NOT go to the network. A git dependency SHALL be used only from the
cache, at the lock file's commit. One that is missing from the lock file, or whose entry's URL or pin differs from
`qb64rust.toml`, or whose checkout is not in the cache, SHALL be not fetched. A path dependency SHALL be used from
its folder.

#### Scenario: Not fetched
- **WHEN** a program includes `'$INCLUDE:'toolbox64/DS/HashTable.bi'`, `toolbox64` is a git dependency, and
  `qb64rust fetch` has not run
- **THEN** the compile fails at the include with an error that says the dependency `toolbox64` is not fetched
  and to run `qb64rust fetch`

#### Scenario: A path dependency that is missing
- **WHEN** `mylib = { path = "../shared/mylib" }` names a folder that does not exist, and a program includes
  `'$INCLUDE:'mylib/a.bi'`
- **THEN** the compile fails at the include with an error that names the folder

### Requirement: A dependency's own settings
A file in a dependency's folder SHALL get the `[project]` `encoding` and the `[extensions]` of a `qb64rust.toml`
at the top of that folder, or the defaults of the edition `qb64pe` when there is none. It SHALL NOT get the
depending project's. What a program's strings hold SHALL stay the main file's choice. Where the folders of the
project and of dependencies lie in one another, a file SHALL belong to the innermost that holds it.

#### Scenario: A library's own example
- **WHEN** a project in a library's folder `examples/demo` has the edition `next` and the dependency
  `path = "../.."`
- **THEN** the project's files are read with the edition `next`, and the library's with the library's own settings

#### Scenario: A module library with its own settings
- **WHEN** a dependency's folder holds `qb64rust.toml` with `[project] edition = "next"` and `words.bas`, which
  starts with `MODULE Words`, and the program imports `Words`
- **THEN** `words.bas` is read with the edition `next`'s extensions, and the program compiles

#### Scenario: A library without settings
- **WHEN** the project's settings turn `MODULES` on, and a dependency without a `qb64rust.toml` holds `a.bi` that
  has a SUB named `Import`
- **THEN** `a.bi` is read with no extensions, and the program compiles
