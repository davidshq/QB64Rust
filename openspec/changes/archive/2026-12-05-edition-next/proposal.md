# Proposal

## Why

QB64Rust is meant to grow into a modern general-purpose language, one that competes with Go, C#, JavaScript and
C++, while it still compiles QB64pe 4.7.0 programs as QB64pe does (user, 2026-12-05). The modern parts are
already built, but as three separate switches, each off by default: the fixes (`[fixes] all = true`), QB64Rust's
own extensions (`[extensions] qb64rust = true`) and UTF-8 source (`encoding = "utf-8"`). `qb64rust init` and
"QB64: New Project" copy all three into each new project.

So nothing names "the modern language" as one thing. A project cannot say "give me everything modern", and it
does not get a feature added in a later release unless someone edits its file. No document says what the modern
language is, and no rule says what may join it.

Other languages offer one setting for this. Rust has `edition` in `Cargo.toml`, a frozen set per edition. Go has
the `go` line in `go.mod`, which turns on behavior such as per-iteration loop variables. TypeScript has the
target `ESNext`, which moves with each compiler release. Its documentation warns that `ESNext` means different
things in different versions. The user chose both kinds (2026-12-05): a moving `next` now, and frozen numbered
editions later, once the language settles.

## What Changes

- **`edition` under `[project]` in `qb64rust.toml`.** It takes two values in this change:
  - `"next"` turns on the modern language. That is every fix, the extensions group `QB64RUST`, UTF-8 source,
    and declared variables: the program is checked as if it began with `OPTION _EXPLICIT`, as `qb64pe -e`
    checks it.
  - `"qb64pe"` is QB64pe 4.7.0's language. It is also what a project gets with no `edition` line, so every
    existing program builds as today.
  - Any other value is an error that lists the editions this compiler knows.
- **`next` moves.** What it holds may grow with each release. Each release's `CHANGELOG.md` says what `next`
  gained.
- **An edition sets defaults, and the separate settings still override it.** `[fixes]`, `[extensions]`,
  `encoding` and a file's `$EXTENSIONS` lines keep their meaning and go over the edition. A new key,
  `explicit = true|false` under `[project]`, sets the declared-variables rule by itself.
- **`--edition next|qb64pe` on the command line** overrides the file. `--no-settings` (the test runner's) reads
  no edition, so the suites are unchanged.
- **`qb64rust --list-editions`** prints each edition and what it turns on.
- **A new project gets `edition = "next"`.** `qb64rust init` and "QB64: New Project" write that one line. They
  stop writing the three separate settings. `init` gets `--edition next|qb64pe`, and its `--fixes` and
  `--extensions` options stay. A folder that already holds a program still gets nothing turned on.
- **The language server uses the edition** for its diagnostics, so an undeclared variable in a `next` project
  is underlined in the editor as it is reported by a build.
- **A written rule for what joins `next`.** Each new fix, extension or default says in its own change whether it
  joins `next`, and why. The rule is in the new spec and in the language reference's new chapter "Editions".
- **Documentation.** The manual's "The settings file" and "Setting up a project" describe `edition`. The
  reference gets the chapter "Editions", which also reaches the website. Every cookbook recipe compiles in a
  `next` project.

No frozen edition is made in this change. The first one (such as `"2027"`) is a decision of its own, taken when
the user wants a set that no longer moves.

## Capabilities

### New Capabilities

- `compiler/editions`: the `edition` setting, what each edition turns on, how it combines with the other
  settings, `--edition`, `--list-editions`, and the rule for what joins `next`.

### Modified Capabilities

- `compiler/fixes`: the fixes' default comes from the edition when `[fixes]` does not set them.
- `compiler/extensions`: the `[extensions]` default comes from the edition when the table does not set it.
- `compiler/source-encoding`: the encoding comes from the edition when `encoding` is not set.
- `compiler/project-init`: a new project's file holds `edition = "next"`, and `init` takes `--edition`.
- `editor/new-project`: "QB64: New Project" writes `edition = "next"`.

## Impact

- `crates\driver`: `settings.rs` (reading `edition` and `explicit`, and resolving the defaults), `init.rs` (the
  file written), `main.rs` (`--edition`, `--list-editions`), `lib.rs` (passing `explicit` to the parse), and the
  build cache's key.
- `crates\lsp`: the project defaults it gets from the driver gain the declared-variables rule.
- `vscode\src\newProject.ts` and its test.
- Documents: `docs\MANUAL.md`, a new `docs\reference\chapters\editions.md`, `CHANGELOG.md`, and the cookbook
  recipes in `tests\guide\recipes\` that use a variable without declaring it.
- No change to what any program without an `edition` line compiles to. The suites run with `--no-settings`.
