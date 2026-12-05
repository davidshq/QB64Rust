# Design

## Context

The parts of the modern language are built, and each one is its own setting, off by default:

| Part | Setting | Read in | Since |
|---|---|---|---|
| 9 fixes of QB64pe's behaviors | `[fixes] all = true` | `crates\driver\src\settings.rs` `parse_all`; type `crates\base\src\fixes.rs` `Fixes` | `fixes-switch` |
| QB64Rust's language extensions (`ENUM`) | `[extensions] qb64rust = true` | `settings.rs` `extensions_table`; type `crates\base\src\extensions.rs` `Extensions` | `extensions-switch-enum` |
| UTF-8 source | `[project] encoding = "utf-8"` | `settings.rs` `parse_all`; type `crates\base\src\lib.rs` `SourceEncoding` | `utf8-source` |
| Declared variables | `OPTION _EXPLICIT` in the source, or `-e` | `crates\syntax\src\program.rs` `parse_settled_explicit` | QB64pe |

`qb64rust init` (`crates\driver\src\init.rs` `render`) and "QB64: New Project" (`vscode\src\newProject.ts`)
write the first three into a new project's file. Declared variables are in no settings file today.

`OPTION _EXPLICIT` applies to the whole program, wherever it stands, even in an included file. That is QB64pe's
behavior (`crates\sema\src\check\mod.rs`, the comment above `c.settings.explicit`; `verification\v19_explicit_*`).
`-e` forces it for the whole program through `parse_settled_explicit`, which also reads the precompiler flags
`_EXPLICIT_` and `_EXPLICITARRAY_` as set.

The user's rulings of 2026-12-05: the key is `edition = "next"`; the model is a moving `next` now and frozen
numbered editions later; and `next` adds declared variables to what new projects get today.

How other languages do it, checked on 2026-12-05:

