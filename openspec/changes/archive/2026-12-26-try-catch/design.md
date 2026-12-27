# Design: try-catch

## Context

Why, and what a program sees: `proposal.md` and the specs. The options that were weighed: `studies\76`.

**Whose decisions these are.** The user chose option E on 2026-12-25, adopted "a missing file is handled, a bad subscript
stops the program" on 2026-12-04 (`..\language-history\LESSONS.md`), and ruled Q36 on 2026-12-18. The rest is Claude's
and is marked so below.

What the code does today, read on 2026-12-25:

- **An error waits for the end of its statement.** `error()` (`libqb\internal\c\libqb\src\error_handle.cpp`) only sets
  `new_error` and `qbevent`. The first error of a statement stays.
- **Each checked statement ends with a test** (`Emitter::body`, `crates\codegen-cpp\src\procs.rs`):
  `do{ … if(!qbevent)break; evnt(line…); }while(r);`. Only when something happened is `evnt` called, and it runs the
  handler by calling `QBMAIN` again.
- **A procedure entered with an error pending returns at once** (spec `compiler/pipeline`), and `PRINT` items, jumps and
  stores into elements already look for a pending error.
- **`goto exit_subfunc` leaves a procedure cleanly.** `EXIT SUB` uses it, and so does a `RUN` that unwinds
  (`Emitter::unwind_test`). The code after that label frees the procedure's strings, lists and records.
- **A store into a plain variable does not look for a pending error.** That is Q36.

So an error can rise by staying pending. Nothing has to be thrown.

## Goals / Non-Goals

**Goals:**

- No work on the normal path for a statement in a `TRY` part, beyond the test it already has.
- No C++ exceptions, so the same code works with `clang`, `g++` and the wasm target.
- A program without the extension keeps its C++ to the byte.

**Non-Goals:**

- Q37 outside a `TRY` part.
- Making `ON ERROR` work in a module.

## Decisions

### D1. The feature is `TRYCATCH`, with an underscore spelling

`Feature::TryCatch` in `crates\base\src\extensions.rs`, in the group `QB64RUST`. It reserves two words, so it follows
the rule for such features: `$EXTENSIONS:_TRYCATCH` gives `_TRY`, `_CATCH` and `END _TRY`, as `_ENUM` gives `END _ENUM`.

*Instead of* words that count only in their place. A line `try` alone calls a SUB of that name today, so the parser
could not tell the two apart. (Claude)

### D2. The errors taken: 50 to 90 and 92 to 255

This is one line that a person can remember: files, devices and your own numbers. 91, "Object variable not set", is a
bug. The memory errors 300 to 315, 258 and the fatal ones are outside the range. The test is `qbr_try_takes()` in the new
`crates\codegen-cpp\src\try_rt.h`.

*Instead of* a list of the numbers libqb raises today: a new one would need a place in the list, and the program's own
numbers have none. *Instead of* taking every error: that is `RESUME NEXT` under another name.

