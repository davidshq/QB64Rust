# Design

## Context

See `proposal.md` for the reasons. What the code does today, read on 2026-12-13:

- `crates\syntax\src\lexer.rs` makes `+`, `-`, `*` and `=` four tokens of one character each (`Plus`, `Minus`,
  `Star`, `Eq`). It knows nothing of extensions: `tokenize` takes only the bytes.
- `crates\syntax\src\parser\assign.rs`, `assign_stmt`, reads `[LET] target = expression` in three shapes: a
  plain name before `=`, a name with indexes (`indexed_target`), and a name with members or items
  (`dotted_target`). The last two end in `p.expect(Eq, …)`.
- A statement that starts with a name and is not an assignment is read as a call of a SUB without `CALL`.
  `n += 1` gets there today and fails, because no expression starts with `=`.
- `crates\sema\src\check\mod.rs`: `assign` checks an `AssignStmt`, `assign_place` stores a checked value into
  a `Place`, and `assigned` converts the value to the target's type. The IR's `Op::Assign { place, value }`
  (`crates\ir\src\lib.rs`) holds the place and the value.
- Inside a FUNCTION, its own name on the left of `=` is the result, and on the right it is a call.
- An extension is a `Feature` in `crates\base\src\extensions.rs`. The parser asks `p.extensions.is_on(…)`.
- FreeBASIC has these operators and more (its manual in `..\FreeBASIC\doc\manual\cache`, read only:
  `KeyPgOpCombineAdd.wakka` and the other `KeyPgOpCombine*` pages).

## Goals / Non-Goals

**Goals:**

- No new IR statement, and no change to the C++ of a program that does not use the feature.
- A file with the extension off is read and compiled exactly as before.
- The same types, conversions and errors as the long form, so that a reader learns nothing new but the
  spelling.

**Non-Goals:**

- A faster program. The C++ compiler already makes the same code of `x = x + 1`.
- A value of the statement: `y = (x += 1)` stays an error.

## Decisions

Decisions 1, 2, 4 and 5 are choices the user has not made. Each gives the panel's view and a recommendation,
and task 1.1 puts them to the user before any code. The specs are written to the recommendations.

### 1. Which operators

`+=`, `-=` and `*=`, the three `studies\63` counted.

- *Why:* 246 lines of the game have these. They mean the same in every language that has them.
- *Alternative:* add `/=` and `\=` now. They cost a few lines more. `/=` on an integer target divides as a
  fraction and then rounds, which is what `n = n / 2` does, but it surprises a reader from C. Left for a later
  change, and named in `docs\todo\someday\language.md` (task 4.1).

Panel: the pragmatic engineer takes the three. The QB64 engineer would add `\=` and `/=` for evenness. The
test engineer notes that each operator multiplies the programs of the family. Recommendation: the three.

### 2. The meaning is the long form's

`t op= v` stores what `t = t op (v)` stores. The operation is checked by the same code as a written `+`, `-`
or `*`, and the store by the same code as a written `=`. A `_BIT` target, a fixed-length string, an unsigned
type and an `_OFFSET` each behave as they do in the long form.

- *Why:* one rule, and every existing test of assignment covers the store.
- *Alternative:* compute in the target's type, as C does for small integers. Rejected: it gives another
  result than the long form for `k *= 1.5` with an `INTEGER` k.

Panel: all for the long form's meaning. Recommendation: as written.

### 3. The syntax tree

No new token. In `assign_stmt` (`crates\syntax\src\parser\assign.rs`), where `=` is expected and the feature
is on, `Plus`, `Minus` or `Star` followed by an `Eq` that starts at the next byte is taken as the operator.
Both tokens stay in the `AssignStmt`, so the tree keeps every byte. `AssignStmt::op()` in
`crates\syntax\src\ast.rs` gives the operator's token, or none for a plain assignment.

