# Tasks

Standing rules: AGENTS.md. What this change does differently:

- A program with `INTERPOLATION` on cannot be recorded with `qb64pe.exe`. Its output is reviewed and kept in
  `tests\verification\diverged\`, and a twin written with `+` and `_TOSTR$` is recorded with `qb64pe.exe`
  beside it (design 10).
- The lexer changes for every file (design 5). So task 2.1 compares trees over the corpus, where the other
  extensions needed no such check.

## 1. Decisions and the feature

- [x] 1.1 Write a program that prints `_TOSTR$(v)` and `LTRIM$(STR$(v))` for values of each numeric type
      (small, large, negative, fractions, values `STR$` shows with an exponent), run it with `qb64rust`, and
      show the user the table with decision 2. Put design decisions 1 to 4 and 6 to the user, one at a
      time, each with the panel's view. Write a `DECISIONS.md` row with the answers and with `INTERPOLATION`
      joining `next`. If an answer differs from the recommendation, change the specs and the design of this
      change before any code. Done when the row is written and
      `openspec validate string-interpolation --strict` passes.
- [x] 1.2 Add `Feature::Interpolation` to `crates\base\src\extensions.rs` (`FEATURES`, group `QB64RUST`, no
      underscore spelling). If another new feature merged since this change was written, bring the delta of
      `compiler/extensions` up to the list as it now is. Verify with unit tests there, with
      `cli::extensions_list` for `--list-extensions`, and with `tests\frontend\` programs for
      `$EXTENSIONS:_INTERPOLATION` (unknown name) and `$EXTENSIONS:QB64RUST` with an interpolated string.
- [x] 1.3 Edit `docs\reference\chapters\extensions.md`, `docs\reference\entries\meta-extensions.md` and
      `docs\reference\chapters\editions.md` to name the feature and say that `next` turns it on. Add the
      `CHANGELOG.md` entry under what `next` gained (not breaking). Verify with `reference.py render` and
      `reference.py --check`.

## 2. The string

- [x] 2.1 Lexer: the token kinds `InterpStart`, `InterpText`, `LBrace`, `RBrace` and `InterpEnd` in
      `crates\syntax\src\kind.rs`, made in `crates\syntax\src\lexer.rs` (design 5), and
      `crates\syntax\src\data.rs` giving a `DATA` line's items as before. Verify with lexer tests for
      `$"a{b}c"`, `$"{{x}}"`, `$"a""b"`, `$"{f("q")}"`, `$""`, a string cut by the end of the line inside and outside
      braces, `a$"x"`, `'$"x"` and `REM $"x"`; with a `tests\frontend\` or corpus-slice program for
      `DATA $"a{b}"`; and with the syntax crate's corpus tests giving the same trees as before.
- [x] 2.2 Parser: the node kinds `InterpString` and `InterpHole`, read in
      `crates\syntax\src\parser\expr.rs` when the feature is on, the errors for empty braces, a missing `}`
      and a `}` alone, and `InterpString::parts()` in `ast.rs` (design 7). With the feature off, the error
      at the `$` is today's. Verify with tests in `crates\syntax\tests\it\parser.rs` with the feature on and
      off, and by comparing the errors of `PRINT $"x"` with the feature off against the build before this
      change.
- [x] 2.3 Sema: an `InterpString` in `crates\sema\src\check\expr.rs` as the joining of its parts, numbers
      through the check of `_TOSTR$`, and the refusal in `crates\sema\src\consteval.rs` (design 8). The
      error for a `:` in braces names `_TOSTR$` and `PRINT USING`. Verify with `cargo test -p qb64rust-sema`
      and with programs in `tests\frontend\` for each error of spec `language/string-interpolation`, and one
      with the feature off.
- [x] 2.4 Write the reference: a new chapter `docs\reference\chapters\string-interpolation.md` (the form,
      that a number has no blank before it and how that differs from `STR$` and `PRINT`, with the table
      of design 2 and the `_FLOAT` set from `0.1#`, the braces and `""`, the refusals), pointers to it in `docs\reference\entries\_tostr-str.md` and `str-str.md`, and the
      chapter's row in `docs\LAYOUT.md` if chapters are listed there. Verify with `reference.py render` and
      `reference.py --check`.

