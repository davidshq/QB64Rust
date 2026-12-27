# Proposal: try-finally

## Why

When a SUB fails in the middle, a `CATCH` in its caller takes the error, and nothing closes the file that the SUB had
opened. The next `OPEN` may then fail with "File already open". `FINALLY` is the place for such clean-up (user,
2026-12-26; `studies\77` §3).

An error that nothing takes still asks "Continue?" in a program of the edition `next`. A yes goes on past the failed line,
as `RESUME NEXT` did, which `next` no longer has. The user decided on the same day that the question goes, together with
`FINALLY`.

## What Changes

- **A `TRY` block may have a `FINALLY` part**, which stands last. A block has a `CATCH`, a `FINALLY` or both.

  ```basic
  SUB AnswerRequest (page AS STRING)
      TRY
          OPEN page FOR INPUT AS #1
          SendFile(1)
      FINALLY
          CLOSE #1
      END TRY
  END SUB
  ```

- The part runs when the block ends, when `RETURN`, `EXIT`, `_CONTINUE` or `GOTO` leaves it, and when an error goes on to a
  `CATCH` further out.
- In `next` it also runs when nothing takes the error (user, 2026-12-27). The open `FINALLY` parts run, the innermost first,
  and then the program reports the error at the line that raised it, and ends.
- It does not run at `END`, `SYSTEM`, `RUN` or `CHAIN`, nor at a fatal error such as "Out of stack space".
- No `RETURN`, `EXIT`, `_CONTINUE` or `GOTO` may leave the `FINALLY` part. Each is a compile error.
- **BREAKING** where `TRYCATCH` is on, as in `next`: `FINALLY` is a reserved word. `_TRYCATCH` spells it `_FINALLY`.
- **BREAKING** in `next`: a program no longer asks "Continue?" after an error that nothing takes. It shows the message and
  ends with the exit code 1, also with `QB64PE_NOPROMPT=continue`.
- In `next`, that message puts the error's number after its words: `Subscript out of range (error 9)`.
- The editor, the formatter and the highlighting know the new word.

The edition `qb64pe` keeps the question and the message as they are. There, with `TRYCATCH` on, an error that nothing takes
does not run `FINALLY`, since a handler or a "yes" to "Continue?" may go on inside the `TRY` part.

Not in this change: a lint for an empty `CATCH`, and named errors.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language/try-blocks`: the `FINALLY` part, when it runs, what may stand in it, and the compile errors.
- `language/error-handling`: `QB64PE_NOPROMPT=continue` goes on in the edition `qb64pe` only.
- `compiler/editions`: what a program of `next` does with an error that nothing takes.
- `compiler/extensions`: `TRYCATCH` adds a third word.
- `compiler/call-trace`: the call stack where no question follows it, and where `FINALLY` parts ran before the report.
- `compiler/format`: the layout of `FINALLY`.
- `editor/language-server`: folding, hover and completion of `FINALLY`.
- `editor/language-support`: the highlighting of `FINALLY`.

## Impact

- **Compiler:** `crates\syntax` (parser), `crates\sema` (checks, lints, the test for `NOTHING`), `crates\ir` (lowering and
  validation), `crates\codegen-cpp` (`tries.rs`, `try_rt.h`, `call_trace_rt.h`), `crates\format`, `crates\lsp`, `crates\base` (the feature's
  description).
- **Runtime:** `error_handle.cpp` and `qb64rust-error-message.cpp` in libqb. Every program's pass key changes with them.
- **Programs:** one with `TRYCATCH` off and in the edition `qb64pe` keeps its C++ to the byte. No program in this repo's
  tests or in the five game repos uses `finally` as a name (searched 2026-12-27).
- **Documents:** the reference's pages on `TRY`, `CATCH` and errors, a new page for `FINALLY`, chapter 14 of the
  specification, `MANUAL.md` and `CHANGELOG.md`.
