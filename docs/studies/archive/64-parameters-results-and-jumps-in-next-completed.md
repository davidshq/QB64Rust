# 64. Parameters, results and jumps in the edition `next`: answered questions

Questions of §6 of `studies\64-parameters-results-and-jumps-in-next.md`, moved here once the user answered
them. The active study states each answer in its §1. Read only when needed (`AGENTS.md` working rule 7).

## 6. Open questions

### Are `GOSUB` and `GOTO` turned off in `next`? (answered 2026-12-14 for `GOSUB`)

- **(a) Both stay.** `RETURN` then means two things inside a procedure.
- **(b) `GOSUB` is off, `GOTO` stays.** Off with it: `ON n GOSUB`, `RETURN label`, and the `GOSUB label` form
  of `ON TIMER`, `ON KEY` and `ON STRIG`, which take a SUB's name.
- **(c) Both are off.**

A key in `qb64rust.toml` could turn the word back on for one project. It costs a second path to test.

Panel: the compiler engineer and the test engineer wanted (b), since it leaves `RETURN` one meaning and
removes the one stack of pending `GOSUB`s from `next`. The QB64 engineer agreed for `GOSUB`, since a SUB does
the same work. The Rust engineer and the newcomer's view would take (c) in the end. No one wanted the key.
Recommendation: (b), with no key.

**Answer (user):** "turn GOSUB off in next, no key". `GOTO` was asked on its own, below.
The question that followed from (a), what a bare `RETURN` means in a SUB that holds a `GOSUB`, fell away.

### How does a header write a FUNCTION's results? (answered 2026-12-14)

- **(a) Types only: `FUNCTION DivMod (a AS LONG, b AS LONG) AS LONG, LONG`.** Claude's first recommendation.
  It does not say which result is which.
- **(b) `RETURNS` with names: `RETURNS (quotient AS LONG, remainder AS LONG)`**, the user's proposal. `AS`
  keeps its one meaning, "of type". SQL writes `RETURNS`, and its `RETURNS TABLE` names each result.

Under (b), one result is `RETURNS LONG`, and the `AS type` that `COLLECTIONS` added after the parameter list
says the same thing in a second way.

Panel: the game's maintainer, the newcomer's view and the QB64 engineer wanted (b). The Rust engineer wanted
`RETURNS` to take the place of the header's `AS type`, so there is one form.

