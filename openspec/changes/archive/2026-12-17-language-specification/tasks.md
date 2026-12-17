# Tasks

Standing rules: AGENTS.md. No built program changes, so no suite runs in this change. Each task is checked with
`cargo test -p qb64rust-syntax`, the tools' unit tests or the new step, and `just quick` once at the end.

## 1. The notation and the rule check

- [x] 1.1 Write `docs\specification\README.md` (what it covers, that it is not for learning, the planned chapters)
  and `01-notation.md`: the EBNF of design D1, the words error, implementation-defined and undefined, the form of
  rules, conformance, and editions (from `compiler/editions` and `compiler/extensions`). Verify: every rule has its
  `src:` and `test:` comments.
- [x] 1.2 Write `tools\specification\specification.py` with `render` and `--check` (designs D2 and D7), its
  `README.md`, and `retired.md`. Verify: `test_specification.py` has a failing case for each cause that the
  requirements "The specification check" and "The check of the pages" name, and a passing one.
- [x] 1.3 Add the step `specification` to `tools\check\steps.py`. Verify: `just check specification` passes, and
  `just check tools-check` passes.
- [x] 1.4 Add the `DECISIONS.md` row: the user asked for this change on 2026-12-17; the specification is for `next`,
  written by hand beside the specs. Shorten the tree-sitter row of `docs\todo\someday\tools.md`: it starts from
  `grammar.md`, and its sentence that no one has asked for a specification goes. Verify: both name this change.

## 2. Expressions: the grammar and its test

- [x] 2.1 Write the productions of the tokens and of expressions in `grammar.md`, from the draft in `studies\67` §6,
  `lexer.rs` and `parser\expr.rs`. Verify: 2.2's test finds every name defined and reached.
- [x] 2.2 Write the EBNF reader and the recognizer in `crates\syntax\tests\it\grammar.rs` (design D3). Verify: unit
  tests with a small ambiguous grammar, a left-recursive one, an empty repetition, an undefined name and an
  unreached production.
- [x] 2.3 Compare the token productions with the lexer's tokens, and the expressions with the parser: each expression
  node of the programs of design D4, and broken copies of it, put after `x =`. Verify: the test passes, and fails
  when the line of `MOD` is taken out of the grammar and when a prefix `+` is added to it.
- [x] 2.4 Write down the test's time, the longest program's time and the length of the list of differences in
  `design.md`, in place of the guesses. Verify: the list has 10 lines or fewer, or the user has been asked how to
  go on.

## 3. The whole core grammar

- [x] 3.1 Add the productions of simple statements: assignment with the compound forms and several results, `PRINT`
  and the other statements the parser reads by hand, jumps, calls, `DATA` (`assign.rs`, `print.rs`, `io.rs`,
  `flow.rs`, `call.rs`, `data.rs`, `errors.rs`).
- [x] 3.2 Add declarations: `DIM` and `REDIM`, types with `LIST OF` and `MAP OF`, `CONST`, `OPTION`, `DECLARE`
  (`decl.rs`, `proc.rs`).
- [x] 3.3 Add blocks, procedures, modules and the source file (`blocks.rs`, `proc.rs`, `module.rs`, `mod.rs`), and
  compare whole programs (design D4). Verify 3.1 to 3.3 together: the test passes on the four folders, with each
  difference corrected in the grammar or listed with its rule.
- [x] 3.4 Add the broken copies of whole programs (design D5) and the least numbers of programs compared, accepted
  and rejected. Verify: the test passes with three other seeds too, adds 30 seconds at most on the host, and fails
  when one production of 3.1, 3.2 and 3.3 each is taken out.
- [x] 3.5 Add `docs/specification/grammar.md` and `tests/specification/**` to the inputs of `nextest`. Verify: a
  test in `test_check.py` holds that a change to the grammar plans `nextest`.
- [x] 3.6 Run once with `QB64RUST_GRAMMAR_ALL=1`. It only parses, so it runs on the host. Verify: it passes, and its
  time and number of programs are in `design.md`.

## 4. Chapters 2 and 7

- [x] 4.1 Write `02-source-text.md`: encoding, lines and continuation, comments, tokens, names and suffixes, and the
  reserved words of `next` as a link to the reference's appendix, with what `next` changes. Verify: the step
  `specification` passes; each rule was tried with a small program in `next`, and a rule that did not hold is
  corrected.
- [x] 4.2 Write `07-expressions.md` from `studies\67` §6 in the parts of "The form of a section", with Q1 to Q11
  marked where they apply, and with the gaps the draft names: operands of `_OFFSET` and `_BIT`. Verify: as 4.1, and
  the first page lists the open rules.
- [x] 4.3 Link the specification from `docs\reference\chapters\editions.md`, add its rows to `docs\LAYOUT.md`, and
  say in `studies\67` that the draft chapter and the design moved here, under the rule for finished parts of a study.
  Verify: `just check reference` passes.

## 5. Closing

- [x] 5.1 Run `just quick`. Verify: it passes, or each failure is explained.
- [x] 5.2 Update "Next" in `STATUS.md`: the user reads the three chapters and the grammar, then decides on the other
  eleven chapters, the conformance programs and Q1 to Q11. Verify: `openspec validate language-specification
  --strict` passes.
