# Design

## Context

The user decided the shape (`DECISIONS.md`, 2026-12-13 and 2026-12-14): a FUNCTION returns one or more
values with `RETURN`, a SUB returns none and a bare `RETURN` leaves it, SUB and FUNCTION have the same
rules, `EXIT SUB` and `EXIT FUNCTION` stay, and `GOSUB` is off in `next` with no key. The research behind it
is in `studies\64`. This document says only how it is built.

What the code does today, read on 2026-12-13:

- `crates\syntax\src\parser\flow.rs`, `jump_stmt`, reads `GOTO`, `GOSUB` and `RETURN` with their target: a
  label or a line number. A `RETURN` at the end of a statement is bare. The node is a `ReturnStmt`.
- `crates\sema\src\check\flow.rs`, `return_stmt`: in a SUB or FUNCTION, a `RETURN` with a target is already
  a compile error. A bare one pushes `StmtKind::Return(None)`, the return from a `GOSUB`.
- `crates\sema\src\check\proc.rs`, `exit`: `EXIT SUB` and `EXIT FUNCTION` push `StmtKind::Exit`. A FUNCTION's
  result is a place of its own in `sema` (`Result(ProcId)` in `crates\sema\src\lib.rs`).
- Where `COLLECTIONS` is on, a FUNCTION header takes `AS type` after its parameter list (spec
  `language/collections`, "A FUNCTION's result written with AS").
- `ON TIMER`, `ON KEY` and `ON STRIG` take `GOSUB label` or a SUB's name (spec `language/events`).
- `crates\syntax\src\parser\assign.rs`, `assign_stmt`, reads `[LET] target = expression`. A statement that
  starts with a name and is no assignment is read as a call of a SUB.

## Goals / Non-Goals

**Goals:**

- `RETURN` has one meaning: it leaves the procedure, with a FUNCTION's results.
- A call that shows its results: they stand to the left of `=`.
- A file with the extension off is read and compiled exactly as before.
- No new IR statement.

**Non-Goals:**

- `GOTO`: it stays, with a lint a project may turn on (`studies\64` §1 point 11). The lint is not part of
  this change.
- A group of values as a value of its own (a tuple type).

## Decisions

### 1. RETURN gives a FUNCTION's results and leaves a SUB (user, 2026-12-13)

`RETURN value` and `RETURN a, b` in a FUNCTION; a bare `RETURN` in a SUB.

### 2. EXIT SUB and EXIT FUNCTION stay (user, 2026-12-13)

So does the assignment to a FUNCTION's name, since `EXIT FUNCTION` leaves with what was assigned to it. In a
FUNCTION with several results the results' names take that part: each is a variable of the FUNCTION, and
`EXIT FUNCTION` leaves with what they hold (`studies\64` §1 point 8).

### 3. GOSUB is off (user, 2026-12-14)

No key turns it back on. It is built as part of this feature: where `RETURNVALUE` is on, `GOSUB` is a compile
error. So `next` gets it through the group `QB64RUST`, with no new kind of setting.

- *Why here:* the two belong together. With `GOSUB` gone, every `RETURN` leaves a procedure. FreeBASIC ties
  them the same way (`Option Nogosub`).
- *Alternative:* a feature of its own. A file could then have `RETURN value` beside `GOSUB`, which needs the
  rule for a bare `RETURN` that this decision removes.
- What goes with it: `ON n GOSUB`; `RETURN`, `RETURN label` and `RETURN` with a line number in the main
  module; and `GOSUB label` after `ON TIMER`, `ON KEY` and `ON STRIG`. Each error names what to write: a SUB
  and its call.

### 4. RETURNS in the header, in place of AS type (user, 2026-12-14)

`RETURNS LONG` for one result and `RETURNS (quotient AS LONG, remainder AS LONG)` for several. `AS` then has
one meaning, "of type".

- `RETURNS type` is read where `COLLECTIONS` or `RETURNVALUE` is on. The list in parentheses needs
  `RETURNVALUE`.
- `AS type` after the parameter list, which `COLLECTIONS` added on 2026-12-07, becomes a compile error there
  that names `RETURNS`. The parser still reads it, so that the message can say what to write.
- About 90 files of this repo hold the old form (tests, the reference, the guide); task 3.8 changes them.
- QB64pe's commits after 4.7.0 accept `AS type` in a header with no extension on (its pull request 779). That
  is the row "A FUNCTION that returns a user type" of `docs\todo\someday\qb64pe-features.md`, and it is not
  built here. If it is built, it is for files with these extensions off.

### 5. The feature

`Feature::ReturnValue` in `FEATURES` of `crates\base\src\extensions.rs`, with `adds_words` false, in the
group `QB64RUST`. `RETURNS` is read by its place after the header and not reserved, so the feature has no
underscore spelling. Joining `next` needs a `CHANGELOG.md` entry that calls it breaking (spec
`compiler/editions`, "What may join the next edition").

