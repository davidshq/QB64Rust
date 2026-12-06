# Tasks

Standing rules: CLAUDE.md. This change has no `qb64pe.exe` output to compare an enum with: a program is
judged by a reviewed output of our own, and each refusal of the type has a program of its own.

## 1. Measure and record

- [x] 1.1 Record the answers of 2026-11-29 as one row of `DECISIONS.md` (`design.md`, "Context"): the
  checked type, the names, the conversions and their spellings, the `SELECT CASE` rule, the array declared
  by an enum, the switch's line and its place, the new project's default and the group's name, and the
  three answers of the spec review: an enum's name clashes with a variable of a file that has the feature
  off, `PRINT c; d` prints the names with nothing between, and no enum in `DECLARE LIBRARY`. Say in the
  row that enums are the first extension, which the row of 2026-11-18 left open. Mark as Claude's, not the
  user's: the member for zero, no two members of one value, no `CONST` in a member's value, an enum's
  name that is no built-in's, a float refused as a conversion's argument, `Hue(99)` as the text a value
  that is no member prints, and the last member as a `FOR EACH` variable's value after the loop. Verify:
  the row is there and names this change.
- [x] 1.2 Start a verification family with the next free number. Measure with `qb64pe.exe`, one program
  each: a file whose first line is `$EXTENSIONS:ENUM` and nothing else of the extension; an `ENUM` block
  with no such line; `FOR EACH c IN Hue` with `NEXT`; `TYPE a: x AS LONG: END TYPE` on one line. Measure
  also, with `qb64pe.exe` and with `qb64rust`, the four programs of "A conversion's error behaves as a
  built-in function's" written with `ASC("")`, and with `CHR$(-1)` for the string case: `ERL`, `RESUME`,
  `RESUME NEXT`, whether the destination variable is changed, an argument with a side effect, and the
  larger expression. These are the model the conversions are held to. Add the
  family's line to `verification\README.md`. Verify: the four recordings exist; write what each shows into
  `design.md` under D4, D5 and the last risk.
- [x] 1.3 Add the row to `DIVERGENCES-QB64PE.md`: a file that turns an extension on is not a QB64pe program.
  Verify: the row names spec `compiler/extensions`.

## 2. The switch

- [x] 2.1 Add `crates\base\src\extensions.rs` (design D1): `Feature`, `FEATURES`, `Group`, `GROUPS`,
  `Extensions` and `apply`. Verify: unit tests as `fixes.rs` has (names there and back, the set, a group
  with `!` of one feature); `cargo test -p qb64rust-base`.
- [x] 2.2 Add `SourceFile::project_extensions`, read `[extensions]` in `crates\driver\src\settings.rs`, and
  pass it through the loaders and the language server's hook (design D2). Verify: unit tests of the table (a
  feature, a group with a feature off, an unknown name with its line, a value that is no boolean).
- [x] 2.3 Read the `$EXTENSIONS` lines in the parser (design D3): `crates\syntax\src\extensions.rs`, the
  call in `parser\meta.rs`, the flag for the first statement, `Tree::extensions`, and the line accepted in
  `Checker::meta`. Verify: frontend snapshots `tests\frontend\extensions_*.bas` for "A bad $EXTENSIONS
  line" and for the scenario "Below a statement"; unit tests in `crates\syntax` that read
  `Tree::extensions` for each scenario of "The $EXTENSIONS line" and "Where the line stands". The scenarios
  that need a feature to show an effect are verified in task 3.1.
- [x] 2.4 Add `--list-extensions` and put the set into the build cache's key (design D11). Verify: CLI tests
  for "Listing the extensions" and "Extensions and the build cache"; `--help` names the option.
- [x] 2.5 Write the switch's documents: a new chapter `docs\reference\chapters\extensions.md`, a new page
  `docs\reference\entries\$extensions.md` (named `meta-extensions.md` by the skeleton) from `reference.py skeleton`, the settings file's section of
  `docs\MANUAL.md`, and the rows of `docs\LAYOUT.md` for the two new source files. Verify: `reference.py
  render` and `reference.py --check` pass.

