# Proposal: compound-assign

## Why

A line that adds to a variable names the variable twice. In Civil War Strategy, 246 lines have this shape, and
many have a long target: `event_text_count(row) = event_text_count(row) + 1` (`studies\63` §3 row 2, measured
on 2026-12-12). The reader has to compare the two sides to see that they are the same place. The study ranks
this second among new features: front end only, and no new idea for a reader who knows another language. The
user asked for this change on 2026-12-13.

## What Changes

- A new language extension, `OPASSIGN` (design decision 5). Where it is on:
  - `target += value`, `target -= value` and `target *= value` are statements. Each does what
    `target = target + (value)` does, with `-` or `*` in place of `+`: the same types, conversions and
    run-time errors.
  - The target is any place a plain assignment can store into: a variable, an array element, a record's
    member, an item of a list or a map. `+=` on a string joins text.
  - The target's indexes and keys are evaluated once. `a(NextSlot%) += 1` calls `NextSlot%` once.
  - The two characters stand together: `+=`, not `+ =`.
- What is refused, each with a compile error that says why:
  - a FUNCTION's own name as the target, inside that FUNCTION (`total += 1`). On the right of `=` the name is
    a call of the FUNCTION, so the long form would call it again;
  - a target that a plain assignment refuses (a `CONST`, a whole array).
- `OPASSIGN` joins the group `QB64RUST`, so the edition `next` turns it on. It is not breaking: every form it
  adds was a compile error before. A program with no `$EXTENSIONS` line and no `edition` key compiles as
  before, to the same C++.
- The formatter lays out the new statements with one blank on each side of the operator.

Not in this change:

- Other operators: `/=`, `\=`, `^=`, `MOD=` and the logical ones. FreeBASIC has them all (its manual,
  `KeyPgOpCombine*.wakka`). The game's 246 lines are counted for `+`, `-` and `*` only.
- `x++` and `x--`.
- A compound form of `MID$(…) =` and of the built-in statements that are written as assignments (`TIME$ =`).
- A rewrite of the formatter that turns `x = x + 1` into `x += 1`. A program is moved over by hand; Civil War
  Strategy's own move is the game's decision, in its repo.

## Capabilities

### New Capabilities

- `language/compound-assignment`: the statements `+=`, `-=` and `*=`, what they store, how often the target
  is evaluated, and what is refused.

### Modified Capabilities

- `compiler/extensions`: the feature `OPASSIGN`, in the group `QB64RUST`, with no underscore spelling.

## Impact

- `crates\base\src\extensions.rs` (the feature); `crates\syntax\src\parser\assign.rs` (`assign_stmt`) and
  the statement dispatch in `parser\mod.rs`; `crates\syntax\src\ast.rs` (an accessor for the operator);
  `crates\sema\src\check\mod.rs` (`assign`, `assign_place`); `crates\format\` (layout).
- No new IR statement: a compound assignment becomes an `Op::Assign` whose value reads the same place. Where
  an index must be kept, it is stored in a hidden local first.
- `tests\verification\`: a new family with reviewed outputs in `diverged\`, each beside a twin in plain QB64
  that `qb64pe.exe` records. `tests\frontend\`: a program for each refusal.
- The reference: a new chapter `compound-assignment.md`, the entries `let.md` and `meta-extensions.md`, and
  the chapters `extensions.md` and `editions.md`.
- `CHANGELOG.md` names what `next` gained, as spec `compiler/editions` asks.