### 6. The syntax tree

- **Which body the parser is in.** `crates\syntax\src\parser\proc.rs` sets a field of the `Parser` to SUB or
  FUNCTION after the header and clears it at `END SUB` or `END FUNCTION`.
- **`RETURN`.** In `jump_stmt` (`parser\flow.rs`), when the feature is on and the field is set, a `RETURN`
  becomes a new node kind `ProcReturnStmt` (`crates\syntax\src\kind.rs`) that holds zero or more expressions
  separated by commas. In the main module it stays a `ReturnStmt`, which `sema` refuses. The rule for `ELSE`
  in a one-line `IF` holds: the last expression ends before `ELSE`.
- **The header's results.** After the parameter list, or after the name where there is none, `RETURNS`
  starts a new node kind `ResultList`: one type, or `(name AS type, …)`. It is read where `RETURNVALUE` or
  `COLLECTIONS` is on. The `AS type` that `COLLECTIONS` reads there today is still read, and `sema` refuses
  it.
- **The list of targets.** A new node kind `MultiAssignStmt`: two or more targets, `=`, and one expression.
  The statement dispatch in `parser\mod.rs` sends a line there when the feature is on and it begins with a
  variable's or a member's name directly followed by a comma, where the name is no built-in statement's
  word. A call of a SUB cannot begin so, since its first argument is never empty.
- `GOSUB` and its forms are parsed as today.

With the feature off nothing new is read, so the old errors come out unchanged.

### 7. Checking: sema

- **`ProcReturnStmt`**, a new function `proc_return` in `crates\sema\src\check\flow.rs`: the count of values
  against the procedure's results (none for a SUB), each value checked as the right side of an assignment
  to its result, all evaluated before any is stored, then `StmtKind::Exit`.
- **Several results.** The first result is the FUNCTION's result place, as today. Each further result is a
  hidden parameter of the procedure that the caller passes by reference. A procedure's record in
  `crates\sema\src\lib.rs` gains its results' names and types. Inside the FUNCTION each result's name is a
  variable that stands for its place, so an assignment to it, `EXIT FUNCTION` and the end of the FUNCTION
  need nothing more.
- **`MultiAssignStmt`**, a new function in `crates\sema\src\check\mod.rs`: the call is checked as a call of
  a FUNCTION with several results; a hidden local of the caller stands for each result; after the call each
  target is stored from its local through `assign_place`, left to right. The call comes first, so
  `m, n = Swap(m, n)` works.
- **The refusals of decision 3**, where the file has the feature on: `GOSUB`, `ON n GOSUB` and a
  `ReturnStmt` in `check\flow.rs`, and the `GOSUB label` form where the event statements are checked.
- The other errors of the spec: a call with several results inside an expression in `check\expr.rs`, an
  assignment to the name of a FUNCTION with several results in `assign` (`check\mod.rs`), and `AS type`
  after a header's parameter list in `check\proc.rs`.
- `crates\sema\src\check\modules.rs`: an exported FUNCTION carries its results.
- Nothing is planned below `sema`. Task 3.2 confirms that hidden reference parameters and hidden locals
  carry every type a result may have; if a type needs more, that is the one addition.

### 8. The formatter and the editor

- `crates\format\`: `ProcReturnStmt` as the word and its values, `, ` between them; `RETURNS` in the keyword
  style and its list laid out as a parameter list; `MultiAssignStmt` with `, ` between targets and one blank
  on each side of `=`. With the extension off the nodes do not exist, so `format-oracle` is unchanged.
- `crates\lsp\`: hover and signature help show a FUNCTION's results with their names.

### 9. Tests

- **A verification family** (the next free number): programs with the extension on, judged by reviewed
  outputs in `tests\verification\diverged\`.
- **`tests\frontend\`**: one program for each error, and one for each form with the extension off.
- **`crates\driver\tests\it\`**: `--list-extensions`, a program in the edition `next`, and a FUNCTION with
  several results called across a module's `IMPORT`.

## Risks / Trade-offs

- **Every program written for `next` that uses `GOSUB` stops compiling.** → Task 3.7 changes the
  documentation's and the tests' programs. Nothing else is designed for it (`AGENTS.md` working rule 20).
- **A FUNCTION can give its result in two ways**, by `RETURN` and by its name or its results' names. → The
  user kept both (`studies\64` §1 points 8 and 10). A lint for a FUNCTION that mixes them can come later.
- **Every program that uses the header's `AS type` stops compiling**, with or without `next`. → The error
  names `RETURNS`, and task 3.8 changes this repo's files. The user's reason: the form is a week old and no
  one else uses it yet.

## Open Questions

None. The user decided the bare list of targets on 2026-12-14 (`studies\64` §1 point 12). That its first
target is a variable or a member is a detail of building it (decision 6), which the user has seen.
