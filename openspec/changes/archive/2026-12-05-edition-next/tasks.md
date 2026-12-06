# Tasks

Standing rules: CLAUDE.md. This change adds no behavior to a program without an `edition` key, so it records no
new `qb64pe.exe` output. Declared variables reuse the errors of `OPTION _EXPLICIT`, which are already recorded.

## 1. Records

- [x] 1.1 Record the user's rulings of 2026-12-05 in `DECISIONS.md`: the direction (a modern general-purpose
  language that competes with Go, C#, JavaScript and C++, with QB64pe 4.7.0 compatibility kept), and the
  edition's shape (`edition = "next"`, a moving `next` now and frozen numbered editions later, and declared
  variables added to `next`). Mark as Claude's: the name `qb64pe`, the key `explicit`, and D2's precedence.
  Verify: two rows dated 2026-12-05 that name this change.
- [x] 1.2 Add a `SOMEDAY.md` row: a quick fix that adds a `DIM` for an undeclared variable, and a command that
  moves a project to `next` by adding them all (the counterpart of `cargo fix`). Verify: the row names this change.

## 2. The edition in the settings file

- [x] 2.1 Add `crates\base\src\edition.rs`: `Edition { Qb64pe, Next }`, `from_name`, `names`, `defaults()` giving
  the fixes, extensions, encoding and `explicit` (D1). Unit tests: `next` gives `Fixes::ALL`, the group
  `QB64RUST`, UTF-8 and `explicit`; `qb64pe` gives none of them. Verify: `cargo test -p qb64rust-base`.
- [x] 2.2 In `crates\driver\src\settings.rs`, read `edition` and `explicit` from `[project]`, start the fixes,
  extensions, encoding and `explicit` from the edition, and apply the tables over them (D1). Add both keys to
  `PROJECT_KEYS`. Errors for an unknown edition (naming `"next"` and `"qb64pe"`) and a non-boolean `explicit`,
  with the line. Unit tests for each scenario of `compiler/editions` "The edition key", "Settings go over the
  edition" and "A bad explicit key", and the new scenarios of the deltas of `compiler/fixes`,
  `compiler/extensions` and `compiler/source-encoding`. Verify: `cargo test -p qb64rust-driver settings`.
- [x] 2.3 Add `--edition next|qb64pe` and `--list-editions` to `crates\driver\src\main.rs` (D2), with the usage
  text. Pass `o.explicit || build.explicit` to the front end, in the build, `-z`, `--dump` and `-y` (D3). CLI
  tests for "Edition option" and "Listing the editions", and for an undeclared variable in an included file of a
  `next` project. Verify: `cargo test -p qb64rust-driver --test it`, the tests named.
- [x] 2.4 Check in `build.rs` that the front end's errors stop a build before the cache is looked up (D5). If a
  build can reach the cache without them, add `explicit` to `program_inputs`, only when on. Test for "The edition
  and the build cache". Verify: the test passes, and `build_key_follows_the_extensions` still passes unchanged.
