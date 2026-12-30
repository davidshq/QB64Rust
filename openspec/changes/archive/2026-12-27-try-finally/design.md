# Design: try-finally

## Context

Why, and what a program sees: `proposal.md` and the specs. The block itself: the archived change `try-catch`, whose design
decisions are named `try-catch` D1 to D10 here.

**Whose decisions these are.** The user decided on 2026-12-26 that the block gets `FINALLY`, that it runs "at the block's
end, when `RETURN`, `EXIT` or `GOTO` leaves it, and when an error goes on to a block around", and that `next` no longer asks
"Continue?" (`DECISIONS.md`). On 2026-12-27 the user decided that in `next` the part also runs for an error that nothing
takes. The rules in `studies\77` §3 that go further, and everything below, are Claude's.

What the code does today, read on 2026-12-27:

- **An error rises by staying pending.** The test at the end of each statement of a `TRY` part jumps to the `CATCH` part.
  In a procedure's other statements it jumps to `exit_subfunc` while the flag `qbr_try_open` says that a caller runs a `TRY`
  part (`Emitter::try_test_at`, `crates\codegen-cpp\src\tries.rs`).
- **While an error is pending, statements do nothing** (`try-catch` D6). So a `FINALLY` part cannot run with the error still
  pending.
- **The lowering knows every way out.** `Lowerer::jump_out` (`crates\ir\src\lower.rs`) writes the operations of a jump that
  leaves parts, and `label_parts` says how many parts stand around each label. `Op::Exit` is the way out of a procedure.
- **Each run of a body has one C++ object**, `qbr_try_frame` (`try_rt.h`), so a recursive SUB keeps its state apart.
- **The question** is asked in `fix_error()` (`libqb\internal\c\libqb\src\error_handle.cpp`), through
  `unhandled_error_alert`. libqb does not know the program's edition.

## Goals / Non-Goals

**Goals:**

- One copy of the `FINALLY` part in the C++, so that a breakpoint, a coverage count, a label and a `STATIC` in it are one.
- A block without `FINALLY` keeps its C++ to the byte.

**Non-Goals:**

- Running `FINALLY` for an error that nothing takes in the edition `qb64pe` (D3).
- A lint for an empty `CATCH`. `studies\77` §7 recommends it, and the user has not ruled on it.
- `defer`, as Go has it.

## Decisions

### D1. `FINALLY` belongs to `TRYCATCH`

It is a plain, reserved word of the same extension, `_FINALLY` with the underscore spelling. The words of
`Feature::TryCatch` are read by `Parser::nth_is_try_word` (`crates\syntax\src\parser\mod.rs`), which knows `FINALLY` already,
for its error.

*Instead of* an extension of its own: nobody wants `CATCH` without it, and a file would have to name both.

### D2. One copy of the part, and a number that says where to go on

`Lowerer::try_block` gives a block with a `FINALLY` part one more label, `Lfinally`, and a list of its ways out. Each way out
gets a number. A jump that leaves the block sets the number in the frame and jumps to `Lfinally`. At the end of the part, a
C++ `switch` on the number goes to the target. Number 0 goes on after `END TRY`.

```text
        the TRY part, the CATCH part      a way out is: TryEnd; TryState(as around); Leave(slot, n); Jump(Lfinally)
Lfinally:
        the FINALLY part                  `catch` as around the block
        FinallyEnd(slot, targets)         switch: 0 → Lend, 1 → …, or the error that waits goes on
Lend:
```

- `Op::Leave`, `Op::Finally` (the start of the part) and `Op::FinallyEnd` are new in `crates\ir\src\lib.rs`. `Op::Leave`
  sets the number and makes the jump itself. `validate.rs` checks that each number has a target in the same body.
- The C++ of the part's operations stands in `crates\codegen-cpp\src\finally_rt.h`, which only a program with a `FINALLY` part gets.
- **A jump that leaves several blocks** goes through each `FINALLY` part, the innermost first. The target of an inner way out
  is a small label where `jump_out` is written again for the block around it.
- `slot` is how deep the block stands in other blocks with a `FINALLY` part. The numbers live in `qbr_try_frame`, which gets
  a second size for them, so a recursive SUB keeps each call's own.
- `RETURN value` stores its results first and then leaves, so the part cannot change them through the variables they came
  from.

*Instead of* a copy of the part at each way out: a block with five `RETURN`s would hold it six times, nested blocks multiply
that, and a label or a `STATIC` in it cannot be copied. *Instead of* a C++ destructor or lambda: the part has jumps and
error tests of its own, and `try-catch` D3 keeps C++ exceptions out.

