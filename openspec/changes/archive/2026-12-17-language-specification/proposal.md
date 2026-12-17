# Proposal

## Why

The edition `next` has no judge but our own compiler: if the compiler is wrong, nothing outside it says so. Its
syntax is written down only as parser code, and one drafted chapter found five rules that no spec states
(`studies\67`). A specification with a checked grammar gives `next` a definition of its own before 1.0.

## What Changes

- **A language specification begins**, in `docs\specification\`, for the edition `next` only. This change writes the
  first page and chapters 1 (notation, conformance, editions), 2 (source text, lines, tokens, names) and
  7 (expressions) of the 14 planned.
- **A formal grammar of the whole core language**, in EBNF, in `docs\specification\grammar.md`. It covers the
  chapters that are not written yet too. The forms of the library's statements, such as `LINE` and `OPEN`, stay in
  the built-in table and on the reference's pages.
- **Numbered rules in plain English** for what the grammar cannot say. Each rule names its source, and a test or
  that it has none. The meaning of a program is prose, not mathematics.
- **A test that holds the grammar to the parser**, on the repository's programs and on broken copies of them. The
  two must accept and reject the same programs, but for a list of known differences.
- **A check of the rules**, a step of `just quick`: numbers used once, sources that exist, tests that exist, and
  the count of rules without a test.
- **Open behaviors stay marked.** The eleven behaviors that `studies\67` §7 puts up for a ruling (Q1 to Q11) are
  described as the compiler does them today, and marked as open.

Not in this change:

- any change to the compiler, so none of Q1 to Q11 is decided or built here;
- the other eleven chapters, and the appendixes on the edition `qb64pe` and on implementation-defined behavior;
- a set of conformance programs, at least one per rule;
- the website, and the tree-sitter grammar of `someday\tools.md`.

After this change the user looks at the three chapters and the grammar, and decides whether the rest is written.

## Capabilities

### New Capabilities

- `testing/language-specification`: what the specification covers, the form of its rules and its grammar, and the
  two checks that hold it to the compiler and to its sources.

### Modified Capabilities

None. The specs under `openspec\specs\language\` keep their requirements.

## Impact

- New: `docs\specification\`, `tools\specification\`, a test in `crates\syntax\tests\it\`, and the list of known
  differences in `tests\specification\`.
- `tools\check\steps.py`: a new step, and one more input of `nextest`.
- `docs\LAYOUT.md`, `docs\DECISIONS.md`, `docs\todo\someday\tools.md`, whose row says that no one has asked for a
  specification, and a link from the reference's chapter on editions.
- No new dependency, and no change to the compiler, libqb or any built program.
- A cost that stays: a change to the syntax of `next` edits the grammar in the same change, or `nextest` fails. A
  change to a rule's behavior must edit the rule, and no check finds that one.
