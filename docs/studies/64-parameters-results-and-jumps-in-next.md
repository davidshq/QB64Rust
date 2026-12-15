# 64 — Parameters, results and jumps in the edition `next`

**Status:** answered (user, 2026-12-13 and 2026-12-14): §1 holds every decision, and no question is open.
The questions, with their options and the panel's views, are in
`studies\archive\64-parameters-results-and-jumps-in-next-completed.md`. The OpenSpec change `return-value`
built points 3, 6, 7, 8, 10 and 12 of §1 (2026-12-14, the extension `RETURNVALUE`). `parameter-passing`,
which builds points 1, 2 and 13, is not built; the study stays active until it is.

**Question:** in the edition `next`, how does a procedure take its arguments and give its results, and do
`GOTO` and `GOSUB` stay?

**Answer:** the user decided the main shape (§1). §2 to §5 hold what other languages and Kemeny and Kurtz do,
checked in their own documentation. §6 lists what is left for later. The OpenSpec changes `parameter-passing`
and `return-value` build §1.

The design of `next` is not shaped by moving old programs over (`AGENTS.md` working rule 20), so no section
here counts that as a cost.

## 1. What the user decided

Points 1 to 5 on 2026-12-13, points 6 to 13 and the second sentence of point 1 on 2026-12-14 (`DECISIONS.md`).
Points 3, 6, 7, 8, 10 and 12 are built, in `RETURNVALUE`. Points 1, 2 and 13 are built in `PARAMS` (OpenSpec
change `parameter-passing`). Points 4, 5, 9 and 11 keep what the language already does (the lint of point 11 is not
built). A FUNCTION's several results may be of any type but `STRING * n`.

