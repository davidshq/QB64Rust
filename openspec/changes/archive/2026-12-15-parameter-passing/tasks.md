# Tasks

Standing rules: AGENTS.md. What this change does differently:

- A program with `PARAMS` on cannot be recorded with `qb64pe.exe`. Its output is reviewed and kept in
  `tests\verification\diverged\` (design 7).
- The `DECISIONS.md` rows of 2026-12-13 and 2026-12-14 hold the user's design. Nothing is open.

## 1. Decisions and the feature

- [x] 1.1 Add `PARAMS` joining `next` as a breaking setting to `DECISIONS.md`. The design's questions are
      answered (`studies\64` §1). Done when the row is written and
      `openspec validate parameter-passing --strict` passes.
- [x] 1.2 Add `Feature::Params` to `crates\base\src\extensions.rs` (`FEATURES`, group `QB64RUST`, no
      underscore spelling). If another new feature merged since this change was written, bring the delta of
      `compiler/extensions` up to the list as it now is. Verify with unit tests there, with
      `cli::extensions_list` for `--list-extensions`, and with `tests\frontend\` programs for
      `$EXTENSIONS:_PARAMS` (unknown name) and `$EXTENSIONS:QB64RUST` with `SUB Bump (BYREF x AS LONG)`.
- [x] 1.3 Edit `docs\reference\chapters\extensions.md`, `docs\reference\entries\meta-extensions.md` and
      `docs\reference\chapters\editions.md` to name the feature and say that `next` turns it on. Add the
      `CHANGELOG.md` entry under what `next` gained, marked breaking, with what changes for a procedure
      that changed its caller's variable. Verify with `reference.py render` and `reference.py --check`.

## 2. Copies

- [x] 2.1 Sema: whether a procedure's file has `PARAMS` on, in `crates\sema\src\lib.rs`, and the copy of a
      number and a string in `one_arg` (`crates\sema\src\check\proc.rs`, design 5). Verify with
      `cargo test -p qb64rust-sema` and with programs in `tests\frontend\` or the corpus slice for the
      scenarios "A number", "A string", "A FUNCTION" and "With the extension off" of spec
      `language/procedures`, "Arguments are copies where PARAMS is on".
- [x] 2.2 Sema: `copied_params` with the hidden local and the copy on entry for a record, a list and a map
      (design 5). Verify with `cargo test -p qb64rust-sema` and with programs for the scenarios "A record"
      and "A list".
- [x] 2.3 The same for an array: a hidden local array with the caller's bounds, made on entry. Read first
      whether the IR can make one (design 5); if it cannot, say what is missing before adding it. Verify
      with programs for the scenario "An array", with a fixed array, a dynamic array, a `REDIM` inside the
      procedure and a member array.

## 3. BYREF

- [x] 3.1 Parser: `BYREF` in `param` (`crates\syntax\src\parser\proc.rs`) and `Param::byref()` in `ast.rs`;
      the node kind `ByRefArg` in `crates\syntax\src\kind.rs`, read in argument lists with and without
      parentheses (`parser\call.rs`, `parser\expr.rs`), when the feature is on (design 4). Verify with tests
      in `crates\syntax\tests\it\parser.rs`: `SUB s (BYREF x AS LONG, y)`, `SUB s (BYREF a() AS LONG)`,
      `s BYREF n, 2`, `s(BYREF n)`, `t = f(BYREF n)`, `s BYREF a()`, `s byref` (a variable of that name),
      each with the feature on and off, and the off trees equal to today's.
- [x] 3.2 Sema: a parameter's marker in `crates\sema\src\lib.rs`, and the `BYREF` case of `one_arg` with its
      errors (design 5). Verify with `cargo test -p qb64rust-sema` and with programs in `tests\frontend\`
      for each error of spec `language/procedures`, "BYREF parameters and arguments", "What a BYREF
      argument may be" and "The header and the call agree on BYREF".
- [x] 3.3 Modules: an exported procedure carries its markers and its file's setting
      (`crates\sema\src\check\modules.rs`, design decision 8). Verify with tests in
      `crates\driver\tests\it\` for the scenarios of spec `language/procedures`, "Procedures and calls in
      files with different settings" and "A call from a file where PARAMS is off".
- [x] 3.4 Write the reference: a new entry from `reference.py skeleton BYREF`; the entries `sub.md`,
      `function.md` and `call.md`; the chapter `docs\reference\chapters\procedures.md`, with the rule in
      plain words first; and the chapters `collections.md` and `arrays-and-types.md` where they say a list,
      a map or an array is shared with a procedure. Add the new page's row to `docs\LAYOUT.md` if entries
      are listed there. Merge nothing into the main specs here: the delta is merged at the archive. Verify
      with `reference.py render` and `reference.py --check`.

## 4. The formatter, the editor and the recorded programs

- [x] 4.1 Layout of `BYREF` in a header and at a call in `crates\format\` (design 6). Verify with tests in
      `crates\format\tests\it\rules.rs`, and that `format-oracle`
      (`cargo test -p qb64rust-driver format_oracle`) is unchanged.
- [x] 4.2 The editor: hover and signature help show the marker, and completion offers `BYREF` for an
      argument whose parameter has it (`crates\lsp\`). Verify with tests in
      `crates\driver\tests\it\language_features.rs`.
- [x] 4.3 Add the verification family (the next free number): copies of each numeric type, of strings,
      arrays (fixed, dynamic, of records, of strings), records with strings and member arrays, lists and
      maps; a parameter changed in a procedure that calls itself; `BYREF` for each of those types, for an
      element and a member, in a SUB and in a FUNCTION; copies and `BYREF` in one call; a run-time error in
      a `BYREF` element's index. Read each `qb64rust` output, and keep it in
      `tests\verification\diverged\`. Add the family's line to `tests\verification\README.md` and the
      programs to `pass.list`. Verify by running the family's programs on the host, named one by one.
- [x] 4.4 A test in `crates\driver\tests\it\editions.rs`: a program in the edition `next`, with no
      `$EXTENSIONS` line, with a copy and a `BYREF`. Then find the programs of the documentation and of
      `tests\` that are written for `next` and change a caller's variable through a parameter, and mark
      them `BYREF`. Verify with `cargo test -p qb64rust-driver editions` and the documentation's own check.

## 5. Records and the whole

- [x] 5.1 Add rows to `docs\todo\someday\language.md` and `docs\todo\someday\tools.md` for what the proposal
      leaves out: a warning for a SUB that changes a parameter and forgets `BYREF`; a lint for a call,
      in a file with `PARAMS` on, of a procedure whose file has it off; default values with arguments by
      name. In `docs\todo\someday\quickbasic-and-pds.md`, add to the row for `BYVAL` parameters
      of a BASIC procedure that `next` copies every argument, so the row is about PDS ports only. In
      `docs\todo\someday\language.md`, rewrite the row "The first language extensions behind the switch"
      where it names default and `BYVAL` parameters.
- [x] 5.2 Rewrite row 4 of `studies\63` §3, `studies\48` §4.2 and §5 where they name default and `BYVAL`
      parameters, and `studies\64` §1 and §6, to say what was built. Update `STATUS.md` "Next" and its
      "Waiting on the user" line for `studies\63`.
- [x] 5.3 Run `just quick` in the background and read its log. Say what ran and what stood. Then say how
      long `check full` in the suites VM takes and start it when the user agrees: the change reaches every
      program written for `next`, which the fast checks cannot show (AGENTS.md working rule 6, case 2).
      Done: `just quick` passed, 12 steps. `check full` is not run: `just merge` runs every step before the
      merge into `main` (user, 2026-12-15).

## Workflow follow-up

- Civil War Strategy turns `PARAMS` on in its own `qb64rust.toml` when it chooses to; that is the game's
  decision, in its repo, and so is its `docs\qb64-friction.md`, section 5.
- Archive the change after the user's review.
