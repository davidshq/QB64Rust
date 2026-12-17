# Design

## Context

See `proposal.md` for why. `studies\67` holds the survey, the plan of 14 chapters and a draft of chapter 7.

What the design rests on, read in the code on 2026-12-17:

- The parser is recursive descent by hand, 16 files in `crates\syntax\src\parser\`. A statement is chosen by its
  first word, and words are recognized by their text (`mod.rs`, `word_statement` and `simple_word_statement`).
- A built-in statement with a form of its own is read by its template from the built-in table (`template.rs`), not
  by a rule of the parser.
- `parse_settled_on` gives a program's trees with their diagnostics. The tree of a file keeps the code that a `$IF`
  leaves out in an `InactiveCode` node. `SourceMap::set_project_extensions` turns extensions on for a file.
- 6,582 `.bas` files lie under `tests\`, and 6,459 of them include no file. With the programs of `verification\`,
  half have 49 words or fewer, and 95% have 355 or fewer.
- `reference.py` already checks `src:` comments (`check_src`) and refreshes generated blocks.

**Who decided what.** The user asked for this proposal on 2026-12-17, with its scope: the edition `next`, written by
hand beside the specs, ECMA-55's section parts, chapters 1, 2 and 7, the whole core grammar, and both checks. The
decisions below are Claude's.

## Goals / Non-Goals

**Goals:**
- One text of the grammar, which a person can read and a test can run.
- A change to the parser that is not in the grammar is found by `just quick`.

**Non-Goals:**
- A parser made from the grammar. The hand-written parser stays, with its messages and its recovery.
- A grammar without ambiguity. `a(1)` is an array's element or a call, and only the declarations tell.
- Finding a rule whose sentence has become wrong. Only a test of that rule does.

## Decisions

### D1. The notation is Go's EBNF

`=` defines, `.` ends, `|` chooses, `[ ]` is optional, `{ }` repeats, `( )` groups, `"…"` is a word or a sign. A
name that starts with a capital is a production over tokens. A name in lower case is a token, defined over
characters. Two additions, both stated in chapter 1:

- A quoted word matches in any case of letters.
- A token may be described in words between `<` and `>` where characters cannot say it, such as `<any byte but a
  line end>`. The test knows each such description by name, and fails on one it does not know.

*Alternative:* the ISO 14977 form. Rejected: its commas between all the parts make the grammar harder to read.

### D2. The grammar has one home, `grammar.md`, and chapters quote it

`grammar.md` holds every production, grouped by the 14 chapters. A chapter's Syntax part holds a block that
`specification.py render` writes, between `<!-- grammar: Expression Operand -->` and its end mark, as `reference.py`
does for its blocks.

`studies\67` §5 wanted the productions in the chapters and collected them in an appendix. That does not work while
eleven chapters are missing, since their productions would have no home.

### D3. The test recognizes with Earley's algorithm, in Rust, without a dependency

`crates\syntax\tests\it\grammar.rs` reads `grammar.md`, turns it into plain rules and runs Earley's algorithm over a
program's tokens. The algorithm takes any context-free grammar, ambiguous ones too, so the grammar can be written
for its reader. The test is in Rust because it needs the lexer and the parser.

*Alternatives:* a parser generator, which is a dependency and forces a form on the grammar; tree-sitter, which is a
C library with the same problem; a recursive-descent reading of the EBNF, which cannot take left recursion and
hides ambiguity by its order of choices.

### D4. What is compared

For each program, with the group `QB64RUST` on:

1. The lexer's tokens are checked against the lower-case productions: the text of each name, number and string must
   match its production.
2. The main file's tokens go to the recognizer, without blanks, comments, metacommand lines and `InactiveCode`. Line
   ends stay: they separate statements. A `+`, `-` or `*` with `=` right after it is one token (`+=`), and a `REM`
   comment right after `THEN` is the word `REM`, since it ends the single-line `IF`.
3. A library statement counts as one token, `library_statement`. That is a `BuiltinStmt`, `KeyStmt` or
   `PaletteUsingStmt` node; a `CallStmt` whose name, after any `CALL`, has statement templates or is a built-in SUB;
   and an `Error` node at a statement's start whose first word is a library word but no statement word (the
   parser's error for a form no template fits). So the grammar takes the parser's word for where such a statement
   ends, and its form is not tested here. The call-site programs and the reference's availability check test that.
4. The grammar's yes or no is compared with the parser's: its first error, or else the first `Error` node outside a
   library statement. Not counted are errors after a library statement's first word, errors on a metacommand line,
   an `IMPORT`'s "no file" error (the loader's), and "statement matches none of its forms". An "expected …" error at
   the start of a comment that looks like a metacommand counts: the statement before it was cut short.

Where a word may not be a name, the test uses the reserved words from `crates\syntax`, as `is_keyword_in` gives them
for `next`, and two lists of statement words that `grammar.md` names in prose ("Words a name may not be").

The programs are those under `tests\frontend`, `corpus`, `callsite` and `guide`, which are inputs of `nextest`
already, and `tests\specification\`. A program that includes a file, or whose `$EXTENSIONS` line spells `_ENUM` or
`_MODULES` and so reserves other words than `next`, is left out. `QB64RUST_GRAMMAR_ALL=1` adds the rest of `tests\`
and `verification\`, for a run by hand at the end of a change to the grammar.

### D5. Broken copies change one token

A copy drops, doubles or swaps one token, or replaces it with one from elsewhere in the program, outside library
statements. The seed is fixed, as in `mutate.rs`. Most copies are still programs or are clearly broken, and either
way the two verdicts must agree. This is the direction that finds a grammar that accepts too much: the repository's
own programs rarely hold a syntax error.

Each program gets three copies. The aim is that the test adds 30 seconds at most to `nextest` on the host, with the
programs shared among threads; it adds about 5. If it takes longer, the number goes down before the set of programs
does. Line ends and library statements are not changed, and the text between tokens stays.

`nextest` runs the default seed. `QB64RUST_GRAMMAR_SEED=<n>` runs another, and `QB64RUST_GRAMMAR_SHOW=<n>` prints
more than 20 differences. Other seeds find corners the default one misses. Seeds 1 to 25 all pass; on the way they
found such corners, each corrected in the grammar or listed.

### D6. Known differences are a list, tied to rules

`tests\specification\grammar-differences.list` holds one line per kind of difference: the side that accepts, a part
of the parser's message, and the rule that states it. Matching by the message, not by the program, keeps the list
short and lets it cover broken copies. Where the grammar rejects and the parser accepts, there is no message. Such a
line names the program. A line that no difference matches fails the test, at the default seed. So a difference
that only a broken copy shows gets a small program of its own in `tests\specification\differences\`, which every
seed compares.

Every line is a decision for a person: the grammar is wrong, the parser is wrong, or the difference belongs in a
numbered rule. **A difference that shows the parser accepting what it should not is reported to the user and listed,
not fixed here.**

### D7. Rules are list items with two comments

```
- `expr.prec.2` Binary operators of one level group from the left. `2 ^ 3 ^ 2` is 64.
  <!-- src: language/numeric-semantics "Power" -->
  <!-- test: crates\syntax\tests\it\parser.rs -->