1. Every argument is a copy, for every type: a number, a string, an array, a record, a list and a map. The
   copy is made at every call, also where the procedure only reads it ("keep it simple for now and just copy
   everything", 2026-12-14). `BYREF` is the way to avoid copying a large array.
2. `BYREF`, written in the header and at the call, lets a SUB or FUNCTION change the caller's variable. There
   is no `BYVAL` for a BASIC procedure.
3. A FUNCTION returns one or more values with `RETURN`. A SUB returns none, and a bare `RETURN` leaves it.
4. SUB and FUNCTION both stay, with the same rules.
5. `EXIT SUB` and `EXIT FUNCTION` stay.
6. `GOSUB` is off in `next`, with no key that turns it back on. Off with it: `ON n GOSUB`, `RETURN` in the
   main module (bare or with a label or a line number), and the `GOSUB label` form of `ON TIMER`, `ON KEY` and `ON STRIG`, which take a
   SUB's name. `RETURN` then has one meaning in `next`: it leaves the procedure. `GOTO` stays
   (point 11).
7. A FUNCTION's header gives its results with `RETURNS`: `RETURNS LONG` for one, and
   `RETURNS (quotient AS LONG, remainder AS LONG)` for several. It takes the place of the `AS type` that
   `COLLECTIONS` added after the parameter list, which becomes a compile error. The suffix form
   (`FUNCTION Twice&`) stays.
8. A result's name is a variable of the FUNCTION. `quotient = a \ b` sets that result, as `Twice = n * 2` sets
   the result of a FUNCTION with one. `EXIT FUNCTION` and the end of the FUNCTION give what the variables
   hold, and `RETURN a, b` sets them all and leaves. So several results work as one result always has.
9. Type suffixes on names stay in `next` (`name$`, `count&`, `FUNCTION Twice&`).
10. A FUNCTION may still give its result by assigning to its name (`Twice = n * 2`), beside `RETURN`. It
    belongs with `EXIT FUNCTION`, which leaves with what was assigned.
11. `GOTO` stays in `next`. A lint that a project may turn on flags it.
12. A call takes several results in a bare list: `q, r = DivMod(17, 5)`. One detail of building it: the
    first target is a variable or a record's member, because `v(1), r = …` reads today as a call of a SUB
    `v`. An array element may be any later target.
13. A file with `PARAMS` off may call a procedure of a file with it on, and the other way round. The file
    that defines the procedure decides how it takes its arguments. A file with `PARAMS` off cannot write
    `BYREF`, so it calls a `BYREF` parameter with a plain variable.

```basic
SUB Fill (BYREF cities() AS LONG)
    cities(1) = 7
END SUB

FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)
    RETURN a \ b, a MOD b
END FUNCTION

FUNCTION DivMod2 (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)
    quotient = a \ b
    remainder = a MOD b
END FUNCTION

Fill BYREF cities()
q, r = DivMod(17, 5)
```

## 2. Arguments in other languages

| Language | An argument is | How a procedure changes the caller's variable | Marked at the call |
|---|---|---|---|
| Go | a copy, arrays too: "if you pass an array to a function, it will receive a copy" | a pointer, `&x` | yes |
| Rust | a copy or a move | `&mut x` | yes |
| C# | a copy of the value | `ref`, `out` | yes: "both the method definition and the calling method must explicitly use the out keyword" |
| Swift | a constant copy | `inout`, with `&x` at the call | yes |
| Python | the object, shared | not possible for a variable; the FAQ advises returning a tuple | — |
| JavaScript, TypeScript | "always passed by value"; an object's contents are shared | not possible for a variable | — |
| C++ | a copy | a `&` parameter | no |
| Visual Basic .NET | a copy (`ByVal` is the default) | `ByRef` in the header | no |
| VBA, QB64pe | shared (`ByRef` is the default) | nothing needed | no |
| True BASIC | a copy in a FUNCTION, arrays too; shared in a SUB | a SUB's parameter | no |

- No language with copies as its rule has a word for "copy". Visual Basic .NET keeps `ByVal` from the time
  when sharing was its default.
- The C++ Core Guidelines say of a `&` parameter that it "could be either in-out or out-only and is liable to
  be misused" (F.20). That is the case for the mark at the call.
- Ada had True BASIC's rule that a function takes only `in` parameters, and removed it in Ada 2012. Read from
  search excerpts of the Ada 2012 Rationale, not the full text.
- Default values and arguments by name come together in C# and Python. Go and Rust have neither.
- Not checked in a source: that Rust and C# copy or move a struct when it is passed.

## 3. Results in other languages

**What `AS` means.** `AS` is BASIC's word for "of type": `DIM x AS LONG`, `n AS LONG` in a parameter list.
After a FUNCTION's parameter list, `AS LONG` was the type of the result (built with `COLLECTIONS`, spec
`language/collections`; QB64pe's commits after 4.7.0 accept it too, pull request 779). Other languages write
`->` or `:` there, or nothing. So
`FUNCTION DivMod (a AS LONG, b AS LONG) AS (quotient AS LONG, remainder AS LONG)`, the first draft of
`return-value`, used `AS` in two meanings on one line: "the results are", then "of type" inside it. That is
what made it hard to read.

**Several results.**

| Language | The header | Do results have names | Taking them |
|---|---|---|---|
| Go | `func DivMod(a, b int) (int, int)` | optional; a named result is a variable of the function, "initialized to the zero values" | `q, r := DivMod(17, 5)` |
| Python | none | no | `q, r = divmod(17, 5)` |
| Rust | `fn div_mod(a: i32, b: i32) -> (i32, i32)` | no | `let (q, r) = div_mod(17, 5);` |
| C# | `(int, int) DivMod(int a, int b)` | optional; a name is a field of the result (`t.quotient`, else `t.Item1`) | `(q, r) = DivMod(17, 5);` |
| Swift | `func minMax(…) -> (min: Int, max: Int)` | optional; a name is a member of the result (`bounds.min`) | `let (lo, hi) = minMax(…)` |
| TypeScript | `function f(): [first: string, second: number]` | optional; "purely there for documentation and tooling" | `const [a, b] = f()` |
| C++ | returns a struct (Core Guidelines F.21) | the struct's members | `auto [q, r] = …` |
| Zig | `fn divMod(a: i32, b: i32) struct { i32, i32 }` | optional: a tuple has none, a struct's fields are real | `const q, const r = divMod(17, 5);` (since 0.12) |
| SQL (PostgreSQL) | `CREATE FUNCTION f(…) RETURNS integer`, or `RETURNS TABLE (name type, …)` | required in the `TABLE` form; each is a column of the result | a query |

- Most write types only. Where names exist they are optional, and outside TypeScript they are real: a variable
  in Go, a member in C# and Swift. Only TypeScript has names that are labels and nothing else.
- Go's wiki advises a name only where two results have the same type or the meaning is unclear.
- A word for "returns" in the header: SQL writes `RETURNS`, and Swift, Rust and Python write `->`. Go, C#
  and C++ have none. Zig's function form above is put together from its reference, which shows the
  destructuring only for a block's value.
- Go, Python and Zig take the results in a bare list. Rust, C# and Swift write parentheses.
- Several results are the usual way to give more than one. Effective Go says they replace the "clumsy idiom"
  of "modifying an argument passed by address". Python's FAQ calls a returned tuple "almost always the
  clearest solution". The C++ Core Guidelines say "prefer return values to output parameters" (F.20).

**Type suffixes on names.** Go, Rust, Python, C#, Swift, Kotlin, TypeScript and Zig have none. Visual Basic
.NET keeps BASIC's (`%`, `&`, `@`, `!`, `#`, `$`), with none for its newer types "due to a lack of suitable
characters". Perl's `$`, `@` and `%` say the kind of a variable (one value, an array, a hash), and Ruby's `$`
and `@` its scope. Rust, C# and C++ have suffixes on numbers only (`1u8`, `1L`, `1.0f`). The suffixes stay
here (§1 point 9).

## 4. SUB and FUNCTION

Python, Go, Rust, C#, C++ and TypeScript have one kind of procedure, which may return nothing (general
knowledge, not looked up). Fortran, Pascal, Ada and Visual Basic keep two words. Visual Basic's manual: "a
Function procedure returns a value, and a Sub procedure doesn't". The user keeps both (§1 point 4).

