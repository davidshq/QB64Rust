# 77. Errors and bugs in `next`: the options, and one simple rule

**Status:** option B is chosen, and its first rule is in 0.11.0 (user, 2026-12-26). `FINALLY` and the end of
"Continue?" in `next` come after 0.11.0 (user, 2026-12-26).
Written by Claude on 2026-12-26. It builds on `studies\76`, which led to the `TRY` block.

**Question:** what should `CATCH` take in the edition `next`, and does it need named errors, or something like Go's and
Rust's `panic`?

**Answer: one simple rule, option B.**

1. `CATCH` takes whatever goes wrong in its `TRY` block, bugs too. If nothing takes it, the program stops with a clear
   message.
2. `FINALLY` cleans up, whether or not something went wrong.

Named errors can be added later without changing either rule. The edition `qb64pe` does not change.

## 1. The problem

`ON ERROR` took nearly every error, and `next` does not have it. The first design of `CATCH`, option A, took only the
numbers 50 to 90 and 92 to 255. The others counted as bugs and stopped the program. Small programs run with it on
2026-12-26 showed what that means:

| Tried in a `TRY` block | Result |
|---|---|
| A bad subscript | The program stops. A web server would crash because of one request |
| `PRINT USING` with a format that has no field, error 5 | The program stops, though the text may come from a user |
| `Side(n)` where `n` is a misspelled name, error 5 | The same |
| `PRINT #5` with no such file open, error 52 | `CATCH` takes it, though it is a bug |

So sorting by number fails both ways, and there is no way to survive a bug at all.

One more finding: when nothing takes an error, a program with a window asks "Continue?" (read in
`libqb\internal\c\libqb\src\error_handle.cpp`, not run). After yes it goes on past the failed line, as `RESUME NEXT` did.

## 2. The options

| | A. By number, the first design | **B. One rule** | C. Errors and bugs apart | D. C with marks | E. Error values |
|---|---|---|---|---|---|
| In short | `CATCH` takes files, devices and the program's own numbers | `CATCH` takes everything; `FINALLY` | Named errors; bugs only by `CATCH PANIC` | Each call that can fail is marked | A failing call returns its error |
| Closest to | Nim with `--panics:on` | True BASIC, Python, C# | Nim, with names as in Python | Swift | Go, Rust |
| A server survives a bug | no | **yes** | yes | yes | needs a second mechanism, as `recover` in Go |
| Bad data can be handled | no | **yes** | yes | yes | yes |
| Covers `ON ERROR` and `RESUME` (§4) | no | **yes** | yes | yes | no |
| A handler can hide a bug by accident | less | **yes, the main cost** | no | no | no |
| You see which calls can fail | no | **no** | no | yes | yes |
| New to learn | nothing | **`FINALLY`** | names, `DECLARE ERROR`, `PANIC`, `CATCH PANIC`, `FINALLY` | all of C, and the marks | a check after each call |
| To build | nothing | **little (§5)** | much: about 370 calls that raise error 5 to sort | more | a new form of each file statement |

### A. By number, the first design

`CATCH` takes what a correct program can meet, and a bug always stops the program. This followed the user's rulings of
2026-12-04 and 2026-12-25, the second on Claude's recommendation. §1 shows where it falls short.

### B. One rule (chosen)

```basic
DO
    WaitForRequest(BYREF request)
    TRY
        AnswerRequest(request)
    CATCH
        WriteLog("Line" + STR$(_ERRORLINE) + ": " + _ERRORMESSAGE$)
        SendErrorPage(request)
    END TRY
LOOP
```

A missing file, bad data and a bad subscript all reach this `CATCH`. The server logs it and takes the next request.

It does not try the request again. A bug usually fails the same way twice, and half of the work might be done twice. Go's
web server logs a bug and goes on, and Python's `socketserver` does too. What may pass by itself, such as a network
timeout, is tried again with a loop.

What no `CATCH` takes is what no `ON ERROR` handler takes either: "Out of stack space", a failed `_ASSERT`, the memory
errors 300 to 315 and the others that the reference's appendix lists.

### C. Errors and bugs apart

```basic
DECLARE ERROR SaveTooNew

TRY
    LoadGame("save.dat", BYREF turn)
CATCH FileNotFound
    turn = 1
CATCH SaveTooNew
    PRINT _ERRORMESSAGE$
CATCH PANIC
    SaveGame("rescue.dat")
END TRY
```

- An error has a name, and a program declares its own. `ERROR SaveTooNew, "message"` raises one. A module exports it, so two
  modules' errors never clash.
