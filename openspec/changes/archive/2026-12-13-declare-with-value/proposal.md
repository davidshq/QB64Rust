# Proposal: declare-with-value

## Why

A variable is declared on one line and given its first value on another, and a loop counter is declared
apart from its loop. In Civil War Strategy, 848 lines are local `DIM`s, 7.6% of its code. 201 of them declare a
loop counter, and 308 declare a variable whose first value is set by a plain assignment soon after
(`studies\63` §3 row 1, measured on 2026-12-12). The study ranks this first among new features: front end
only, and every procedure gets shorter. The user asked for this change on 2026-12-13.

## What Changes

- A new language extension, `DIMINIT` (design decision 5). Where it is on:
  - `DIM name AS type = expression` declares the variable and assigns it the value. Each time the line runs,
    the value is assigned again, as `DIM name AS type: name = expression` would do. Each item of a list may
    have its own value: `DIM a AS LONG = 1, b AS LONG = a + 1`. The form `DIM AS LONG a = 1, b = 2` works
    too, and so does `DIM SHARED` at module level.
  - `FOR name AS type = start TO end [STEP step]` declares the counter in the loop's line. The counter is
    known only from that `FOR` line to its `NEXT`. A second loop in the same procedure may declare the same
    name again.
- What is refused, each with a compile error that says why:
  - a value on an array (`DIM a(3) AS LONG = 0`), and in `STATIC`, `REDIM`, `COMMON` and `SHARED`;
  - a value on a name with no type written (`DIM n = 5`): no `AS` clause and no suffix. This keeps open a
    later form that takes the type from the value;
  - a `FOR` counter whose name is already a variable where the loop stands;
  - a use of a loop's counter outside the loop.
- `DIMINIT` joins the group `QB64RUST`, so the edition `next` turns it on. It is not breaking: every form it
  adds was a compile error before. A program with no `$EXTENSIONS` line and no `edition` key compiles as
  before, to the same C++.
- The formatter lays out the new forms (`DIM n AS LONG = 5`, `FOR i AS INTEGER = 1 TO 3`).

Not in this change:

- A declared counter in `FOR EACH` (`FOR EACH s AS Side IN Side`).
- A type taken from the value, as FreeBASIC's `Var` does.
- Values for arrays and records written as lists (`= {1, 2, 3}`).
- A rewrite of the formatter that joins a `DIM` and the assignment after it, or moves a counter into its
  `FOR` line. A program is moved over by hand; Civil War Strategy's own move is the game's decision, in its
  repo.
- `+=` and `RETURN value`, rows 2 and 3 of `studies\63` §3, which are changes of their own.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language/arrays-and-types`: a `DIM` item with a value, where `DIMINIT` is on, and what is refused.
- `language/control-flow`: a `FOR` line that declares its counter, the counter's scope, and what is refused.
- `compiler/extensions`: the feature `DIMINIT`, in the group `QB64RUST`, with no underscore spelling.

## Impact

- `crates\base\src\extensions.rs` (the feature); `crates\syntax\src\parser\decl.rs` (`dim_item`) and
  `parser\blocks.rs` (`for_header_parts`), with a new node kind for the value; `crates\syntax\src\ast.rs`
  (accessors); `crates\sema\src\check\decl.rs` (`declare_items`, `lookup_var`) and `check\blocks.rs`
  (`for_block`, `for_header`); `crates\format\` (layout); `crates\lsp\` where it finds a variable's
  declaration.
- No new IR statement: a value becomes an assignment, and each loop's counter becomes a local variable of
  its procedure. A variable gets a number (`instance`) in `sema` and the IR, so that two loops' counters of
  one name and type get two C++ names (`crates\codegen-cpp\src\names.rs`).
- `tests\verification\`: a new family with reviewed outputs in `diverged\`, each beside a twin in plain QB64
  that `qb64pe.exe` records. `tests\frontend\`: a program for each refusal.
- The reference: the entries `dim.md`, `for.md` and `meta-extensions.md`, and the chapters `extensions.md`,
  `editions.md`, `arrays-and-types.md` and `control-flow.md`.
- `CHANGELOG.md` names what `next` gained, as spec `compiler/editions` asks.