### D3. Who is waiting for an error: nobody, a `FINALLY` part or a `CATCH`

`qbr_try_open` is a flag today: a caller runs a `TRY` part or not. It becomes one of three values, and a `CATCH`
holds over a `FINALLY` where parts stand inside each other. The flag's old value 1 keeps its meaning, so that a block
without `FINALLY` keeps its C++:

| Value | What is open around the statement | An error |
|---|---|---|
| 0 | Nothing | is handled where it was raised, as today |
| 1 | A `TRY` part whose block has a `CATCH` | goes through the `FINALLY` parts on the way to that `CATCH` |
| 2 | Only `FINALLY` parts to come. Set in the edition `next` only | goes through them and is then reported |

The test at the end of a statement keeps its form, `if(qbr_try_open&&…)`. In a part of a block with `FINALLY` it jumps to
`Lfinally`, elsewhere in a procedure to `exit_subfunc`, and in a `TRY` part with a `CATCH` to that `CATCH`, always. So
`ir::Stmt::catch` becomes an enum: always there, or only when someone waits. `Op::TryState` carries the value in place of its
`protected`.

**At the end of a `FINALLY` part with an error**, `Op::FinallyEnd` looks at the value around the block. With 1 or 2 the error goes
on. With 0 it has passed the last part, and the program reports it and ends: `fix_error()` is called with the number, line and
message that were kept (D4). In `next` it does not come back (D7).

**Why `next` runs the part for an error that nothing takes** (user, 2026-12-27). "It runs whether or not something went wrong"
is one rule. Otherwise a SUB would clean up or not depending on whether some caller has a `CATCH`. Python and Go do the same:
Python saves the exception and runs `finally`, and Go runs deferred functions also "because the corresponding goroutine is
panicking". C# leaves it open: whether the block runs "depends on whether the operating system chooses to trigger an exception
unwind operation". (Python's reference §8.4.4, Go's specification "Defer statements", Microsoft's page on C#'s exception
statements, read 2026-12-27.)

**Why the edition `qb64pe` does not.** There an `ON ERROR` handler, or "yes" to "Continue?", may go on inside the `TRY` part, and
the part would have run too early. The value 2 is never set there.

An event's SUB starts with the value 0, as today (`events.rs`), so its error runs its own `FINALLY` parts and not those of the
code it interrupted.

### D4. The error that waits

At `Lfinally` with an error, the frame takes the error's number, line, included line, file and `ERL`, and its message when it
has one. It then clears the pending error, and the part runs as normal code. `Op::FinallyEnd` raises it again:
`new_error` and `qbevent` are set, the kept line is put back, and `qbr_try_lined` stays set so that no later test changes it.
It goes to the outer `Lfinally` or `CATCH` of the body, or to `exit_subfunc`.

- The message is a copy on the heap, made only when the error has a text of its own. Two functions in
  `qb64rust-error-message.cpp` keep it and put it back. The frame's destructor frees it when the part does not end, as when it
  raises an error of its own.
- `ERR` in the part is what it was before the block, since the part does not handle the error. A program that wants the
  number writes a `CATCH`.
- An error raised in the part goes on as from any statement there, and the one that waited is dropped, as in C# and Java.
  Python keeps the first as the "context" of the second. BASIC's `ERR` has room for one. (C# and Java from memory.)
- **The call stack.** In a call-trace build the report reads the live frames (`qbr_ct_hook`, `call_trace_rt.h`), and by then
  the procedures have been left. So `qbr_try_line`, which runs in the statement that raised the error, keeps the stack's text
  when the value of D3 is 2. The hook then gives the kept text. With 1 nothing is kept, since a `CATCH` shows no stack.

### D5. Below `$CHECKING:OFF`

An error may still be pending at a way out. `Op::TryEnd` stands there already and sends it to the `CATCH`. In a block without
`CATCH` it sends the error to `Lfinally` if the value of D3 is 1 or 2, so always in `next`. With 0 it handles the error on the
spot, as `Op::TryStart` does for one from before the block. So the part never starts with an error pending.

### D6. What may not leave the part

`RETURN`, `EXIT`, `_CONTINUE` and `GOTO` out of a `FINALLY` part are compile errors (`crates\sema\src\check\flow.rs`, beside the
rule on jumps into a part). A jump there would drop the error that waits, without a word. Visual Basic .NET forbids it, and
Python warns of it (its reference §8.4.4 names PEP 765). `RUN`, `END` and `SYSTEM` stay, since they end the program.