- An error that no `CATCH` names goes on to the next block around.
- Bugs pass every `CATCH` but `CATCH PANIC`. `PANIC "message"` raises one on purpose.
- Bad data needs an error of its own, `BadData`, since error 5 is raised for bugs and for bad data alike.
- **For:** a handler says what it expects, and cannot hide a bug by accident.
- **Against:** five things to learn in place of one. Each failure of a built-in has to be sorted, and a wrong sorting stops
  a program that should go on. A block must also know, before any procedure is left, whether one around it takes this
  name, or the report loses its line.

### D. C, and a mark on each call that can fail

`LoadGame("save.dat", BYREF turn)?` says that this call can let an error out. The compiler refuses a missing mark.

- **For:** a reader sees every way out of a procedure, which the user adopted on 2026-12-04
  (`..\language-history\LESSONS.md`). It is what Go and Rust give.
- **Against:** a new `OPEN` deep in a program asks for a mark at every caller up to the nearest `TRY`. Marks fit C but not B:
  a bug can come from nearly every line, so with B nearly every call would have one.
- The editor could show the calls instead (`studies\76` §5). The user is not sure about that (2026-12-26).

### E. Error values, as in Go and Rust

Weighed in `studies\76` §4, option C, and not chosen. `OPEN` and `INPUT` return nothing, so each would need a second form,
and a beginner would check every line. A program's own FUNCTIONs can already return an error value: `ok, text = ReadAll(f)`.

## 3. FINALLY

`FINALLY` does not take errors. It cleans up:

| Part | When it runs | What it is for |
|---|---|---|
| `TRY` | Always | The work |
| `CATCH` | Only when something went wrong | Log it, tell the user, use a default |
| `FINALLY` | Always, last | Close files, free images |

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

**Why option B needs it.** When this SUB fails, the `CATCH` in the server's loop takes the error. Without `FINALLY` file #1
stays open, and the next request may fail with "File already open". A block that takes the error itself does not need
it: the program goes on after `END TRY`, where `CLOSE` can stand.

The rules proposed:

- It stands last. A block has a `CATCH`, a `FINALLY` or both.
- It runs when the block ends, when `RETURN`, `EXIT` or `GOTO` leaves it, and when an error goes on to a block around.
- In `next` it also runs before the program reports an error that nothing takes (user, 2026-12-27).
- It does not run at an `END`. Visual Basic .NET also skips it at an `End`.
- No `RETURN`, `EXIT` or `GOTO` leaves the `FINALLY` part. Visual Basic .NET forbids it, and Python warns of it since 3.14.

Python, C#, JavaScript, Visual Basic .NET, Xojo and BlitzMax NG have `finally`. Go, Swift and Zig have `defer`, which is
written beside the `OPEN` but runs later. The user left `FINALLY` out of the first version on 2026-12-25.

## 4. ON ERROR and RESUME

Option B covers them. The program goes on after the block, not in the middle of it.

| Old way | With option B |
|---|---|
| `ON ERROR GOTO` for the whole program | A `TRY` around the main code |
| `ON ERROR GOTO` for a few lines | A `TRY` around those lines |
| `RESUME NEXT` | A `TRY` around that one line |
| `RESUME` | A loop around the `TRY` |
| `RESUME label` | The program goes on after `END TRY` |

One thing is left out on purpose: one handler that sends the program back to wherever it failed. It let old programs run on
past their bugs. And a SUB that runs on an event needs a `TRY` of its own, since a block does not take the errors of an
event that interrupted it (`error.try.8`).

## 5. What option B takes to build

Read in the design of the change `try-catch` and in `crates\codegen-cpp\src\try_rt.h`.

- **`CATCH` takes everything: built.** One function, `qbr_try_takes`, decides by the number. A bug waits as a pending error
  just as a missing file does, so it rises the same way. The test `a_block_takes_bugs` makes 13 kinds of mistake and goes on after each.
- **`FINALLY`** is more work: it has to run on each way out of a block. It is a new reserved word in `next`.
- **"Continue?"** would no longer be asked in `next`, so that an error nobody takes always stops the program.
- **The message** puts words first, as the user asked: `Subscript out of range (error 9)`. The report on standard error has
  no number today.

## 6. What the principles and other designers say