## 3. The enum type

- [x] 3.1 Parse the new forms (design D4, D5): the kinds in `kind.rs`, `blocks::enum_block`,
  `Closer::EndEnum`, `blocks::for_each_block`, the `FUNCTION` result clause, the AST types, the
  reserved-word check, and the same forms in the underscore spelling. Verify: frontend snapshots
  `tests\frontend\enum_*.bas` for "The ENUM block", "The words of the feature are reserved where it is on"
  and "The plain spelling and the underscore spelling"; frontend snapshots and CLI tests in
  `crates\driver\tests\it` for "The setting is per file", "Extensions table of the settings file", "A
  file's lines go over the project's default", "A bad extensions table" and "No settings file wanted"; the
  parser's fuzz target runs 60 s without a panic (`tests\fuzz`).
- [x] 3.2 Give the error for `ENUM Hue` with the feature off (design D6). Verify: frontend snapshots for
  each scenario of "ENUM where it is no word of the language".
- [x] 3.3 Add `Ty::Enum(EnumId)`, `Program::enums` and `declare_enums` (design D7): the values, the names,
  the clash checks, and an arm in every `match` over `Ty`, with the lowering in `crates\ir\src\lower.rs`
  and the refusal in `validate.rs`. Verify: the workspace builds with no `_ =>` added; frontend snapshots
  for "Member values", "Every value once, and a member for zero", "The form of the names" and "An enum
  belongs to the whole program"; no existing snapshot changed.
- [x] 3.4 Check the uses (design D7): `Hue.Red`, `AS Hue` in each place of "The enum is a type", the
  `FUNCTION` result, assignment, arguments, comparison, `CONST` and `SWAP`. Verify: frontend snapshots for
  "Members are named with the enum's name", "The enum is a type", "What a file with the feature off may
  use" and "What may be done with an enum value"; one frontend program per place and direction of "A value
  of another type is refused", written
  from the requirement's list (design D12).
- [x] 3.4a Declare and index an array by an enum (design D7): `index_enum` in the array's shape, the
  bounds from the members' values, the index check, the `REDIM` check, an array parameter declared by
  enums with its argument check, and the check of a plain parameter that resizes (design D7). Verify:
  frontend snapshots for the error scenarios of "An array declared by an enum", "REDIM keeps an array's
  enums", "A plain array parameter does not resize an enum's array" and "An array parameter declared by an
  enum"; verification programs for their other scenarios and for "A plain array parameter takes numbers",
  with an enum that has a negative value and one with a gap.