## 5. `GOTO` and `GOSUB` in other languages

| Language | `goto` | Limits, or what stands in its place |
|---|---|---|
| C# | yes | cannot leave the function or jump into a nested block; also `goto case` in a `switch` |
| Go | yes | cannot jump into a block or over a variable's declaration |
| C++ | yes | same function; cannot jump into the scope of a variable that needs construction |
| PHP | yes | same file and function; cannot jump into a loop or `switch` |
| Visual Basic .NET | yes | `GoTo` and `On Error GoTo` stay; `GoSub`, `On…GoTo` and `On…GoSub` were removed |
| FreeBASIC | yes | `GoSub` only in its dialects `-lang qb` and `-lang fblite`, not in the default `-lang fb` |
| Java | no | `goto` is a reserved word with no use; labeled `break` and `continue` |
| JavaScript, TypeScript | no | "JavaScript has no goto statement"; labeled `break` and `continue` |
| Rust | no | not a keyword; labeled `break` and `continue` |
| Swift | no | `break`, `continue`, `fallthrough`, `return`, `throw`, with labels |
| Kotlin | no | `return`, `break`, `continue`, with labels |
| Python | no | the FAQ "Why is there no goto?" points to exceptions |

- **`GOTO`**: the languages split. Those that keep it limit where it may jump. Those without it have labeled
  `break` and `continue` to leave an outer loop, and exceptions for errors.
- **`GOSUB`**: no language outside BASIC has it. Visual Basic .NET removed it: "'GoSub' statements are no
  longer supported" (error BC30814), and BC30817 for `On…GoTo` and `On…GoSub`. VBA still has `GoSub…Return`.
  FreeBASIC's default dialect has no `GoSub`, and there `Return` always leaves the procedure.
- **Kemeny and Kurtz** on `GOTO`, 1978: it "has an attractive simplicity for novices, but … should be
  discarded at an early stage in favor of structured constructs"
  (`..\basic-renaissance\04-kemeny-and-kurtz-after-1964.md`).

What uses a label in QB64Rust today:

- `GOTO`, `GOSUB`, `ON n GOTO`, `ON n GOSUB`, `RETURN label`, `RUN label`.
- `ON ERROR GOTO` and `RESUME label`. The language has no other way to catch a run-time error.
- `ON TIMER`, `ON KEY` and `ON STRIG` with `GOSUB label`. Each also takes a SUB's name instead (spec
  `language/events`).
- `RESTORE label`, for `DATA`.

Civil War Strategy has no `GOTO`, no `GOSUB` and no `ON ERROR` outside its tests (counted on 2026-12-13).

**Run-time errors without `ON ERROR GOTO`.** Two families:

| Family | Languages | How it reads |
|---|---|---|
| Exceptions | Python (`try` / `except` / `finally`), C# (`try` / `catch` / `finally`), Swift (`do` / `catch`), Visual Basic .NET (`Try` / `Catch` / `Finally`) | A block is tried. An error anywhere inside it, also in a procedure it calls, jumps to the handler below the block |
| Errors as values | Go (the last result is an `error`, checked with `if err != nil`), Rust (`Result<T, E>`), Zig (an error union `!T`, with `try` and `catch`) | A call that can fail returns the error beside its result, and the caller must look at it |

- Go and Rust keep a second mechanism for bugs such as an index past the end of an array: `panic`. Rust: such
  errors "are always symptoms of bugs". Go can catch one with `recover`; in Rust "there's no way to recover".
