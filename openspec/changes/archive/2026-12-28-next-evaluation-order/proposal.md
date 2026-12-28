# Proposal: next-evaluation-order

## Why

In the edition `next`, the order in which a statement's parts are evaluated still follows QB64pe's C++. `a(F) = G` calls
`F` first, and `a(F).n = G` calls `G` first. `t + Change` reads the string `t` after `Change` has run, though a number is
read before. `SELECT CASE` reads its variable again at each `CASE`, and rounds `CASE 1.6` to 2. Each can give a wrong
result without an error.

The user ruled on these on 2026-12-18 (Q6, Q21, Q23, Q24 and Q34 of `studies\67` §7) and approved building them on
2026-12-27. They come before the language features of `studies\48` §5.

## What Changes

All of it holds in the edition `next` only. **BREAKING** there, for a program that relies on today's order.

- **Each part of a statement is evaluated once, from left to right, and the store comes last.**

  ```basic
  a(F).n = G          ' F, then G. Today G, then F
  r(F) = MakeRec(G)   ' F, then G and MakeRec. Today F comes last
  PRINT t + Change    ' t as it was before Change ran. Today as Change left it
  Show(t, Change)     ' the same, also for a record, an array, a list and a map
  ```

- `SWAP` of two whole records finds the first one first. `FIELD #1, width AS e(F)` evaluates the width before `F`. Today
  both are the other way round.
- `a(F), x = Two(G)`, a call with several results, evaluates the indexes of its targets before the call.
- **`SELECT CASE` evaluates its selector once**, also when it is a variable, and in `SELECT EVERYCASE`. In a recursive
  procedure each call has its own.
- **A `CASE` compares as `=`, `<` and `>` do.** With an `INTEGER` of 2, `CASE 1.6` does not match, and `CASE IS > 1.6` does.
- A `BYREF` argument still passes the variable itself.

`r(F) = b(G)` of two records (Q34) already evaluates each index once where `TRYCATCH` is on, as it is in `next` by default.
This change makes that hold in `next` with `TRYCATCH` off too.

Not in this change: how numbers compute and compare (`studies\69`), and fixed and resizable arrays (Q35).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language/evaluation-order`: the order of the edition `next`; today's requirements hold for the edition `qb64pe`.
- `language/control-flow`: the selector and the comparisons of `SELECT CASE` in `next`.
- `language/procedures`: when an argument's copy is made, and the targets of a call with several results.
- `language/arrays-and-types`: the indexes of a whole record's assignment.

## Impact

- **Compiler:** `crates\codegen-cpp` (`order.rs`, `stmt.rs`, `value.rs`, `collections.rs`), `crates\sema` (`check\blocks.rs`,
  `check\results.rs`), `crates\ir` (a setting, and the lowering of `SELECT CASE`).
- **Runtime:** none in libqb. One helper that copies an array, in a header that only programs which need it get.
- **Programs:** one of the edition `qb64pe` keeps its C++ to the byte. In `next`, a statement whose order cannot be seen
  keeps its C++ too. `SELECT CASE` on a variable gets a copy of it.
- **Documents:** the reference's chapters and pages on the order, `SELECT CASE`, `SWAP` and `FIELD`; eight rules of the
  specification; `CHANGELOG.md`.
