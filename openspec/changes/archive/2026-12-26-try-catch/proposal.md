# Proposal: try-catch

## Why

In the edition `next` a SUB or FUNCTION cannot handle its own run-time error: the handler of `ON ERROR GOTO` must be a
label of the main module. A module may not hold `ON ERROR` at all. And a handler that says `RESUME NEXT` hides bugs: after
a bad subscript the program just goes on (`studies\76` §2, tried on 2026-12-25).

The user chose option E of `studies\76` on 2026-12-25: a `TRY` block for the errors BASIC's own statements raise, and
error values for a program's own FUNCTIONs. The second half needs nothing new, since `RETURNS (ok AS LONG, text AS
STRING)` is built. This change builds the first half.

## What Changes

- A new language extension, `TRYCATCH`, in the group `QB64RUST`, so the edition `next` turns it on. Where it is on:
  - **`TRY … CATCH … END TRY`**, in the main module, a SUB, a FUNCTION and a module file:
    ```basic
    TRY
        OPEN "save.dat" FOR INPUT AS #1
        INPUT #1, turn
        CLOSE #1
    CATCH
        PRINT "Could not load the game: "; _ERRORMESSAGE$
    END TRY
    ```
  - **An error rises.** One raised in a procedure that the block calls, at any depth, goes to the block when no nearer
    `TRY` takes it. The procedures in between are left, and what they hold is freed.
  - **Bugs are not caught.** `CATCH` takes the errors 50 to 90 and 92 to 255: files, devices and the program's own
    numbers. A bad subscript, a division by zero, an illegal function call and the like do what they do today without a
    `TRY`.
  - **`ERROR n, "message"`** raises an error with a text of the program's own, which `_ERRORMESSAGE$` gives.
  - **A statement that raises an error stores nothing.** After `text = ReadAll(f$)` fails, `text` keeps its old value.
    The user ruled this for `next` on 2026-12-18 (Q36 of `studies\67`), with its cost measured first.
- `TRY` and `CATCH` become words of a file where the extension is on. `$EXTENSIONS:_TRYCATCH` spells them `_TRY` and
  `_CATCH` instead.
- **BREAKING** for a program in `next`: a variable or procedure named `try` or `catch` no longer compiles, and a failed
  statement no longer sets its target to 0 or an empty string. A program with no `$EXTENSIONS` line and no `edition` key
  compiles to the same C++ as before.
- The formatter, the language server and the VS Code extension know the block.
- The guide gets a rule for choosing: return a value when failing is a normal outcome; let the error rise when it is not.

Not in this change:

- `FINALLY`, `RETRY`, and a `CATCH` that names the errors it takes. `SELECT CASE ERR` inside `CATCH` does the last.
- Turning `ON ERROR` off in `next`. The user wants it (2026-12-25), as a small change of its own after this one.
- Showing in the editor which calls can fail. It answers the main objection to exceptions, but it is an idea nobody has
  tried, and it does not change what a program does. It becomes a someday row.
- Q37, where `RESUME NEXT` goes on after an error in a block's header.

## Capabilities

### New Capabilities

- `language/try-blocks`: the `TRY` block, which errors it takes, how an error rises through calls, and that a failing
  statement stores nothing.

### Modified Capabilities

- `compiler/extensions`: the feature `TRYCATCH`, in the group `QB64RUST`, with an underscore spelling.
- `compiler/pipeline`: the IR's rule that a store into a variable does not check for a pending error gets an exception.
- `language/error-handling`: `ERROR n, "message"`, and what `ERR` and `_ERRORMESSAGE$` give in a `CATCH` part.
- `language/modules`: the error for `ON ERROR` in a module says to use `TRY`.
- `compiler/format`: the layout of a `TRY` block.
- `editor/language-server`: folding, completion and the closing lines of a `TRY` block.
- `editor/language-support`: the block's words as keywords.

## Impact

- `crates\base\src\extensions.rs`; `crates\syntax\` (the block, the `ERROR` statement's second part);
  `crates\sema\src\check\blocks.rs`, `check\flow.rs`, `check\modules.rs`; `crates\ir\src\lib.rs`, `lower.rs`, `dump.rs`,
  `validate.rs`; `crates\codegen-cpp\src\procs.rs`, `stmt.rs`, `arrays.rs`, `events.rs`, and a new `try_rt.h`;
  `crates\format\`; `crates\lsp\`; `vscode\` (the grammar's keywords).
- libqb: a new file `qb64rust-error-message.cpp` for the program's own message, and `error_handle.cpp`, which reads it
  when it reports an error nobody takes.
- Tests: a new verification family judged by reviewed outputs in `diverged\`; `tests\frontend\` programs for the errors; a
  run under `--sanitize address`.
- The reference: new entries `try.md` and `catch.md`; `error.md`, `err.md`, `_errormessage-str.md`, `on-error.md` and
  `meta-extensions.md`; the chapters `error-handling.md`, `extensions.md`, `editions.md` and `modules.md`. The language
  specification, chapter 14, and the guide.
- Every program written for `next` gets different C++. Civil War Strategy does not: it turns on `ENUM` and `MODULES` alone.