## 3. The formatter, the editor and the recorded programs

- [x] 3.1 Layout in `crates\format\`: the string's own tokens as written, the braces' content as code
      (design 9). Verify with tests in `crates\format\tests\it\rules.rs`, among them that formatting twice
      changes nothing, and that `format-oracle` (`cargo test -p qb64rust-driver format_oracle`) is unchanged.
- [x] 3.2 The editor: go-to-definition and rename on a name in braces, the semantic tokens of `crates\lsp\`,
      and the grammar in `vscode\` for the string and its braces. Verify with tests in
      `crates\driver\tests\it\language_features.rs` and the grammar's own tests in `vscode\`.
      (Built: definition, references and rename needed no change, `name_in_an_interpolated_string`;
      `crates\lsp\` has no semantic tokens; the grammar's rule `interp-string`, tested by
      `vscode\test\grammar\interpolation.bas`, and a scenario in `editor/language-support`.)
- [x] 3.3 Add the verification family (the next free number): strings and each numeric type in braces,
      against `_TOSTR$`, with a `_FLOAT` set from `0.1##` and from `0.1#`; calls, operators and string
      literals in braces; doubled braces; `""` and a backslash in the text; a string with no
      braces and an empty one; an interpolated string as an argument, beside `+`, in `PRINT` with `;` and
      `,`, and in a UTF-8 program (`$STRINGS:UTF8`) with text beyond ASCII; the order of evaluation; a
      run-time error in braces with `ERL`. Write each program's twin with `+` and `_TOSTR$`, record the
      twins with `qb64pe.exe`, read each `qb64rust` output against its twin's, and keep it in
      `tests\verification\diverged\`. Add the family's line to `tests\verification\README.md` and the
      programs to `pass.list`. Verify by running the family's programs on the host, named one by one.
      (Built: `v95_a1`, `a2`, `b1`, `b2`. `PRINT` with `,` is left out: with its output redirected,
      QB64pe's twin writes spaces forever, `DIVERGENCES-QB64PE.md` D-011.)
- [x] 3.4 A test in `crates\driver\tests\it\editions.rs`: a program in the edition `next`, with no
      `$EXTENSIONS` line, that prints an interpolated string. Verify with
      `cargo test -p qb64rust-driver editions`.

## 4. Records and the whole

- [x] 4.1 Add rows to `docs\todo\someday\language.md` for what the proposal leaves out: a format and a width
      in braces, an interpolated string in a `CONST`, a string of several lines, escapes such as `\n` and
      `\t` for all strings of `next` (design 3), and a formatter rewrite that turns joined text into an
      interpolated string. Rewrite the row "The first language extensions
      behind the switch" there for string interpolation.
- [x] 4.2 Mark row 5 of `studies\63` §3 as built, in the study's text, and the same in `studies\48` §4.2, §5
      and §6.2. Update `STATUS.md` "Next" and its "Waiting on the user" line for `studies\63`.
- [x] 4.3 Run `just quick` in the background and read its log. Say what ran and what stood. Then say how
      long `check full` in the suites VM takes and start it when the user agrees: the lexer's change reaches
      every program, which the fast checks cannot show (AGENTS.md working rule 6, case 2).
      (Ran 2026-12-14: 20 steps passed, `verification` 4,672 of 4,672. Three failed, none from this change:
      `libqb-unit` and `linux-tier1`, both fixed and passing when run again, and `wasm-slice`, whose browser
      harness failed three programs with `EBUSY` that then passed alone.)

## Workflow follow-up

- Civil War Strategy may turn `INTERPOLATION` on in its own `qb64rust.toml`; that is the game's decision, in
  its repo.
- Archive the change after the user's review.
