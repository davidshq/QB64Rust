# Design: next-evaluation-order

## Context

Why, and what a program sees: `proposal.md` and the specs.

**Whose decisions these are.** The user ruled on 2026-12-18 that in `next` each part of a statement is evaluated once, from
left to right, with the store last, that an assignment evaluates its target's indexes and then the value, and that a `BYREF`
argument still passes the variable (Q6, Q21, Q24, Q34). On the same day the user ruled that `SELECT CASE` compares as `=`,
`<` and `>` do (Q23). On 2026-12-27 the user approved building both. The rest is Claude's, in particular where the rule is
applied to forms the questions did not name: `SWAP`, `FIELD`, a call with several results (D5), `SELECT EVERYCASE` and
recursion (D6).

What the compiler does today in `next`, measured on 2026-12-27 with `F` and `G` printing their arguments:

| Statement | Today | Ruled |
|---|---|---|
| `r(F).n = G`, a number | `G`, `F` | `F`, `G` |
| `r(F) = MakeRec(G)` | `G`, `F` | `F`, `G` |
| `r(F) = b(G)`, whole records | `F`, `G`, each once | the same |
| `SWAP u(F), u(G)`, whole records | `G`, `F` | `F`, `G` |
| `FIELD #1, F AS e(G)` | `G`, `F` | `F`, `G` |
| `a(F), x = Two(G)` | `G`, `F` | `F`, `G` |
| `t + Change`, `t = Change`, `LEFT$(t, Change)`, `Show(t, Change)` | `t` as changed | `t` as it was |
| `Show(q, Change)`: a record, an array, a list | `q` as changed | `q` as it was |
| `SELECT CASE v`, `SELECT EVERYCASE v` | `v` read at each test | read once |
| `SELECT CASE n * 10`, with a recursive call in a `CASE` | the inner call's value | its own value |
| `CASE 1.6` with an `INTEGER` of 2 | matches | does not match |

How the code gets there:

- **`crates\codegen-cpp\src\order.rs` fixes the order already.** It gives each part of a C++ call or operator a class (changes
  state, may raise, reads), and holds a part in a temporary when it conflicts with a later one. A held string is its `qbs*`,
  not a copy, so a later change shows.
- **A number stored through a member** is evaluated first in `Emitter::store_through_member` (`stmt.rs`); a string comes
  after the indexes there. `Emitter::store_result` makes the call before it finds the place.
- **A whole record's copy** holds the indexes once where the statement stores nothing after an error (`Emitter::copy_whole`,
  `guard`). `TRYCATCH` brought that, so Q34 is built in `next` but for a file with `TRYCATCH` off.
- **An argument's copy** is made by the procedure's first statements (`Checker::push_param`, `copy_params` and
  `clone_array_params` in `crates\sema\src\check\proc.rs`), after all arguments are evaluated.
- **`SELECT CASE`** copies a selector that is no plain variable into one hidden variable per `SELECT` statement, a `STATIC`
  one in a procedure (`Lowerer::select`, `crates\ir\src\lower.rs`). `Checker::case_value` (`check\blocks.rs`) rounds the items.

## Goals / Non-Goals

**Goals:**

- One rule for every statement of `next`.
- A program of the edition `qb64pe` keeps its C++ to the byte. So does a statement of `next` in which no other order could
  be seen, but for `SELECT CASE` on a variable.

**Non-Goals:**

- How numbers compute and compare (`studies\69`). A `CASE` follows `=` as it is today, and will follow it when it changes.
- An array that is resized while one of its elements is passed `BYREF` (Q35).
- The order in which `READ` and `INPUT` find their targets. Each target is a step of its own already.

## Decisions

### D1. One setting, `source_order`

`sema::Settings` and `ir::Settings` get `source_order: bool`, set from `Strict::next_forms`, as `errors_end` is set from
`no_old_forms`. `order::Ctx` and `Emitter` read it. No fix and no extension carries it, so nothing turns it off in `next`.