- [x] 2.5 Write the documents of this group. `docs\MANUAL.md` "The settings file": a paragraph on `edition` and
  `explicit` before the tables, and the precedence; "Options": `--edition` and `--list-editions`. The reference:
  the new chapter `docs\reference\chapters\editions.md` (D8: the two editions, what `next` turns on, precedence,
  the rule of D7, frozen editions to come, and that `$IF _EXPLICIT_` reads as set). Edit one sentence each in
  `chapters\fixes.md` and `chapters\extensions.md`, and in the `OPTION` page of `docs\reference\entries\`. Run
  `tools\reference\reference.py render` and `--check`, and read the pages of `OPTION` and `$EXTENSIONS` with
  `reference.py evidence`. Verify: `--check` is clean.

## 3. The language server

- [x] 3.1 Turn `qb64rust_lsp::Defaults` into a struct with `folder`, `encoding`, `extensions` and `explicit`
  (D4). Fill it in `settings.rs` `project_defaults`, and pass `explicit` to the front end where the server checks
  a document. Test: a document of a `next` project with `x = 1` gets the error; with `explicit = false` it gets
  none. The test is `language_features::undeclared_variable_in_a_next_project` in the driver's tests, since the
  check that reports the error is the driver's. Verify: `cargo test -p qb64rust-lsp` and that test.
- [x] 3.2 Check that the server's checks of `qb64rust.toml` itself accept `edition` and `explicit`, and report an
  unknown edition at its line. Verify: a test in the server's settings-file diagnostics. The server reports a bad
  settings file through `settings::load` (`lib.rs` `check_with_settings`), so the case is in the test of 3.1.

## 4. New projects

- [x] 4.1 In `crates\driver\src\init.rs`, add `--edition` and `Choice.edition`, default `next` for a new
  project and `qb64pe` otherwise. `render` writes `edition = "next"` under `[project]`, and the `[fixes]`,
  `[extensions]` and `encoding` lines as comments unless an option differs from the edition (D6). `--plan`
  prints `edition`. Update the tests of `init.rs`, including the one at the template's `[fixes]` and
  `[extensions]` lines. Each scenario of the `compiler/project-init` delta has a test. Verify: `cargo test -p
  qb64rust-driver init`, and a file written by `init --yes` in an empty folder builds its `main.bas`.
- [x] 4.2 In `vscode\src\newProject.ts`, write the same `qb64rust.toml` as `init --yes` in an empty folder, and
  read `edition` from `--plan` where the extension uses the plan. Update its test, and add the scenario "An
  undeclared variable in the new project". Verify: the extension's tests (`npm test` in `vscode\`). Done: the
  settings match `init --yes` (the test "qb64rust init in an empty folder matches New Project" compares them); the
  extension reads only `newProject` from the plan, so nothing reads `edition`. `npm run test:unit` and `lint` pass
  on the host; the integration tests open a VS Code window and run in `vscode-extension.yml`.
- [x] 4.3 Write the documents of this group: `docs\MANUAL.md` "Setting up a project" (what `init` writes, and
  that an older project may replace its three settings with `edition = "next"`), `docs\QUICKSTART.md` if it shows
  the file. Verify: the text matches the file `init --yes` writes.

## 5. The cookbook in a `next` project, and the release notes

- [x] 5.1 Compile each program of `tests\guide\recipes\` and `tests\guide\tutorial\c01-*.bas` with `--edition
  next` (D9). Add the `DIM` lines a failing recipe needs, keeping its output; then `reference.py render`, since
  the pages embed the programs. Verify: every program compiles with `--edition next`, and `tests\guide\pass.list`
  passes on the host for the recipes changed.
- [x] 5.2 Add a check that keeps 5.1 true: `reference.py --check` (or the guide's runner) compiles each recipe
  with `--edition next`, or a test lists them. Verify: a recipe with an undeclared variable makes the check fail.
  Done as the test `editions::guide_programs_compile_in_the_next_edition`, with `tests/guide/**/*.bas` added to
  `RUST_TEST_READS` in `tools\check\steps.py`; `draw-shapes` and `read-a-line` failed it before their `DIM` lines.
- [x] 5.3 Add to "Unreleased" of `CHANGELOG.md` and `vscode\CHANGELOG.md`: the `edition` key, `next` and what
  it turns on, `--edition`, `--list-editions`, and that a new project now gets `edition = "next"`. Verify: both
  files have the lines.
- [x] 5.4 Check whether `..\qb64rust-website` lists the reference's chapters by hand. If it does, add "Editions"
  on a branch there, for the user to commit. Verify: the chapter is reachable from the site's reference index
  in a local build, or the site needs no edit. Done: its `build.py` takes each file of `chapters\` and the order
  of `docs\reference\README.md`'s list, which `render` writes, so the site needs no edit.

## 6. Closing

- [x] 6.1 Run `just quick` in the background and read its log. Verify: it passes, or each failure is named
  with its cause.
- [x] 6.2 Update the "Next" of `STATUS.md` and `docs\LAYOUT.md`'s rows for `crates\base\src\edition.rs` and the
  new chapter. Verify: both rows exist.

## Workflow follow-up

- Archive the change with `/opsx:archive` after the user has committed it; the archive merges the deltas into
  `openspec\specs\`, and creates `openspec\specs\compiler\editions\spec.md`.