- TypeScript's `target: "ESNext"` "refers to the highest version your version of TypeScript supports", and the
  documentation warns that it means different things between versions
  (https://www.typescriptlang.org/tsconfig/target.html).
- C# discourages `LangVersion` `latest`, because its value can change from machine to machine
  (https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/configure-language-version).
- Rust's `edition` in `Cargo.toml` is a frozen set; crates of different editions link together, and `cargo fix`
  migrates code to a new edition (https://doc.rust-lang.org/edition-guide/editions/).
- Go's `go` line in `go.mod` turns on newer behavior, such as Go 1.22's per-iteration loop variables, and a
  `//go:build` line can set it for one file (https://go.dev/doc/go1.22, https://go.dev/blog/loopvar-preview).

## Goals / Non-Goals

**Goals:**

- One setting that names the modern language, with a moving value `next`.
- Every program without the setting builds exactly as today.
- The separate settings keep working, and go over the edition.
- A written rule for what joins `next`, and documents that say what an edition is.

**Non-Goals:**

- A frozen numbered edition. The first one is a decision of its own.
- An edition per file. `OPTION _EXPLICIT` is per program, and `$EXTENSIONS` and `'$ENCODING` already give a file
  its own setting.
- A migration tool like `cargo fix`. That is a `SOMEDAY.md` row: a code action that adds a `DIM` for each
  undeclared variable would be its first part.
- New behaviors beyond the four parts. Each later addition joins `next` through its own change (D7).
- Lints as errors, or new format defaults. The user did not choose them for `next` (2026-12-05).

## Decisions

### D1. An edition is a set of defaults, resolved once in `settings.rs`

An `Edition` enum, `Qb64pe` and `Next`, lives in `crates\base\src\edition.rs`, beside `fixes.rs` and
`extensions.rs`, since both the driver and the language server use it. Its `defaults()` gives the four values:
`Fixes`, `Extensions`, `Option<SourceEncoding>` and `explicit: bool`. `Edition::names()` gives the list for error
messages and `--list-editions`.

`settings.rs` `parse_all` reads `edition` and `explicit` from `[project]` first. It then starts each value from
the edition's default, and lets the tables go over it:

- `[fixes]`: today the base is `Fixes::OFF` unless `all = true`. It becomes the edition's fixes, replaced by
  `all` when `all` is present. Single fixes go over both, as today.
- `[extensions]`: today the base is `Extensions::OFF`. It becomes the edition's extensions, and the table's
  entries are applied over it in the same order as today.
- `encoding`: the key when present, else the edition's encoding.
- `explicit`: the key when present, else the edition's.

`Parsed` and `Build` gain `edition` and `explicit`. `PROJECT_KEYS` gains `edition` and `explicit`, so the
language server's checks of the file know them.

*Alternative:* write the edition's settings into the tables as text before reading them. Rejected: the error
messages would name lines that are not in the file.

### D2. Precedence, lowest first

1. The edition: `--edition`, else the file's `edition`, else `qb64pe`.
2. The file's own keys: `[fixes]`, `[extensions]`, `encoding`, `explicit`.
3. The command line: `--fixes`, `--fix`, `-e`.
4. A source file's own lines: `$EXTENSIONS`, `'$ENCODING`, `OPTION _EXPLICIT`.

`--edition` replaces only the file's `edition` key, not the file's other keys. So `qb64rust --edition qb64pe` on
a project whose file says `all = true` still has the fixes on. This matches how `--fixes` already sits over the
file. `-e` can turn declared variables on, never off; `explicit = false` in the file is the way to turn them off
in a `next` project. `--no-settings` reads no file, so it gives `qb64pe` unless `--edition` is given too.

The option is parsed in `crates\driver\src\main.rs`, beside `--fixes`. `--list-editions` is handled as
`--list-fixes` is: the only argument.

### D3. Declared variables reach the front end as `-e` does

`lib.rs` already takes `explicit: bool` and passes it to `parse_settled_explicit`. The build passes `o.explicit ||
build.explicit` there, in `main.rs` where it calls `frontend_explicit`. No change in `syntax` or `sema`. The
error messages are those of `OPTION _EXPLICIT`, already recorded.

Since `parse_settled_explicit` forces `OPTION _EXPLICIT`, `$IF _EXPLICIT_` reads as set in a `next` project, as it
does under `qb64pe -e`. The reference chapter says so.

`-y` (format) also takes `explicit` today, and prints the errors while it still writes the file (D-064). A format
of a `next` project does the same.

### D4. The language server gets `explicit` with the other defaults

`crates\lsp\src\lib.rs` `Defaults` is a tuple of the folder, the encoding and the extensions. It gains `explicit`
(and becomes a struct with named fields, since a fourth unnamed field is hard to read). `settings.rs`
`project_defaults` fills it from `Parsed`. The language server passes it to the front end where it checks a
document, as the build does. The language server already gets the extensions this way, so a `next` project's
`ENUM` works in the editor today; only `explicit` is new.

### D5. The build cache

`build.rs` `program_inputs` already hashes the resolved fixes and extensions, so a change of edition that
changes them changes the key. The encoding changes the bytes the C++ is made from. `explicit` changes no C++; it
only adds errors, which stop the build before the cache is looked up: `compile.rs` `compile_exe` returns at the
front end's errors before it calls `build::program_inputs_key` (checked in task 2.4). So `explicit` is not in the
key, and the key of a program with no edition stays the same.

### D6. A new project writes one line

`init.rs` `render` writes `edition = "next"` under `[project]` for a new project. The `[fixes]` and
`[extensions]` lines become comments, since the edition already sets them. `encoding` becomes a comment too.
`--fixes` and `--extensions` still work: when one differs from the edition, `render` writes it as a real line,
such as `all = false`. `Choice` gains `edition`; `--plan` prints it. `vscode\src\newProject.ts` writes the same
text as `init --yes` in an empty folder, and its test compares them.

### D7. The rule for what joins `next`

It is a requirement of `compiler/editions`, and the reference chapter "Editions" says it in prose:

1. Only a setting that is off by default may join `next`. So a program with no `edition` key never changes when
   `next` grows, and the compatibility promise of 2026-11-11 holds.
2. The change that adds a fix, an extension or another off-by-default setting says whether it joins `next`, and
   why. Its `DECISIONS.md` row records it. The test of "makes sense": it makes new code safer, clearer or closer
   to what a programmer of Go, C# or JavaScript expects, and a beginner gets no surprise from it.
3. Each release's `CHANGELOG.md` has a line "The `next` edition now also turns on …" when `next` grew.
4. Making a frozen edition: its name is new (such as `"2027"`), it holds exactly what `next` held at that release,
   and its contents never change after the release. `next` keeps moving.

A fix today joins `next` automatically, since `next` means `all = true` and `all` takes every fix. That is
intended: every fix so far is a correction of a QB64pe behavior the user ruled one by one (`studies\39`). Point 2
still applies: a fix that should not join `next` says so, and `Edition::defaults` leaves it out.

### D8. Where it is documented

- `docs\MANUAL.md`, "The settings file": a paragraph on `edition` and `explicit` first, before the tables, since
  it sets their defaults. "Setting up a project": what `init` writes now.
- `docs\reference\chapters\editions.md`, new, written as `tools\reference\README.md` "Writing a chapter" says: what
  an edition is, the two editions and what `next` turns on, precedence, the rule of D7, and the plan of frozen
  editions. The chapters `fixes.md`, `extensions.md` and `pipeline.md` (if it names `-e`) get one sentence that
  names the edition, and the page of `OPTION` (`docs\reference\entries\`) says that a `next` project behaves as if
  it began with `OPTION _EXPLICIT`.
- The website builds its pages from the reference, so the chapter reaches it at the next publish. No edit in
  `..\qb64rust-website` is needed unless its index lists chapters by hand; task 5.5 checks.
- `CHANGELOG.md` and `vscode\CHANGELOG.md`, under "Unreleased".

### D9. The cookbook compiles in a `next` project

28 of the 30 recipes in `tests\guide\recipes\` have no `OPTION _EXPLICIT`. A reader who copies one into a new
project must not get errors. Each recipe is compiled with `--edition next`. A recipe that fails gets the `DIM`
lines it needs, and its recording is checked unchanged. The tutorial already uses `OPTION _EXPLICIT` from chapter
2; its chapter 1 programs are checked the same way. A test of `tools\reference` or of the guide's runner keeps
this true: every recipe compiles with `--edition next`.

## Risks / Trade-offs

- **`next` moves, so a compiler upgrade can break a `next` project.** That is the cost the user accepted
  (2026-12-05), and what TypeScript and C# warn about. Mitigation: D7 point 3, the changelog line; and frozen
  editions later for a project that wants no moves.
- **Declared variables make the first program harder for a beginner.** `x = 5: PRINT x` fails in a new project.
  Mitigation: the error message names `DIM`; the tutorial already teaches `DIM` from chapter 2; and the quick fix
  that adds a `DIM` is the `SOMEDAY.md` row of the Non-Goals. The tutorial's chapter 1 programs use no variable.
- **Old files included into a `next` project.** Declared variables cover the whole program, so an old `.bi` with
  undeclared variables fails. Its author sets `explicit = false`. This is QB64pe's own rule for `OPTION
  _EXPLICIT`, and the reference chapter says so.
- **`qb64pe` as a name of an edition** may suggest it tracks QB64pe's releases. It names QB64pe 4.7.0's dialect,
  the frozen reference (`DECISIONS.md` 2026-10-26). The chapter says so. Claude chose the name; the user may
  prefer another, such as `"qb64pe-4.7"`.

## Migration Plan

Nothing to migrate: a project's file without `edition` reads as before. A project made by an earlier `init` or
"QB64: New Project" has the three separate settings, which give the same result as `next` without declared
variables. The manual says that such a project may replace them with `edition = "next"`.

## Open Questions

None that block the change. Choices Claude made that the user may want to change: the name `qb64pe` for the
default edition ("Risks"), `explicit` as the key's name, and that `--edition` replaces only the file's `edition`
key (D2).