**Answer (user):** (b), and "we are going to change the AS to RETURNS … no one will be affected". QB64pe's
commits after 4.7.0 accept `AS type` in a header (its pull request 779); Claude told the user so after the
answer. The user then confirmed that `RETURNS` holds wherever `COLLECTIONS` is on, not only in `next` ("yes,
turn returns on for collections on").

### Is a result's name a variable of the FUNCTION, or a label? (answered 2026-12-14)

- **(a) Variables.** `quotient = a \ b` sets that result. `EXIT FUNCTION` and the end of the FUNCTION give
  what the variables hold. Go's named results work this way.
- **(b) Labels.** The editor shows them, and the body cannot use them. Only `RETURN a, b` gives the results,
  so `EXIT FUNCTION` gives zeros. TypeScript's tuple labels work this way. Claude's first recommendation.

Under (a) there are two ways to give several results, by `RETURN` and by assigning. One result already has
both, since the assignment to the FUNCTION's name stays.

Panel: the QB64 engineer, the newcomer's view and the game's maintainer wanted (a). The Rust engineer
preferred (b) with `RETURN` only. The compiler engineer noted that (a) is simpler to build.

**Answer (user):** "result names are variables".

### Does a FUNCTION in `next` still give its result by assigning to its name? (answered 2026-12-14)

- **(a) Yes.** `EXIT FUNCTION` stays, and it leaves with what was assigned to the name. In a FUNCTION with
  several results, the results' names take that part.
- **(b) No.** One way to give a result. `EXIT FUNCTION` would then always give 0 or the empty value.

Panel: the Rust engineer and the newcomer's view wanted (b). The QB64 engineer wanted (a) while
`EXIT FUNCTION` stays, since the two belong together. Recommendation: (a). A lint for a FUNCTION that mixes
both forms can come later.

**Answer (user):** "yes allow old way to still compile".

### Is `GOTO` turned off in `next`? (answered 2026-12-14)

- **(a) It stays.**
- **(b) It goes.** `RESTORE label` stays, since it names `DATA` and jumps nowhere. Two things would have to
  come first or with it: a way to leave an outer loop (`EXIT FOR` leaves only the innermost), and structured
  error handling in place of `ON ERROR GOTO` and `RESUME label`.

Panel: the Rust engineer and the newcomer's view wanted (b), as Java, Rust, Swift and Python chose. The QB64
engineer and the compiler engineer wanted (a) until the two replacements exist. Recommendation: (a) for now.

**Answer (user):** "GOTO is not turned off in next, we should make it a lint option".

### How does a call take several results? (answered 2026-12-14)

- **(a) A bare list: `q, r = DivMod(17, 5)`**, as Go and Python write it.
- **(b) Parentheses: `(q, r) = DivMod(17, 5)`**, as C#, Rust and Swift write it.

One case of (a) cannot be parsed as it stands. `v(1), r = DivMod(17, 5)` reads today as a call of a SUB `v`
with two arguments, the second a comparison, and the parser does not know that `v` is an array. The ways out:
`LET` before such a list; or only variables and members as the first target; or (b).

Panel: the QB64 engineer and the newcomer's view wanted (a). The compiler engineer wanted (b), or (a) with
the rule that the first target is a variable or a record's member. Recommendation: (a), with that rule.

**Answer (user):** the bare list ("how else would a call take several results"). The rule for the first
target is Claude's, as a detail of building it.

### A call between files with different settings (answered 2026-12-14)

A file can turn extensions on by itself with `$EXTENSIONS`, so a module with `PARAMS` on may be imported by a
file with it off, and the other way round.

- **(a) The file that defines the procedure decides** how it takes its arguments. A file with `PARAMS` off
  cannot write `BYREF`, so it calls a `BYREF` parameter with a plain variable.
- **(b) Such a call is a compile error.**

Panel: the compiler engineer wanted (a), since a procedure's meaning should not depend on its caller. The
test engineer noted (b) has less to test. Recommendation: (a).

**Answer (user):** "params on / off - allow it".

### Is an array, a record, a list or a map copied at every call? (answered 2026-12-14)

- **(a) Always.** The rule has no exception. A loop that passes a 10,000-element array copies it at each
  pass; `BYREF` is the way to avoid that.
- **(b) Only where the procedure stores into the parameter.** A procedure that only reads shares the
  caller's value. Faster, and the caller's variable still never changes through the parameter.

One case can tell the two apart: the caller's value changes by another route while the procedure runs.

```basic
DIM SHARED cities(1 TO 3) AS LONG

SUB Look (a() AS LONG)      ' only reads a()
    cities(1) = 9           ' changes the caller's array directly, not through a()
    PRINT a(1)              ' (a) prints the old value; (b) prints 9
END SUB

Look cities()
```

Panel: the Rust engineer and the newcomer's view wanted (a). Kurtz's memo of 1963 sides with them: "in all
cases where there is a choice between simplicity and efficiency, simplicity is chosen". Go copies its arrays.
The compiler engineer and the pragmatic engineer wanted (b) for speed. Claude's recommendation went from (b)
to (a) and back to (b).

**Answer (user):** (a): "lets keep it simple for now and just copy everything; keep byref".

### Do type suffixes on names stay in `next`? (answered 2026-12-14)

The user asked whether any modern language has them; none does outside Visual Basic (the active study, §3).
Claude did not propose removing them.

**Answer (user):** "keep the suffixes".