*Instead of* an extension: the order is the language's, not a form that a file asks for, and a program whose files differ in
it would be hard to read.

### D2. A string that is held is copied

In `Emitter::hold_parts`, with `source_order`, a string part is held as a copy (`qbs_set(qbs_new(0,1),…)`, as for an item of a
list today) when a later part calls a procedure and the part may give the variable's own string. That is a load, and also what libqb's
functions may pass on unchanged: `LEFT$` of the whole string, `UCASE$("")`, `t + ""` (`in_place`, `refs.rs`). The call of a
procedure and a literal are temporaries already.

Only a procedure can change a BASIC variable, so `t + INKEY$` copies nothing. This covers operators, comparisons, built-in
functions and built-in statements at once, since all of them go through `hold`.

### D3. An argument's copy is made early only when a later argument calls a procedure

In `order::arg_parts`, an argument for a parameter that is copied on entry (`Proc::copied`) counts as reading, not as a
constant. When it conflicts with a later argument, the caller makes a copy and passes that:

- a string as in D2, a list or a map as `Emitter::coll_temp` does;
- a record as `Emitter::item_arg` does without its store back: a block of its own, freed after the call;
- an array by a new helper that copies the descriptor and the elements, freed after the call. It stands in
  `crates\codegen-cpp\src\array_copy_rt.h`, which only a program that needs it gets (`AGENTS.md` working rule 22). A member
  array of an item has such a copy already (`item_array_arg`).

The procedure then copies once more on entry. *Instead of* moving the copy into the caller for every call: that would change
the C++ of every call, and a procedure's address is also taken by events. The second copy costs only where a later argument
calls a FUNCTION.

The copies are freed after the call, also when a later argument raised an error. 6,000 calls with nine copies each, half of
them with such an error, peaked at 19 MB, and 600 calls at 18 MB (2026-12-27).

A `BYREF` argument, and a parameter of a procedure whose file has `PARAMS` off, stay as they are.

### D4. A store evaluates its indexes, then the value, then finds the place

With `source_order`, `store_through_member` and `store_result` work as `store_item` does today, when the order can be seen
(`order::conflict` of the place and the value):

1. the indexes and keys go into temporaries, outermost first;
2. the place is looked for, so that a missing element raises error 9 and the value is not evaluated;
3. the value is evaluated;
4. the place is found again from the temporaries, and the value is stored unless an error is pending.

Step 4 finds the place again because the value may have resized the array. The store into a plain element, `a(F) = G`, keeps
its position in `tmp_long` today and does not check it again. It gets step 4 too when the value calls a procedure, so that
`a(5) = Shrink` cannot write outside the array.

`copy_whole` takes its branch for `guard` with `source_order` as well, which completes Q34.

### D5. `SWAP`, `FIELD` and several targets

- `StmtRule::Swap` in `builtin_stmt_parts` gives the first record first. The call keeps its argument order, since the parts
  are held.
- `field_group` puts the width before the place.
- **`a(F), x = Two(G)`:** `crates\sema\src\check\results.rs` pins the indexes of all targets into hidden variables before the
  call, with `Checker::pinned_place`, as `+=` does. The call becomes a `StmtKind::AssignPinned`. So `i, a(i) = DivMod(17, 5)`
  stores into the element that `i` named before the statement. Go says the same: the "operands of index expressions" on the left are evaluated
  before the assignments are carried out (its specification, "Assignment statements"). Python would use the new `i`, since it
  assigns target by target (its reference, "Assignment statements"; from memory).
- An operation on a list whose value calls a procedure finds the list after the value (`coll_op_value`). With `source_order`
  the keys that lead to the list are held first. That the list is there is checked after the value.
- Forms found while reading the arms of `order.rs`, each built: the block, the offset and the value of `_MEMGET`, `_MEMPUT` and
  `_MEMFILL`; the parts of `_ARRAYCOPY` and of `r(F).v() = q(G).v()`; `REDIM r(F).v(G)`, whose place comes before its
  bounds; the string keys of items; and a list stored in a map's item, `m[F] = list`.

