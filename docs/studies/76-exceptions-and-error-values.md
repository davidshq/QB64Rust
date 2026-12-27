# 76. Exceptions and error values: how `next` should handle run-time errors

**Status:** answered by the user on 2026-12-25 (§9). The OpenSpec change `try-catch` builds option E; that the editor shows
which calls can fail (§5) is a row in `docs\todo\someday\language.md`. Written by Claude on 2026-12-25.

**Question:** what is the difference between exceptions and error values, how do other languages handle errors, and
which should the edition `next` use?

**Answer (Claude's recommendation):** both, each where it fits.

- A `TRY … CATCH … END TRY` block for errors that BASIC's own statements raise, such as a missing file.
- Error values for a program's own FUNCTIONs, which `next` can already write: `ok, text = ReadAll(f$)`.
- `CATCH` does not catch bugs, such as a bad subscript. They stop the program. `studies\77` replaced this point: `CATCH`
  takes them too (user, 2026-12-26).

## 1. The difference

Something fails, such as opening a file that is not there. How does the program find out?

**An exception is a jump.** The failing line stops, and the program jumps to the nearest `CATCH`. That may be in the
procedure that called this one, or further up. If there is none, the program ends with a message.

**An error value is a result.** The call returns normally and hands back "it failed" beside its result. The next line
runs as usual, and the program has to look at the value.

The same task in both, run on 2026-12-25 with a file that is not there:

```python
# Python: an exception
try:
    with open("nofile.txt") as f:
        print(f.read())
except OSError as e:
    print("no file:", e)
```

```go
// Go: an error value
text, err := os.ReadFile("nofile.txt")
if err != nil {
    fmt.Println("no file:", err)
    return
}
fmt.Println(string(text))
```

| | Exceptions | Error values |
|---|---|---|
| If you do nothing | The program stops with a message | The program goes on with an empty result, unless the compiler objects |
| Can you see in the code what may fail? | No. A line that can fail looks like any other | Yes, at each call |
| Ten calls that can fail | One handler for all ten | Ten checks |
| Passing an error up to the caller | Automatic | Written by hand, or with a short form (`?` in Rust, `try` in Zig) |
| Fits | Statements with no result, such as `OPEN` | Functions, which already return something |

The first two rows are the heart of it. **Exceptions are safe when you forget. Error values are clear when you read.**

## 2. What QB64Rust does today

`ON ERROR GOTO` is neither. It jumps, but always to one handler in the main module, and `RESUME` jumps back.

Four small programs in the edition `next` were tried on 2026-12-25:

| Tried | Result |
|---|---|
| A FUNCTION that checks `_FILEEXISTS` and returns `ok, text` | Works. Error values need nothing new |
| `ON ERROR GOTO bad`, with `bad:` in the same FUNCTION | Compile error: "`ON ERROR GOTO` needs a label of the main module" |
| A bad subscript in `Inner`, called by `Outer`, with a handler that says `RESUME NEXT` | `Inner` goes on after the bad line, then `Outer`, then the main program. The bug is hidden |
| `x = ASC("")` with the same handler, where `x` was 7 | `x` is 0 afterward: the failed statement still stored |

What follows:

- **A procedure cannot handle its own errors.** It can ask beforehand (`_FILEEXISTS`), but it cannot deal with an `OPEN`
  that fails anyway, for example because another program holds the file.
- **A module cannot handle errors at all.** `ON ERROR` is not allowed in one (OpenSpec change `modules`, design D9).
- **The last row is already ruled to change.** On 2026-12-18 the user ruled that a failing statement is abandoned and
  stores nothing (Q36 of `studies\67`). It is not built.

The games show the need. Counted on 2026-12-25, World War 2 and Civil War Battleset have 16 `ON ERROR GOTO label` lines,
most of them around files, judging by the label names (`filerr`, `nodisk`). Civil War Strategy has none, and
guards its files with `_FILEEXISTS`.

## 3. How other languages do it

| Language | Main way | Form | What about bugs? |
|---|---|---|---|
| Python | Exceptions | `try` / `except` / `else` / `finally` | Also exceptions |
| C# | Exceptions | `try` / `catch` / `finally` | Also exceptions |
| JavaScript | Exceptions | `try` / `catch` / `finally` | Also exceptions |
| Clojure | Exceptions | `try` / `catch` / `finally` | Also exceptions |
| Go | Error values | `text, err := …`, then `if err != nil` | `panic`, which `recover` can stop |
| Rust | Error values | `Result`, and `?` to pass one up | `panic!` |
| Zig | Error values | `!T`, with `try` to pass one up and `catch` | Not read |
| Elixir | Error values, by convention | `{:ok, text}` or `{:error, reason}` | Exceptions, usually left alone: "let it crash" |
| F# | Both | `try … with`, and the type `Result` | Exceptions |
| Swift | Exceptions with a mark | `do` / `catch`, and `try` before each call that can fail | Not read |
| Nim | Exceptions, split in two | `try` / `except` | A separate kind, `Defect`, which may end the program even inside a `try` |

And the BASICs:

| BASIC | Form |
|---|---|
| True BASIC, and the ECMA-116 standard | `WHEN EXCEPTION IN … USE … END WHEN` |
| Visual Basic .NET | `Try … Catch … Finally … End Try`, beside the old `On Error` |
| Xojo | `Try … Catch … Finally … End Try` |
| BlitzMax NG | `Try … Catch … Finally … End Try` |
| Gambas | `CATCH` and `FINALLY` at the end of a procedure; `TRY` before one statement, then `IF ERROR` |
| FreeBASIC | `On Error Goto`, also local to a procedure; or an error value, `Open(…)` used as a function |

What stands out:

1. **The five BASICs with a structured form all chose exceptions**, and so did the standard. None returns an error from every statement.
   FreeBASIC, which kept `On Error`, comes closest to error values.
2. **Newer languages lean to error values or to visible errors:** Go, Rust, Zig, Swift.
3. **Both camps have a second mechanism.** Go and Rust have `panic` for bugs. C# offers `TryParse`, which returns a
   Boolean, and Microsoft advises handling "common conditions" without an exception.
4. **Go's checks are its users' top complaint.** The Go team wrote in 2025 that complaints about error handling "have
   topped our annual user surveys for years". They tried to shorten the form several times and have stopped trying "for
   the foreseeable future".
5. **Making people declare exceptions failed.** Java's checked exceptions led to empty handlers, written to silence the
   compiler (`..\language-history\chapters\09-safety-and-managed-code.md`, idea 3).

True BASIC deserves a closer look, since BASIC's founders made it. An error in a procedure that does not handle it "is
automatically passed back to the calling procedure" and counts as raised at the `CALL`. `CAUSE ERROR 100, "message"`
raises the program's own error. `EXTYPE` gives the number and `EXTEXT$` the message. Our `ERR` and `_ERRORMESSAGE$`
already do the last two.

## 4. The options

Each is shown with the same task: load a saved game.

### A. Keep `ON ERROR`, but let a procedure have its own handler

```basic
SUB LoadGame
    ON ERROR GOTO failed
    OPEN "save.dat" FOR INPUT AS #1
    INPUT #1, turn
    CLOSE #1
    EXIT SUB
    failed:
    PRINT "Could not load the game: "; _ERRORMESSAGE$
END SUB
```

This is Visual Basic's old rule.

- **For:** the smallest step for people who know `ON ERROR`.
- **Against:** it keeps labels and jumps, which `next` is moving away from. `ON ERROR` would mean two things, one in
  each edition.

### B. Exceptions: a `TRY` block

```basic
TRY
    OPEN "save.dat" FOR INPUT AS #1
    INPUT #1, turn
    CLOSE #1
CATCH
    PRINT "Could not load the game: "; _ERRORMESSAGE$
END TRY
```

- **For:** it is what most programmers know, the handler stands right below the code, and one handler covers three
  lines that can fail. A program that ignores errors still stops with a clear message.
- **Against:** a reader cannot see which line may fail. It is also the most work to build (§6).

There are two other spellings of the same idea:

- **True BASIC's** `WHEN EXCEPTION IN … USE … END WHEN`. It is the founders' own, but few people know it.
- **Gambas's**, with `CATCH` as the last section of a procedure. The normal path is not indented. But it covers the whole
  procedure, so a loop over ten files cannot skip one bad file without a second procedure. And Gambas's manual says that
  `RETURN` skips its `FINALLY`.

### C. Error values everywhere

```basic
DIM problem AS LONG
problem = OPEN("save.dat" FOR INPUT AS #1)
IF problem THEN
    PRINT "Could not load the game: "; _ERRORMESSAGE$(problem)
ELSE
    INPUT #1, turn          ' this can fail too, and needs its own check
    CLOSE #1
END IF
```

- **For:** every place that can fail is visible.
- **Against:** every file statement needs a form that returns something, and a beginner has to check each one. Without a
  compile error for a value that is ignored, a forgotten check hides the failure. An array index or a division has
  nowhere to return an error, so a second mechanism is needed anyway.

### D. `TRY` before one statement

```basic
TRY OPEN "save.dat" FOR INPUT AS #1
IF ERR THEN PRINT "Could not load the game: "; _ERRORMESSAGE$
```

This is Gambas's short form. It turns one failing statement into a value.

- **For:** short, and the line that may fail is marked.
- **Against:** poor for several statements in a row. It is easy to forget the `IF`, and then the error is hidden.

### E. A `TRY` block, and error values for a program's own FUNCTIONs

This is option B, plus a habit that `next` already allows:

```basic
FUNCTION ReadAll (f AS STRING) RETURNS (ok AS LONG, text AS STRING)
    TRY
        OPEN f FOR INPUT AS #1
        text = INPUT$(LOF(1), #1)
        ok = -1
    CATCH
        ok = 0
    END TRY
    CLOSE #1
END FUNCTION

ok, text = ReadAll("notes.txt")
IF ok THEN PRINT text ELSE PRINT "No notes yet."
```

- **For:** built-in statements stay as simple as they are, and the author of a FUNCTION can make a failure visible to
  the caller. C#, F# and Elixir work with both in this way.
- **Against:** two ways to report a failure, so the guide needs a rule for choosing. The one proposed: **return a value
  when failing is a normal outcome; let the error rise when it is not.**

### F. Exceptions with a mark on each risky call

As option B, but as in Swift: a call to a procedure that can fail must be marked, for example `TRY LoadGame`.

- **For:** it answers the main objection to exceptions.
- **Against:** one more rule for a beginner, and nearly every procedure that touches a file needs marks. It comes close to
  Java's failure.

## 5. The options against what BASIC asks

The tests are Kemeny and Kurtz's rules (`..\basic-renaissance\04-kemeny-and-kurtz-after-1964.md`) and the user's
verdicts of 2026-12-04 (`..\language-history\LESSONS.md`).

| Test | A. Local `ON ERROR` | B. `TRY` block | C. Values everywhere | D. `TRY` one line | E. Block and values | F. Marked |
|---|---|---|---|---|---|---|
| Easy for the beginner (rule 1) | partly | yes | no | yes | yes | partly |
| The expert pays, not the novice (rule 3) | yes | yes | **no** | yes | yes | partly |
| A forgotten check stops the program | yes | yes | **no** | **no** | yes for statements; no for a value | yes |
| Structured, no jumps to labels | **no** | yes | yes | yes | yes | yes |
| You see where it can fail | no | no | **yes** | **yes** | partly | **yes** |
| Works inside a module and a SUB | yes | yes | yes | yes | yes | yes |

Only "you see where it can fail" speaks against B and E. The user adopted that lesson, so it needs an answer.

**The answer proposed: let the tools show it.** The compiler sees the whole program. Once bugs are set apart (§7), few
things are left that can fail: files, devices and errors the program raises itself. So the compiler could work out which
SUBs can let such an error out. The editor could then show it when the mouse rests on a call, and a lint could name the
calls that stand outside any `TRY`. The program needs no marks. This is Claude's idea and has not been tried.

## 6. What it takes to build

Read in the code generator on 2026-12-25 (`crates\codegen-cpp\src\lib.rs`, `procs.rs`):

- **Today's handler cannot be reused.** After a failing statement, the runtime calls the main module's code again to run
  the handler. A `CATCH` inside a SUB needs another way.
- **Half of the way exists.** Each statement already ends with a check for an error. A `RUN` inside a procedure already
  leaves every running procedure in turn, through a test after each statement (`unwind_test`). That test is written only
  into programs that need it. A `TRY` block could do the same: after a failing statement, jump to `CATCH`, or leave the
  procedure and let the caller's check go on. Programs without `TRY` would stay as they are.
- **Q36 comes first**, or with it. Until a failing statement stores nothing, `CATCH` would find variables already
  overwritten.
- **To design:** strings, lists and shared records freed on the way out; `RETURN` and `EXIT` inside a block; a `TRY` in a
  `TRY`; an error inside `CATCH`; a timer's SUB that fails while a `TRY` is open; code under `$CHECKING:OFF`, which has no
  error check; and `TRY` beside `ON ERROR` in one program.
- **To measure:** the speed of a loop with a `TRY` in it, and of one that calls a SUB from a `TRY`.

## 7. The details, if a `TRY` block is chosen

**Which errors `CATCH` takes.** The user's verdict: a missing file is handled, a bad subscript stops the program. The
simplest rule goes by number:

| Errors | Examples | `CATCH` |
|---|---|---|
| 50 to 76: files and devices | 53 File not found, 62 Input past end of file, 70 Permission denied | takes them |
| Numbers the program raises itself, not in this table's last row | `ERROR 100` | takes them |
| All others: bugs | 5 Illegal function call, 6 Overflow, 9 Subscript out of range, 11 Division by zero, 91 Object variable not set | the program stops |

Rust and Nim draw this line in the same place, and Nim does it with `try`. Python, C# and Visual Basic .NET do not draw
it. The cost: a program that must never stop, such as a server, cannot catch its own bugs. Some numbers from 50 to 76 are
often bugs too, such as 55, File already open.

**A message for the program's own errors.** `ERROR 100` has no text of its own. True BASIC's form suggests
`ERROR 100, "The save file is from a newer version"`, which `_ERRORMESSAGE$` would then give.

**`FINALLY`.** C#'s designer said that programs have about ten `finally` blocks for each `catch`. BASIC needs it less,
since strings, lists and records free themselves. What is left is mostly `CLOSE`, which can stand after `END TRY`, as in
option E. True BASIC and ECMA-116 have none. Proposed: leave it out at first. The word stays free for later.

**Trying again.** True BASIC has `RETRY` and `CONTINUE` in the handler. A loop around the `TRY` does the first, and the
second hides errors as `RESUME NEXT` does. Proposed: neither.

**Different handling per error.** `SELECT CASE ERR` inside `CATCH` does it, with nothing new to learn.

**`ON ERROR` in `next`.** The user adopted structured handling "beside `ON ERROR GOTO`". `GOSUB` later left `next`
entirely. Once `TRY` works, `ON ERROR` could leave `next` too, and stay in the edition `qb64pe`.

## 8. The panel

Role-played by Claude.

- **Pragmatic engineer:** E. The value half costs nothing, since it works today.
- **QB64 engineer:** E. Keep `ERR` and `_ERRORMESSAGE$`, which people know. Do not change `ON ERROR` for old programs.
- **Compiler engineer:** B or E; they are the same work. Build Q36 first, and measure before promising that it is cheap.
- **Rust engineer:** would like C, but accepts E with bugs kept out of `CATCH`. A `CATCH` that takes everything is
  `RESUME NEXT` again.
- **Test engineer:** the split by number is easy to test. Leaving a procedure in the middle is not: every kind of value
  that must be freed needs a program, run under `--sanitize address`.
- **Teacher of beginners** (added because rule 1 decides much here): B or E. A pupil can ignore errors for months. C
  would put a check into the first file lesson.
- **Reviewer of agent-written code** (added because the user reviews such code): prefers C or F for reading, and accepts
  E if the editor shows which calls can fail. Without that, the vote is against.

**Recommendation: E**, spelled `TRY … CATCH … END TRY`. It is the form the user knows best, and three other BASICs use
those words. Nobody on the panel wants A.

Order of work:

1. Q36, a failing statement stores nothing, with its cost measured.
2. The `TRY` block, as an OpenSpec change, also in modules.
3. `ERROR n, "message"`.
4. The editor's display of calls that can fail, and the lint.

## 9. Questions for the user, all answered on 2026-12-25

1. **Which option?** E, a `TRY` block for BASIC's own errors, and values from your own FUNCTIONs. The OpenSpec change is
   `try-catch`.
2. **Does `CATCH` leave bugs alone**, so that a bad subscript always stops the program? Yes, by the numbers of §7.
3. **`FINALLY` in the first version?** No.
4. **Does `ON ERROR` leave `next`** once `TRY` works? Yes, as `GOSUB` did, in a change of its own.

## 10. Sources

Read on 2026-12-25, in passages found by search, unless another date is given.

- Python: [Errors and Exceptions](https://docs.python.org/3/tutorial/errors.html)
- Go: [Error handling and Go](https://go.dev/blog/error-handling-and-go),
  [Defer, Panic, and Recover](https://go.dev/blog/defer-panic-and-recover), and
  [On | No syntactic support for error handling](https://go.dev/blog/error-syntax) (3 June 2025), the source of the survey
  quotes
- Rust: [Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html) and
  [Recoverable Errors with `Result`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)
- Zig: [language reference](https://ziglang.org/documentation/master/), "Errors"
- C#: [Exceptions and Exception Handling](https://learn.microsoft.com/en-us/dotnet/csharp/fundamentals/exceptions/) and
  [Best practices for exceptions](https://learn.microsoft.com/en-us/dotnet/standard/exceptions/best-practices-for-exceptions)
- JavaScript: [try...catch](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/try...catch)
- F#: [Results](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/results)
- Elixir: [try, catch, and rescue](https://hexdocs.pm/elixir/try-catch-and-rescue.html)
- Clojure: [Special Forms](https://clojure.org/reference/special_forms)
- Swift: [Error Handling](https://github.com/swiftlang/swift-book/blob/main/TSPL.docc/LanguageGuide/ErrorHandling.md)
- Nim: [manual](https://nim-lang.org/docs/manual.html), "Defect" and "CatchableError"
- Visual Basic .NET:
  [Try...Catch...Finally](https://learn.microsoft.com/en-us/dotnet/visual-basic/language-reference/statements/try-catch-finally-statement)
  and [On Error](https://learn.microsoft.com/en-us/dotnet/visual-basic/language-reference/statements/on-error-statement)
- Xojo: [Try](https://documentation.xojo.com/api/language/try.html)
- BlitzMax NG: [Exceptions](https://blitzmax.org/docs/en/language/exceptions/)
- Gambas: [CATCH](https://gambaswiki.org/wiki/lang/catch), [FINALLY](https://gambaswiki.org/wiki/lang/finally) and
  [TRY](https://gambaswiki.org/wiki/lang/try)
- FreeBASIC: its manual, "Error Handling" and "ERR" (`..\FreeBASIC\doc\manual`, read only)
- True BASIC: [Gold Edition manual](https://www.truebasic.com/s/Gold-Edition-v6-Manual.pdf), the chapter "Error Handling",
  pages 198 to 202
- ECMA-116: [standard of 1986](https://archive.org/details/ecma-116-1986), section 12.1
- Java's checked exceptions and C#'s ten-to-one: Anders Hejlsberg's interview of 2003, read for
  `..\language-history\chapters\09-safety-and-managed-code.md`