What it costs: 55, "File already open", is usually a bug and is caught. 5, "Illegal function call", is never caught,
although a few built-ins raise it for bad input from outside. A library that parses text raises a number of its own.
(Claude; the principle is the user's)

### D3. An error rises by staying pending

The IR keeps its flat list of statements. Each `ir::Stmt` gets `catch: Option<LabelId>`: the start of the `CATCH` part of
the innermost `TRY` part it stands in. `lower.rs` sets it. A `TRY` block lowers to its first part, a jump over the second,
the label of the second, and its statements.

`Emitter::body` writes one more test, after `if(!qbevent)break;` and before `evnt` (`tries.rs`):

| The statement | The test |
|---|---|
| in a `TRY` part | `if(qbr_try_takes()){qbr_try_line(line…);goto <catch label>;}` |
| elsewhere, in a procedure | `if(qbr_try_open&&qbr_try_takes()){qbr_try_line(line…);goto exit_subfunc;}` |
| elsewhere, in the main module | none |

`qbr_try_line` keeps the line and file of the first test the error meets, which is where it was raised, for `_ERRORLINE`.
In the calling statement the error is still pending, so the rest of the statement is skipped by the rules that exist,
and the same test sends it on.

The second row is written only into a program that holds a `TRY`, as `unwind_test` is for `RUN`.

*Instead of* C++ `throw`: libqb and the generated code were not written for it. Strings and memory locks are freed by code
after `exit_subfunc`, not by destructors, so a `throw` would leak them. *Instead of* the handler's way, calling `QBMAIN`
again: a `CATCH` in a SUB needs the SUB's own variables.

### D4. Knowing that a caller has a TRY

`qbr_try_open` says whether any `TRY` part is being run by a caller. Without it, an error that nobody takes would leave its
procedure before it is reported, and the report would lose its place.

- A body that holds a `TRY` has one C++ object, `qbr_try_frame` in `try_rt.h`. It keeps the caller's flag when the body
  starts, and its destructor puts it back however the body ends. That covers `RETURN` and `EXIT SUB`. `QBMAIN` has one in
  every program with a `TRY`, since a handler enters it again.
- The flag is set to 1 at the start of a `TRY` part, and back at the start of the `CATCH` part and at `END TRY`: to the
  caller's, or to 1 where another `TRY` part is around.
- `GOTO`, `EXIT` of a loop and `_CONTINUE` that leave a part get `Op::TryState` before the jump, written by `lower.rs`,
  which knows the depth at both ends.
- Below `$CHECKING:OFF` an error stays pending past its statement. `Op::TryEnd` tests for it at the end of a `TRY` part and
  before each way out of it, and `Op::TryStart` handles one from before the block.
- `GOSUB` and `ON … GOSUB` are a compile error in either part. The routine's lines stand outside the block, so their
  errors would not reach it. `next` refuses `GOSUB` anyway. So is the `RETURN` of a `GOSUB`, which can stand after
  `END TRY`. `ON TIMER(…) GOSUB label` only sets a handler and is accepted. (user, 2026-12-26)

The flag is `thread_local`, because `SUB _GL` runs on another thread and may call the same procedures. `TRY` in `SUB _GL`
itself is refused: the pending error is one for both threads, so an error there could reach the wrong block.

An event's SUB is called from `evnt` in the middle of a `TRY` part. The code that `events.rs` writes for the call sets the
flag to 0 before it and restores it after it.

*Instead of* a count of open blocks, raised and lowered: every way out of a block would have to lower it, and one that was
forgotten would be found late. *Instead of* setting the flag at each label outside a block: a label in a loop would do the
work on every round, also in a program's hot loops.

### D5. The start of a CATCH part

It moves the pending error into `error_err`, which `ERR` reads, and clears it. The object of D4 keeps the old value of
`ERR` for each depth of `CATCH` parts, and puts it back at `END TRY`, at the jumps of D4 and when the body ends. So a SUB
with a `TRY` of its own, called from a `CATCH` part, leaves the caller's `ERR` alone. `ERR` outside is 0, as outside a
handler.

`_ERRORLINE`, `_INCLERRORLINE`, `_INCLERRORFILE$` and `ERL` keep the last error, as today. A build with a call trace takes
off the frames of the procedures that were left; each does it after `exit_subfunc` already.

### D6. A failing statement stores nothing

`Op::Assign` and the stores of `store_result`, `store_block`, `coll_assign` and a shared record's reference
(`crates\codegen-cpp\src\stmt.rs`, `collections.rs`, `refs.rs`) become: compute the value, then store it if no error is
pending. This is written only when the expression or the place may raise an error, which `ir::Stmt::may_raise` and the
marks on expressions already tell, and only for statements of a file where `TRYCATCH` is on. `ir::Stmt` carries that as a
flag, since files of one program may differ.

`q, r = f(…)` lowers to hidden places that `f` fills. They are copied to the targets only when no error is pending.

**A statement does nothing more once an error is pending.** A store is one case of it. `KILL`, `_MEMPUT` or a call of a C
library must not run with the empty value of a FUNCTION that failed. `order.rs` does this without a list of built-ins to
keep up to date:

- A statement that is one call first computes each part that may raise an error into a temporary. The call then stands in
  `if (!is_error_pending())`, and the freeing of the temporaries after it.
- In an expression, a FUNCTION of a library and a built-in that changes something gives an empty value when an error is
  pending. `RND` is left out: its next number is the only thing it changes.
- `CLOSE`, `FIELD`, `_MEMGET`, `_MEMPUT` and `_MEMFILL`, which are several calls, have a test of their own.

This is written in a file with `TRYCATCH` on, and in every file of a program with a `TRY`, since an error rises through all
of them. The rule on stores follows the file alone, since it changes what a program under `ON ERROR` gets.

**The cost, measured on 2026-12-25** as the user asked, before anything was built on it. Two loops of 100 million rounds,
built with the release settings, 9 runs of each in turn:

| Loop | Before | After | |
|---|---|---|---|
| `x = a(i)`, with checking on | 0.805 s | 0.811 s | +0.7% |
| `x = Twice(i)` | 2.010 s | 1.977 s | -1.6% |

Both are within the spread of the runs, and below the limit of 5% (Claude's) at which work would have stopped. Three runs
gave too large a spread to tell.

*Instead of* doing it only inside `TRY` parts: a procedure would then behave differently by who called it.

### D7. Block headers

In a `TRY` part, an error in a header must reach the test of D3 before any statement of the block runs. With the fix
`resume-after-block`, `IF`, `ELSEIF`, `WHILE`, `DO` and `LOOP` have a `Stmt::next` and test at once. `FOR`, `SELECT CASE`
and `CASE` do not: they go on with a placeholder value. Inside a `TRY` part their jumps test for a pending error first
(`OnError` in `crates\ir\src\lib.rs`, written by `lower.rs`). When no block takes the error, they do what they do today, so
Q37 stays as it is.

### D8. ERROR with a message

`ERROR n, message$`. The text is kept in libqb, in a new file `qb64rust-error-message.cpp`, because libqb's own report
reads it (`AGENTS.md` working rule 22). It is a fixed buffer of 1,024 bytes; a longer text is cut, at the end of a
character in a UTF-8 program. The next error without a message clears it, also one that a called procedure takes itself.
So a `CATCH` part reads `_ERRORMESSAGE$` before it calls anything that may fail. `ERR` is kept across such a call (D5), and
the text is not: that would take a copy of 1,024 bytes for each `CATCH` part being run. (Claude)

`ERROR ERR, _ERRORMESSAGE$` passes an error on. Its line is then the line of that `ERROR`. (Claude)

### D9. The front end and the tools

- **Syntax:** `TryBlock`, `TryPart` and `CatchPart` in `crates\syntax\src\kind.rs`, read in `parser\blocks.rs` beside
  `SELECT CASE`.
- **Sema:** `StmtKind::Try` in `crates\sema\src\lib.rs`, checked in `check\blocks.rs`. The rule that a jump may not enter a
  block (`next`'s, in `check\flow.rs`) gets the two parts, and holds for them in every edition.
- **Lints:** each part is a statement list of its own. A name set only in a `TRY` part and read in the `CATCH` part counts
  as set.
- **Formatter:** `CATCH` stands under `TRY`, as `ELSE` under `IF`.
- **Language server and VS Code:** the words' hover and completion, folding, the closing lines after Enter (`CATCH` and
  `END TRY`, since a block needs both), and the grammar's keywords.

### D10. The panel

Role-played by Claude, on this design.

- **Pragmatic engineer:** for it. D3 adds one test to code that already has the frame. Build D6 first, since it alone can
  stop the change.
- **QB64 engineer:** for it. `ON ERROR` is unchanged where `TRY` is not used.
- **Compiler engineer:** the risk is in the ways an expression goes on after an error, not in the jumps. Test a failing
  FUNCTION in every place an expression can stand.
- **Rust engineer:** `catch` on `ir::Stmt` is checked by `validate.rs`: the label belongs to the same body.
- **Test engineer:** every kind of value a procedure can hold needs a program that is left in the middle, run with
  `--sanitize address`.
- **Teacher of beginners** (added because rule 1 of Kemeny and Kurtz shaped the choice): the error for `FINALLY` matters,
  since people from other languages will write it.
- **Reviewer of agent-written code** (added because the user reviews such code): still wants the editor to show which calls
  can fail. Accepts it as the next change.

## Risks / Trade-offs

- [D6 slows every program in `next`] → Measured first: no loss that shows.
- [A built-in that takes a FUNCTION's result acts on the placeholder value, such as `KILL Name$(x)` after `Name$`
  failed] → No such call is made while an error is pending (D6).
- [Every failed `OPEN` loses about 270 bytes in libqb, so a loop that catches a missing file many times grows] → An older
  fault of `gfs.cpp`, the same with `ON ERROR` and in QB64pe's code. It gets a fix of its own.
- [A caught error leaves a file open] → The guide and the reference show `CLOSE` after `END TRY`.
- [55 and other bugs in the range are hidden by a `CATCH`] → The reference's page of `CATCH` says to print
  `_ERRORMESSAGE$`.
- [A program in `next` uses `try` or `catch` as a name] → A search on 2026-12-25 found none in this repo's own programs or in
  Civil War Strategy. The error names `_TRYCATCH`.
- [`SUB _GL` and the main program share one pending error] → As today. `TRY` in `SUB _GL` is refused.

## Migration Plan

`CHANGELOG.md` lists `TRYCATCH` under what `next` gained and marks it breaking. `!TRYCATCH` in a file, or `trycatch = false`
in the `[extensions]` table, turns it off, and with it D6.

## Open Questions

None. The user took the recommended answers to the three of `studies\76` §9 on 2026-12-25: `CATCH` leaves bugs alone (D2),
there is no `FINALLY` in the first version, and `ON ERROR` leaves `next` in a small change of its own after this one.