| Who | Their view | On option B |
|---|---|---|
| Kemeny and Kurtz | True BASIC's `WHEN ERROR IN … USE … END WHEN` takes every kind of error. Its manual shows a division by zero | It is their design |
| Kemeny and Kurtz, rule 3 | The price of an advanced feature is paid "by the expert, not the novice" | A beginner needs only `TRY` and `CATCH` |
| Wirth | Exclude features that cost too much | Speaks for B over C and D |
| Hunt and Thomas | "Crash Early" | An error nobody takes stops the program |
| The Zen of Python | "Errors should never pass silently" | A `CATCH` should log or print |
| Hejlsberg (C#) | One handler around the main loop. About ten clean-ups for each `catch` | For B, with `FINALLY` |
| Python's style guide | A catch-all may log the error; otherwise name what you expect | For B, when it logs |
| Go | `try` and `catch` make "convoluted code". Its own guide keeps a server alive with `recover` | Against the block, for the result |
| Rust | A broken contract is "a caller-side bug". `catch_unwind` is not for general use | Against, but for an outer edge such as a thread pool |
| Swift | Bugs should be fixed, "not by attempting to recover dynamically". For systems that must go on: "an open question" | Mostly against |
| Lippert (C#), Duffy (Midori) | Taking a bug "is hiding a bug in your code" | Against. For A or C |

The designers disagree. Those who object pay with two systems, one for errors and one for bugs. BASIC's own authors chose one.

**The cost of B is real.** A `CATCH` around loading a game may take a bug in the loading code and start a new game in
silence. Three things limit it: the reference's pages say to print or log `_ERRORMESSAGE$`, their examples do so, and a
lint could name an empty `CATCH`. After a bug, data may also be half changed. Even Go's server is disputed for that
reason: a bug had left a lock held, and later requests piled up behind it.

## 7. The panel

Role-played by Claude.

- **Pragmatic engineer:** B. It is nearly built, and it answers the server.
- **QB64 engineer:** B. It takes what `ON ERROR` took, so nobody loses anything by moving to `TRY`.
- **Compiler engineer:** B. C needs the sorting of 370 calls and a chain of open blocks, for a gain few programs would see.
- **Rust engineer:** C, for keeping bugs apart. Accepts B if `CATCH` is not used to hide them.
- **Test engineer:** B, with a program for each kind of bug that shows the program can really go on afterward.
- **Teacher of beginners** (added because rule 3 decides much here): B. One sentence explains it.
- **Reviewer of agent-written code** (added because the user reviews such code): D. Would accept B only with the lint for an
  empty `CATCH`.

**Recommendation: B**, in this order:

1. `CATCH` takes everything, before 0.11.0, so that this release does not teach a rule that the next one reverses.
2. `FINALLY`, no "Continue?", the message, and the lint, after 0.11.0.

**What can be added later without breaking a program of B:** `CATCH FileNotFound`, `DECLARE ERROR`, and values in an error. Today an
error carries a number and a message, and nothing else. In Python, C#, Go, Rust and Swift it can also hold values, such as
the version found. The sign that they are needed is a program that reads `_ERRORMESSAGE$` to decide what to do.

## 8. Questions for the user

All answered on 2026-12-26: option B, with `CATCH` taking everything already in 0.11.0. `FINALLY`, and no "Continue?" in
`next`, come together after it.

## 9. Sources

Read on 2026-12-26, in passages found by search, unless another date is given.

- The principles: `..\basic-renaissance\04-kemeny-and-kurtz-after-1964.md` and `05-voices-for-simplicity.md`
- True BASIC: [Gold Edition manual](https://www.truebasic.com/s/Gold-Edition-v6-Manual.pdf), the chapter "Error Handling"
- Python: [Errors and Exceptions](https://docs.python.org/3/tutorial/errors.html), [PEP 8](https://peps.python.org/pep-0008/)
  and [socketserver](https://docs.python.org/3/library/socketserver.html)
- Go: [FAQ](https://go.dev/doc/faq), [Effective Go](https://go.dev/doc/effective_go), [net/http](https://pkg.go.dev/net/http) and
  [issue 25245](https://github.com/golang/go/issues/25245), a proposal to let the server crash
- Rust: [To `panic!` or Not to `panic!`](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html) and
  [catch_unwind](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html)
- Swift: [Error Handling Rationale](https://github.com/swiftlang/swift/blob/main/docs/ErrorHandlingRationale.md) and
  [Error Handling](https://github.com/swiftlang/swift-book/blob/main/TSPL.docc/LanguageGuide/ErrorHandling.md)
- C#: [interview with Anders Hejlsberg](https://www.artima.com/articles/the-trouble-with-checked-exceptions) and Eric Lippert's
  [Vexing exceptions](https://ericlippert.com/2008/09/10/vexing-exceptions/)
- Midori: Joe Duffy, [The Error Model](https://joeduffyblog.com/2016/02/07/the-error-model/)
- Nim: [manual](https://nim-lang.org/docs/manual.html) and [compiler options](https://nim-lang.org/docs/nimc.html)
- Visual Basic .NET:
  [Try...Catch...Finally](https://learn.microsoft.com/en-us/dotnet/visual-basic/language-reference/statements/try-catch-finally-statement)
- Xojo: [Try](https://documentation.xojo.com/api/language/try.html); BlitzMax NG:
  [Exceptions](https://blitzmax.org/docs/en/language/exceptions/); Zig:
  [language reference](https://ziglang.org/documentation/master/)