### D6. `SELECT CASE`

- **The selector is copied where something can change it between two tests.** `Checker::select_header` returns `copied` for a
  plain variable too. `Lowerer::unchanged` then leaves the copy out for a variable when no `CASE` item calls a procedure, the
  program sets no event handler, and it is no `SELECT EVERYCASE`, whose bodies can change the variable.
  Measured on 2026-12-27, the least of 5 to 7 runs, in nanoseconds for one `SELECT CASE` with three items in a SUB:

  | Selector | Before | Always copied | As built |
  |---|---|---|---|
  | `INTEGER` | 13.6 | 14.4 | 15.4 (before: 15.8 in that run) |
  | 10 characters | 44.5 | 49.1 | 49.9 (48.2) |
  | 10,000 characters, items differ at once | 45.7 | 160.9 | 48.0 (47.0) |
  | 10,000 characters, items differ in the last | 974.7 | 1,123.7 | 1,032.3 (1,127.0) |
- **The copy belongs to the call.** With `source_order`, `Lowerer::select` makes it `Storage::Local` in a procedure, not
  `Static`. In the main module it stays `Global`. A string in it is freed with the procedure's other variables.
- **A `CASE` is an `IF`.** `case_value` takes the type that `=` computes in for the two operands, from the function the operators
  use (`check\ops.rs`, `op_typing`), and converts the item to it. `Make::compare` converts the selector to the item's type
  already. The rounding, and the conversion to a float selector's type, are for the edition `qb64pe` only.

### D7. The tests

The order belongs to the edition and not to an extension, and the verification suite builds without an edition. So the
programs are CLI tests in a new file, `crates\driver\tests\it\source_order.rs`, each built in `next` and compared with a
reviewed output. They run on Linux too, where `g++` shows an order that was left to C++.

One of them is a table: each kind of part (number, `STRING`, `STRING * n`, record, array, list, map, shared record) by each place
it can stand in (operator, comparison, built-in, argument). Another compares `CASE` with `IF`: each item form against
each pair of numeric types, where the two must agree.

### D8. The panel

Role-played by Claude, on this design.

- **Pragmatic engineer:** for it. Most of the machinery exists, and D2 fixes many forms in one place.
- **QB64 engineer:** for it, since `qb64pe` does not change. Say in the changelog that `SELECT EVERYCASE` reads once: a body
  that changes the variable to reach a later `CASE` stops working.
- **Compiler engineer:** the risk is a form nobody listed. The groups in `order.rs` have no wildcard arm, so read each arm
  once against the rule (task 1.2).
- **Rust engineer:** keep the test for `source_order` in `order.rs` and the four writers. Do not spread it.
- **Test engineer:** run the table on Linux before anything else is believed. `CASE` against `IF` needs no expected values.
- **Teacher of beginners** (added because the rule is meant for them): "left to right, then store" is one sentence. Good.
- **Game programmer** (added because of the copies): measure `SELECT CASE` on a string in a loop.

## Risks / Trade-offs

- [`SELECT CASE` on a long string copies it] → Only where something can change the variable (D6).
- [`s = s + F(i)` copies `s` once more] → Accepted. Building a string of 100,000 characters one at a time took 5.2 to 5.6
  microseconds for each append, 2.8 to 2.9 before; at 100 characters 0.17, 0.09 to 0.13 before (2026-12-27). The copy could
  be left out for a local variable that no later part passes `BYREF`, since nothing else reaches it.
- [A form keeps the old order unseen] → The table of D7, and the reading of each arm.
- [A copy made for an argument leaks when a later argument raises an error] → It is freed after the call, which is written
  also when an error is pending. A test with `--sanitize address` checks it.
- [The guide's programs rely on the old order] → The tests build and run them in `next`, and task 4.2 compares their C++.
  No game's settings name an edition, so the games stay in `qb64pe`.