- Visual Basic .NET is the closest case to this one. It added `Try…Catch…Finally` beside `On Error`, and its
  manual says to use it "whenever possible, instead of unstructured handling and On Error". One procedure may
  not hold both styles.
- BASIC's run-time errors are raised inside built-in statements (error 53 for a missing file, 9 for a
  subscript, 11 for a division by zero). That is the shape of exceptions. Errors as values would need every
  such statement to return something, which `OPEN` and an array index cannot.
- A FUNCTION with several results (§1 point 3) makes errors as values possible for a program's own
  procedures: `ok, text = ReadAll(f$)`, as Elixir code commonly returns `{:ok, value}` or `{:error, reason}`
  (a convention of its libraries, not a rule of the language). A study of a `TRY` block should weigh both.

## 6. Left for later

No question is open. These are not decided and not part of the two changes:

- Sharing a large value with a procedure that only reads it, in place of the copy (§1 point 1). It is faster,
  and one case can see it: the caller's value changes by another route while the procedure runs. Copy on
  write avoids that case: the procedure and the caller share the value until either one writes, and the
  writer copies first, as Clojure's collections share their structure ("Data Structures",
  `clojure.org/reference/data_structures`). It is as fast for a procedure that only reads, and no program
  can tell it from the copy at every call. The same would serve the copy on assignment of lists and maps.
- Default values of parameters with arguments by name (C# and Python have both, Go and Rust neither). A row
  of `docs\todo\someday\language.md`.
- A warning for a SUB that changes a parameter and forgets `BYREF`, and a lint for a call, in a file with
  `PARAMS` on, of a procedure whose file has it off. Rows of `docs\todo\someday\tools.md`.
- A tool that moves an old program over (`AGENTS.md` working rule 20: beside the design, not inside it).
- Four rows that `return-value` left in `docs\todo\someday\language.md`: targets declared in the line that
  takes the results, leaving a result out, a group of values (a tuple), and a `TRY` block (§5).

## 7. Sources

Read on 2026-12-13.

- Go: Effective Go (`go.dev/doc/effective_go`), the FAQ (`go.dev/doc/faq`), the specification
  (`go.dev/ref/spec`, "Goto statements"), the wiki's Code Review Comments (`go.dev/wiki/CodeReviewComments`).
- Rust: The Rust Programming Language, "References and Borrowing"; the Reference, "Keywords"
  (`doc.rust-lang.org/reference/keywords.html`); Rust By Example, "Tuples".
- C#: Microsoft Learn, "Method parameters", "Jump statements", "Tuple types".
- Visual Basic: Microsoft Learn, errors BC30814 and BC30817, "On Error Statement", "Sub Statement",
  "Keywords"; VBA, "GoSub...Return statement".
- Java: the Language Specification, chapter 3 (keywords) and chapter 14 (labeled statements).
- JavaScript and TypeScript: MDN, "Functions" and "Labeled statement"; the TypeScript 4.0 release notes
  (labeled tuple elements).
- Swift: The Swift Programming Language, "Functions" and "Statements". Kotlin: "Returns and jumps"
  (`kotlinlang.org/docs/returns.html`).
- Python: the Design and History FAQ ("Why is there no goto?") and the Programming FAQ (output parameters).
- C++: the Core Guidelines, F.16, F.17, F.20 and F.21; cppreference, "goto statement". PHP: the manual,
  "goto".
- True BASIC: truebasic.com, "User-defined Functions and Subroutines" and "Built-in Functions and
  Subroutines".
- FreeBASIC (read only, nothing copied): `..\FreeBASIC\doc\manual\cache\KeyPgGosub.wakka`, `KeyPgGoto.wakka`,
  `KeyPgReturn.wakka`.
- Zig: the language reference (`ziglang.org/documentation/master`, errors and destructuring) and the 0.12.0
  release notes. PostgreSQL: the manual, "CREATE FUNCTION".
- Run-time errors: the Go blog, "Error handling and Go" and "Defer, Panic, and Recover"; The Rust Programming
  Language, chapter 9; Microsoft Learn, "Try...Catch...Finally statement" and "On Error Statement" (Visual
  Basic).
- Suffixes: Microsoft Learn, "Type Characters" and the Visual Basic language specification, "Lexical
  grammar"; `perlintro`; Ruby's documentation, "Assignment".
- Kemeny and Kurtz: `..\basic-renaissance\04-kemeny-and-kurtz-after-1964.md`.
- The game's counts: `studies\63` §3.