`RESUME` in any part of such a block is a compile error too. It leaves the handler by returning from `QBMAIN`, past every
label of this design. `next` has no `RESUME`, so only a program of the edition `qb64pe` with `TRYCATCH` on can meet it.

### D7. No question in `next`

`crates\ir`'s `Program` gets a flag from `Strict::no_old_forms`, the edition's setting that also removes `RESUME`. The code
generator reads it for the value 2 of D3. It also writes one line into the program that sets `qb64rust_errors_end` in libqb
before `QBMAIN` starts, the way `call_trace_rt.h` registers its hook. The variable stands in `qb64rust-error-message.cpp` (`AGENTS.md` working rule 22).

In `fix_error()`, where it is set:

- the message box has "OK" only (`fatal_error_alert`), and `Continue?` is left out of its text;
- `QB64PE_NOPROMPT=continue` ends the program, as `=y` does;
- the error's text is followed by ` (error 9)`, also on stderr. The box's title keeps its form, `Unhandled Error #9 - game`.

*Instead of* a compile-time macro: libqb's objects are shared by every program (`DECISIONS.md` 2026-12-12), so one build of
`error_handle.cpp` serves both editions.

### D8. The front end and the tools

- **Syntax:** `FinallyPart` in `crates\syntax\src\kind.rs`, read in `parser\blocks.rs`. The error that says there is no
  `FINALLY` goes (`parser\mod.rs`).
- **Sema:** `StmtKind::Try` gets `finally: Option<Vec<Stmt>>` and its line, and `catch` becomes an `Option`
  (`crates\sema\src\lib.rs`, `check\blocks.rs`).
- **The test for `NOTHING`** (`check\tested.rs`): the `FINALLY` part starts knowing only what held before the block and was
  not assigned in it, as the `CATCH` part does. After `END TRY`, what the part assigned is applied too.
- **Lints** (`lints.rs`): the part follows every way out, so a statement after a `RETURN` in the `TRY` part is still
  unreachable, and the `FINALLY` part is not.
- **Formatter, language server, VS Code:** `FINALLY` is treated as `CATCH` is. Enter after `TRY` still adds `CATCH` and
  `END TRY`, the common block.

### D9. The panel

Role-played by Claude, on this design.

- **Pragmatic engineer:** for it. D2 adds one mechanism, and a block without `FINALLY` does not see it.
- **QB64 engineer:** for it. The edition `qb64pe` keeps its question and its messages.
- **Compiler engineer:** the risk is D2's chain through nested blocks. Test every way out against every depth of two.
- **Rust engineer:** `catch` as an `Option` with a mark is easy to misread. Make it an enum, and let `validate.rs` refuse a
  `Leave` outside a block.
- **Test engineer:** a table of ways out (end, `RETURN`, `EXIT SUB`, `EXIT FOR`, `EXIT CASE`, `_CONTINUE`, `GOTO`, an error)
  by place (`TRY` part, `CATCH` part, nested) is one program with a reviewed output.
- **Teacher of beginners** (added because rule 3 of Kemeny and Kurtz decides much here): for D3. "It runs whether or not
  something went wrong" is one sentence. The page names `END` as the exception.
- **Newcomer from Python** (added because the word comes from there): for D3, which is what they expect.

## Risks / Trade-offs

- [The part hangs, or asks the user something, before the report is shown] → Accepted, as in Python and Go. The report
  follows as soon as the part ends.
- [The part fails too, and the report names its error and not the first one] → Accepted for now (D4). The reference says to keep
  the part to simple clean-up.
- [The part's own `END` hides an error that nothing took] → The spec says so. A compile error could not find an `END` in a SUB
  that the part calls.
- [The two editions differ where `TRYCATCH` is on] → The reference's page says so.
- [A way out is forgotten, and a `FINALLY` part is skipped in silence] → All of them go through `jump_out` and `Op::Exit`.
  The table of D9 tests each.
- [The part runs with an error pending and does nothing] → D5, and a test with a part below `$CHECKING:OFF`.
- [A changed `error_handle.cpp` rebuilds libqb and empties the pass cache's use at the next merge] → Accepted. The libqb
  change is one task, done once.
- [Recorded outputs of `next` programs hold the old text of the report] → Task 2.3 finds and reviews them.
- [A program of `next` uses `finally` as a name] → None was found in this repo's tests or the five game repos on 2026-12-27.
  The error names `_TRYCATCH`.

## Migration Plan

`CHANGELOG.md` lists both breaking changes under the next version. `trycatch = "underscore"` in the `[extensions]` table
frees the word `FINALLY`. No setting brings the question back in `next`.