- [x] 3.5 Build the run-time lookups (design D8): the IR's lookup expression, the tables and
  `crates\codegen-cpp\src\enum_rt.h`, and the forms in `sema`. First `Hue(n)` alone, built and run, and
  held to the model of task 1.2: the programs of "A conversion's error behaves as a built-in function's"
  must give what their `ASC("")` twins gave. If they do not, stop and say what differs. Then `CLNG`,
  `ENUMVALID`, `ENUMNAME$`, `Hue(name$)`, `FOR EACH` and `PRINT` of an enum value. Add the row of
  `docs\LAYOUT.md` for the header. Verify:
  verification programs for "From an enum value to a number", "From a number to an enum value" (with an
  `_INTEGER64` and an `_UNSIGNED _INTEGER64` argument out of range), "A conversion's error behaves as a
  built-in function's", "Whether a number is a member's value", "A member's name as a string, and back",
  "PRINT shows a member's name", "A loop over all members", "How a FOR EACH loop is closed and left" (a
  frontend snapshot for the `NEXT d` error) and "Bytes that are no member", each with its reviewed
  `tests\verification\diverged\<name>.out.txt`, its `divergences\` file and its line on `pass.list`.
- [x] 3.6 Check `SELECT CASE` over an enum (design D9). Verify: frontend snapshots for each scenario of "A
  SELECT CASE over an enum names every member".
- [x] 3.7 Show that the other builds take enums (design D12): one enum program built with `--coverage`,
  with the value trace and with the call trace, stepped in a debugger test, and built for wasm. Verify: a
  CLI test for each of the first four, in which a lookup is one step, as a built-in call is; the program
  named in one browser run of `tools\wasm\browser.mjs`.
- [x] 3.8 Write the language's documents: a new chapter `docs\reference\chapters\enums.md`; new pages
  `enum.md`, `enumname$.md` (named `enumname-str.md` by the skeleton) and `enumvalid.md` in `docs\reference\entries\` from `reference.py skeleton`,
  with examples that the reference's example check builds; the pages `for.md`, `select-case.md`, `clng.md`,
  `function.md`, `type.md` and `dim.md` (check each file's name first). Verify: `reference.py render` and
  `reference.py --check` pass.

## 4. The formatter and the editor

- [x] 4.1 Format the new forms (design D10): `walk.rs`, `stmt\decl.rs`, `words.rs`, and the format corpus's
  files with no oracle. Verify: format tests for each scenario of "Layout of an ENUM block" and "Enum names
  spelled as declared"; a formatted file compiles to the same C++ as before formatting.
- [x] 4.2 Add enums to the language server (design D9): the two symbol kinds with their arms in every
  match, the two references of `Hue.Red`, the references of a member's bare name in a later member's
  value, the outline, folding, the hover text in
  `crates\driver\src\hover.rs`, completion, and the document's extensions from `Tree::extensions` and the
  project's default. Verify: tests in `crates\lsp\tests\it` and
  `crates\driver\tests\it\language_features.rs` for each scenario of the delta of spec
  `editor/language-server`.
- [x] 4.3 Add the patterns to `vscode\syntaxes\qb64rust.tmLanguage.json`, and a line to
  `vscode\CHANGELOG.md`. Verify: the grammar's tests in `vscode` pass with a case for each scenario of
  "Highlighting of extension words".

## 5. A new project

- [x] 5.1 Add `--extensions on|off` to `qb64rust init`, the `[extensions]` section of the file it writes,
  and `extensions` in `--plan` (design D13). Edit the `init` section of `docs\MANUAL.md`. Verify: unit and
  CLI tests for each scenario of "Extensions of a new project"; the template test that uncomments each line
  still passes.
- [x] 5.2 Write `[extensions]` and `qb64rust = true` in `vscode\src\newProject.ts`. Verify: the extension's
  test of "QB64: New Project" checks the line, and an `ENUM` block in the new `main.bas` builds.

## 6. Close

- [x] 6.1 Add the `SOMEDAY.md` rows: an underlying type other than `LONG`; several members on one line; a
  `CONST` name in a member's value; members that are bit flags; the debugger showing a member's name; a
  command-line option that turns an extension on; a quick fix that adds the `$EXTENSIONS` line; an enum that names its own default member, which would end the rule
  of a member for zero. Edit the
  row "The first language extensions behind the switch" to say enums are built, and as a checked type.
  Add a line to Civil War Strategy's `docs\qb64-friction.md`, in "What QB64Rust makes of this list", that
  `ENUM` exists (that repo's record, `CLAUDE.md` working rule 2). Verify: each row names this change.
- [x] 6.2 Run `just quick` in the background and read its log. Verify: every step passes, and no snapshot
  of a program without `$EXTENSIONS` changed (`git status --short` shows only new snapshot files).
- [x] 6.3 Update `STATUS.md`'s "Next" and the branch paragraph of "Where we are". Verify: it names this
  change as built, not archived.

## Workflow follow-up

- `check full` in the suites VM, started by the user at the merge into `main`.
- Archive the change after the user has reviewed it.