```

- `src:` takes what `reference.py`'s `check_src` takes. `specification.py` imports that function. A source in code
  names the file without line numbers, so that `shift_citations.py` has nothing to move here.
- `test:` names a program or a test file, or is `none`.
- `<!-- open: Q7 -->` marks a rule under a ruling. `render` writes "(open: Q7)" after the rule's name, so that a
  reader sees it too.
- `docs\specification\retired.md` lists the names that are no longer used.

### D8. Beside the specs, and which one rules

For `next`, the specification is meant to rule: where it and a spec under `openspec\specs\` disagree, one of them has
an error, and it is fixed when found. While only three chapters exist, the first page says that for everything else
the reference and the specs hold. The specs stay the record of each feature and of what QB64pe does.

### D9. Where the code lives

| Part | Place |
|---|---|
| The chapters, the grammar, the first page, the retired names | `docs\specification\README.md`, `grammar.md`, `01-notation.md`, `02-source-text.md`, `07-expressions.md`, `retired.md` |
| `render` and `--check` | `tools\specification\specification.py`, its tests in `test_specification.py` |
| The step `specification` | `tools\check\steps.py`, in `QUICK`; inputs: `docs\specification\**`, `openspec\specs\**`, `tools\specification\**`, `tools\reference\reference.py` |
| The recognizer and the comparison | `crates\syntax\tests\it\grammar.rs` |
| The grammar and the list as inputs of `nextest` | `RUST_TEST_READS` in `tools\check\steps.py` |

## Risks / Trade-offs

- [The grammar and the parser differ in many small ways, and the list grows long] → Group 2 did expressions alone
  first. Measured on 2026-12-17: 17,191 different expressions from the four folders, each once as written and once
  broken, 34,382 texts, of which the parser rejected 11,332. The grammar and the parser agreed on all of them with
  no line in the list, and so they did with three other seeds. The only difference found on the way was
  `ENUMNAME$(…)` and `ENUMVALID(…)`, which hold words a name may not hold; the grammar now has them.
- [The list grows long with whole programs] → Measured on 2026-12-17 with the whole grammar: 3,886 programs, of
  which the parser accepts 3,818, and 11,652 broken copies. The list has 12 lines, two more than the limit task 2.4
  set. Eleven are rules of chapters not yet written that a context-free grammar cannot carry: five on where a
  module's lines stand, each matching one message of the parser, and one each on a `_CONTINUE` outside a loop, an
  `EXIT` outside its block, a block that a single-line `IF` opens and does not close on its line, a `RETURN` with
  values outside a procedure, a block across a `$IF` and a quoted `DATA` item. One is `ENUMNAME` and `ENUMVALID`,
  left to `sema`, which rule `source.name.3` states. The test fails when a line says `chapter N not written` for a
  chapter that is written, so that the lines move to rules as chapters are written.
- [The rest of the repository holds forms the four folders lack] → One run with `QB64RUST_GRAMMAR_ALL=1` on
  2026-12-17: 11,185 programs, of which the parser accepts 10,880, and 33,186 broken copies, in about 20 s on the
  host; the longest program took 1.5 to 2.8 s. It found differences the four folders had not shown. Corrected in
  the grammar: an `INPUT` prompt with no variable, `REDIM`'s words, a `TYPE` member named `_STATIC`, and a
  `DECLARE` line's stray comma and empty `ALIAS`. Listed: the `EXIT` line, widened from `EXIT DO` to every `EXIT`,
  and the block left open by a single-line `IF`.
- [Earley's algorithm is too slow on long programs] → The whole test, programs, copies, expressions and unit tests,
  takes 4 to 7 s on the host. The longest program, `tests\corpus\screen\g12_game.bas`, takes 1.1 to 1.5 s, so no
  size limit is needed.
- [The grammar copies the parser's accidents, such as `5 + +3`] → It describes `next` as it is. Such a form gets a
  rule marked open. A ruling then changes the parser, the grammar and the rule together.
- [The chapters drift from the compiler] → The grammar cannot. A rule can, where it has no test. The count of such
  rules is printed at each run, and the conformance programs are the next change if the user goes on.
- [Two texts to edit for each change to the language] → Accepted in the choice of a hand-written specification. The
  cost is one production and a few rules per change.
- [Reading time for the user] → Three chapters, about 4,000 words by the length of the draft, a guess. The grammar
  is 430 lines.

## Open Questions

- Should the website show the specification? It can wait until the user has decided whether the rest is written.