The statement dispatch in `parser\mod.rs` sends a line to `assign_stmt` when a plain name is followed by `=`.
It gains the case of a plain name followed by one of the three tokens and an adjacent `Eq`. A target with
indexes or members already reaches `assign_stmt` or the SUB call by looking past its parentheses; task 2.1
finds each such place and adds the case there.

*Why no ambiguity:* no expression starts with `=`, so a name followed by `+=` was never a call.

*Why the lexer stays as it is:* a new token `+=` would be made in every file, also with the extension off,
and would change the errors of old programs.

With the feature off nothing new is read, so the old errors come out unchanged.

### 4. The target is evaluated once, before the value

`assign` (`crates\sema\src\check\mod.rs`) resolves the target to a `Place` once, and builds the value as the
operation on a read of that place and the checked right side.

- A place with no index, or whose indexes and keys are all constants, is used twice as it is.
- Any other index or key, a plain variable too, is stored first in a hidden local of the procedure, and the
  place is built on that local. A plain variable is no exception because the value can change it:
  `a(i) += Bump%(i)`, where `Bump%` changes its parameter, or a FUNCTION that changes a `SHARED i`. The
  C++ compiler removes the local where nothing changes the variable. A new function `pinned_place` in
  `check\mod.rs` does this. `SWAP` already handles a place read and written in one statement
  (`StmtRule::Swap` in `crates\ir\src\lib.rs`); task 2.2 reads how, and uses the same means if it fits.
- The indexes come before the value, left to right.

- *Why once:* `a(NextSlot%) += 1` reads as one use of the index. Twice would call the FUNCTION twice and
  store into another element than was read.
- *Alternative:* expand to the long form as text, with the index twice. Simpler, and wrong in the case above.

Panel: the Rust engineer and the compiler engineer ask for once. The test engineer asks for the scenarios
of "The target of a compound assignment is evaluated once". Recommendation: once.

### 5. The feature's name

`OPASSIGN`: an operator and an assignment. A released name never changes (spec `compiler/extensions`). Others
considered: `COMPOUND` (says little alone), `PLUSEQUALS` (names one of three). The panel has no strong view.
Recommendation: `OPASSIGN`.

`Feature::OpAssign` goes in `FEATURES` of `crates\base\src\extensions.rs` with `adds_words` false, in the
group `QB64RUST`. It reserves no word, so it has no underscore spelling. The edition `next` turns the group
on. Joining `next` needs a `DECISIONS.md` row and a `CHANGELOG.md` entry (spec `compiler/editions`, "What may
join the next edition").

### 6. A FUNCTION's own name

`assign` refuses a compound assignment whose target resolves to the result of the FUNCTION being checked.
The message says to add to a local variable and assign it to the name.

*Why:* the long form `Total& = Total& + 1` calls `Total&` on the right. Giving `Total& += 1` the meaning
"add to the result" would break the rule of decision 2, and giving it the long form's meaning would be a
recursion nobody wants.

### 7. The formatter

`crates\format\src\stmt\`: the assignment's layout puts one blank before the operator and one after the `=`,
and nothing between the two characters. With the extension off no statement has an operator, so
`format-oracle` is unchanged.

### 8. Tests

- **A verification family** (the next free number): programs with the extension on, judged by reviewed
  outputs in `tests\verification\diverged\`, each beside a twin written in the long form that `qb64pe.exe`
  records. The pair shows the same output.
- **`tests\frontend\`**: one program for each refusal, one for `n + = 1`, and one with the extension off.
- **`crates\driver\tests\it\`**: `--list-extensions`, and a program in the edition `next`.

## Risks / Trade-offs

- **A place read and written with a pinned index is a new shape for `sema`.** → The scenarios of "The target
  of a compound assignment is evaluated once", and a program in the family for each kind of target (array,
  member array, list, map).
- **A reader may expect `/=`.** → The error for `n /= 2` is today's syntax error. The someday row keeps the
  request.

## Migration Plan

Nothing to move: the forms are new. Civil War Strategy turns the feature on in its own `qb64rust.toml` when
it chooses to.
