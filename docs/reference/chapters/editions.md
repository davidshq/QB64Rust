# Editions

An edition names the language a project is written in. `edition = "qb64pe"`, the default, is QB64pe 4.7.0's
language, so a program builds and runs as with QB64pe. `edition = "next"` is the modern language: it turns on the
fixes, the language extensions, UTF-8 source, UTF-8 strings and declared variables at once, and makes an unused
label an error. A new project gets `next`.

The pages of this area: [OPTION](../entries/option.md), [$EXTENSIONS](../entries/meta-extensions.md),
[$ENCODING](../entries/meta-encoding.md), [$STRINGS](../entries/meta-strings.md). The chapters [Fixes](fixes.md) and
[Language extensions](extensions.md) say what the edition turns on. The
[language specification](../../specification/README.md) describes the language of `next` on its own, as a grammar and
numbered rules.

## Choosing an edition

The `[project]` table of `qb64rust.toml` names the edition. A project with no `edition` key, or with no settings
file, is in the edition `qb64pe`. Any other value is an error that names the file and the line, and the program is
not built.
<!-- src: compiler/editions "The edition key" -->

```toml
[project]
edition = "next"
```

`qb64rust --list-editions` prints each edition and what it turns on.
<!-- src: compiler/editions "Listing the editions" -->

## What each edition turns on

| | `qb64pe` | `next` |
|---|---|---|
| [Fixes](fixes.md) | none | every fix |
| [Language extensions](extensions.md) | none | the group `QB64RUST` |
| Source files | code page 437 | UTF-8 |
| [Strings](unicode-strings.md) | code page 437 | UTF-8 |
| Declared variables | no | yes |
| A label that nothing uses | a [warning](lints.md) | an error |
| An assignment that fails | stores 0 or `""` for the part that failed | stores nothing |
| An error that nothing takes | the program asks "Continue?" | [the program ends](error-handling.md#a-program-ended-by-an-error), after its open `FINALLY` parts |
| A whole number that does not fit its type | keeps its low bits | [error 6](numeric-semantics.md#numbers-in-the-edition-next) |
| Whole numbers compute in | 32 bits, or 64 with an `_INTEGER64` | 64 bits |
| The older forms [below](#forms-that-next-leaves-out) | yes | errors |
| The forms [only `next` allows](#forms-only-next-allows) | errors | yes |
<!-- src: compiler/editions "What the next edition turns on"; compiler/editions "The qb64pe edition"; compiler/editions "Forms the next edition leaves out"; compiler/editions "Forms only the next edition allows" -->

With declared variables, the whole program is checked as if its main file began with `OPTION _EXPLICIT`, as
`qb64rust -e` checks it. A variable used without a declaration is a compile error, also in an included file, and
the `$IF` flag `_EXPLICIT_` reads as set.
<!-- src: compiler/editions "What the next edition turns on"; compiler/pipeline "Precompiler flags" -->

A named label that no statement names is a compile error in `next`: "label `again` is never used; the edition
`next` takes no unused label". Line numbers are free. The error finds a list operation that is read as a label:
`cities.Clear: armies.Clear` is the label `cities.Clear` and one statement, so `cities` would keep its items. Write
the two on lines of their own. No setting turns this error off.
<!-- src: compiler/editions "What the next edition turns on"; compiler/lints "Unused label" -->

In the edition `qb64pe`, a program compiles to the same C++ as with no settings file at all.
<!-- src: compiler/editions "The qb64pe edition" -->

## Forms that next leaves out

Each of these is a compile error in `next`, in every file of the program, and no setting turns it off:

| Form | Write instead |
|---|---|
| `DIM a, b AS LONG`, where `a` has no type; a parameter or a `REDIM`, `STATIC` or `SHARED` name without one | `DIM a AS LONG, b AS LONG`, or a suffix: `a&` |
| `FUNCTION Half (x AS LONG)`, a result without a type | `FUNCTION Half (x AS LONG) RETURNS LONG` |
| [`DEFINT`](../entries/defint.md) and the like, [`_DEFINE`](../entries/_define.md) | A type in each declaration |
| [`DECLARE SUB`](../entries/declare.md), `DECLARE FUNCTION` | Nothing: leave the line out. `DECLARE LIBRARY` stays |
| `END SUB` closing a FUNCTION, `END FUNCTION` closing a SUB | The `END` of the procedure's own kind |
| A [`GOTO`](../entries/goto.md) into a loop or another block, also from one part of an `IF` into another | A jump may leave a block |
| [`ON ERROR`](../entries/on-error.md) and [`RESUME`](../entries/resume.md) | A [`TRY`](../entries/try.md) block |
| A SUB and a FUNCTION of one name | Two names |
| `ON TIMER(1) Tick 3` | `ON TIMER(1) Tick(3)` |
| A variable used below the [block that declares it](../entries/dim.md); `DIM SHARED` and `COMMON` in a block | The `DIM` above the block |
| [`REDIM`](../entries/redim.md) that declares an array, or resizes one of `DIM a(9)`; `REDIM SHARED` | `DIM a() AS LONG`, and `REDIM a(9)` for its bounds |
| `REDIM` of a parameter `BYREF a()`, or of one that is a copy | [`BYREF REDIM a()`](../entries/byref.md) in the header |
| [`'$DYNAMIC`](../entries/meta-dynamic.md) and `'$STATIC` | `DIM a()` for an array that is resized |
| A second `DIM` of an array | One `DIM a()`, and a `REDIM` for each size |
| An `_UNSIGNED LONG` array for a `LONG` parameter | An array of the parameter's type |
| A written number that does not fit, as `i = 70000` with an INTEGER | A wider or an unsigned type |
| A 32-bit color in a LONG, `c = _RGB32(255, 0, 0)` | `DIM c AS _UNSIGNED LONG` |
| A value that may be a fraction for a whole number, `n = a / b` with `n` a LONG | `n = a \ b`, `n = CLNG(a / b)`, or a DOUBLE |
| A value that may be a fraction for `AND`, `OR`, `XOR`, `EQV`, `IMP` or `NOT`: `IF d OR ready` | `IF d <> 0 OR ready` |
| A sign before a string, `"a" + - -"b"` | `"a" + "b"` |
| A constant or a first value of `STATIC` that its type does not hold, `CONST n% = 2.5` | `CONST n% = _ROUND(2.5)`, or another type |
| [`$IF`](../entries/meta-if.md) with parentheses, or with a name that no `$LET` sets above it | `$IF DEBUG = DEFINED THEN`, or `$LET DEBUG = 0` above it |
<!-- src: compiler/editions "Forms the next edition leaves out"; crates\driver\tests\it\editions.rs -->

A `REDIM` needs no type, since the `DIM` gives it. QB64pe's color file, which `$COLOR` adds, is
not held to these rules.
<!-- src: compiler/editions "Forms the next edition leaves out" -->

## Forms only next allows

QB64pe refuses each of these, and `next` accepts it:

| Form | Comes with |
|---|---|
| A parameter whose `TYPE` stands below its SUB or FUNCTION | `next` itself |
| `_ANDALSO`, `_ORELSE` and `_NEGATE` in a [`CONST`](../entries/const.md) | `next` itself |
| `PRINT +5`, a `+` before any number | `next` itself |
| [`BYREF REDIM a() AS LONG`](../entries/byref.md), a parameter that may resize the caller's array | `next` itself |
| `CONST total AS LONG = 3`, a constant with a type | `DIMINIT` |
| [`STATIC`](../entries/static.md) `calls AS LONG = 10`, a first value stored when the program starts | `DIMINIT` |
| An enum's value in an [interpolated string](string-interpolation.md), written as its member's name | `INTERPOLATION` and `ENUM` |
| `a(1), r = DivMod(17, 5)`, an element or an item as the first of several [targets](../entries/let.md) | `RETURNVALUE` and `CALLPARENS` |
<!-- src: compiler/editions "Forms only the next edition allows"; crates\driver\tests\it\editions.rs -->

The first three belong to `next` and no setting turns them on in the edition `qb64pe`. The others come with
[language extensions](extensions.md) that `next` turns on, and a file of the edition `qb64pe` may turn those on.
<!-- src: compiler/editions "Forms only the next edition allows" -->

## Settings that go over the edition

An edition only sets defaults. The file's own keys go over it for what they name: the `[fixes]` and
`[extensions]` tables, `encoding`, `strings`, and `explicit = true` or `false` under `[project]`, which turns
declared variables on or off by itself. A file's own `$EXTENSIONS` and `'$ENCODING` lines, and the main file's
`$STRINGS` line, go over both.
<!-- src: compiler/editions "Settings go over the edition"; compiler/fixes "Default off"; compiler/extensions "Extensions table of the settings file" -->

```toml
[project]
edition = "next"
explicit = false        # every variable need not be declared

[fixes]
run-in-procedure = false  # every fix but this one
```

On the command line, `--edition next` or `--edition qb64pe` replaces the file's `edition` key, and the file's
other keys still go over it. `--fixes`, `--fix` and `-e` keep their meaning. `--no-settings` reads no file, so
the edition is then `qb64pe` unless `--edition` is given too.
<!-- src: compiler/editions "Edition option" -->

The language server checks a document with its project's edition, so an error the edition causes shows in the
editor as it does in a build.
<!-- src: compiler/editions "The language server uses the edition" -->

## The next edition moves

What `next` turns on may grow with each release. Only a setting that is off by default may join it, so a project
with no `edition` key never changes when `next` grows. The change that adds a setting says whether it joins
`next`, and why; each release's changelog lists what `next` gained.
<!-- src: compiler/editions "What may join the next edition" -->

A setting joins `next` when it makes new code safer, clearer, or closer to what a programmer of another modern
language expects, and gives a beginner no surprise. A project that must not change with a compiler upgrade names
`qb64pe` and turns on what it wants one setting at a time. Editions that never change, such as a `"2027"`, are
planned; none exists yet.
<!-- src: compiler/editions "What may join the next edition" -->

The extension `CALLPARENS` joined `next` in release 0.6.0, through the group `QB64RUST`. A SUB is then called
as `Show(3, 4)`, and a call written `Show 3, 4` no longer compiles. `Bump(n)` passes `n` itself where it passed
a copy before. A project that keeps the old calls turns the extension off in its `[extensions]` table
(`callparens = false`). To move a project, keep that line while the formatter's rewrite `CallParens` runs on each
file (`qb64rust -y -f:CallParens=true`), then remove it ([Procedures](procedures.md#calls-with-parentheses)).
<!-- src: compiler/extensions "Named features and groups"; language/procedures "The parentheses of a call are not part of its argument"; compiler/format "Calls rewritten with parentheses" -->

The extension `DIMINIT` joined `next` after release 0.7.0, through the group `QB64RUST`. A variable may then be
declared with its value, `DIM n AS LONG = 5`, and a `FOR` line may declare its counter,
`FOR i AS INTEGER = 1 TO 3`. Both forms were errors before, so no project changes.
<!-- src: compiler/extensions "Named features and groups"; language/arrays-and-types "A DIM item with a value"; language/control-flow "A FOR line that declares its counter" -->

The extension `OPASSIGN` joined `next` after release 0.7.0, through the group `QB64RUST`. A line may then add
to a variable with `n += 1`, and subtract or multiply with `-=` and `*=`. These forms were errors before, so no
project changes.
<!-- src: compiler/extensions "Named features and groups"; language/compound-assignment "Compound assignment" -->

The extension `INTERPOLATION` joined `next` after release 0.7.0, through the group `QB64RUST`. A string may
then hold expressions in braces, `$"{n} items"` ([String interpolation](string-interpolation.md)). A `$` before
a quote that belongs to no name was an error before, so no project changes.
<!-- src: compiler/extensions "Named features and groups"; language/string-interpolation "An interpolated string" -->

The extension `RETURNVALUE` joined `next` after release 0.7.0, through the group `QB64RUST`, and it breaks
programs. `RETURN value` then gives a FUNCTION's result, a bare `RETURN` leaves a SUB, and a FUNCTION may have
several results ([Procedures](procedures.md#return-and-several-results)). `GOSUB`, `ON … GOSUB`, the main
module's `RETURN` and the `GOSUB` handlers of `ON TIMER`, `ON KEY` and `ON STRIG` no longer compile: each
message says to write a SUB and call it. A FUNCTION's result written after the parameter list takes `RETURNS`
in place of `AS`. A project that keeps `GOSUB` turns the extension off in its `[extensions]` table
(`returnvalue = false`).
<!-- src: compiler/extensions "Named features and groups"; tests\frontend\returnvalue_gosub_errors.bas; tests\frontend\coll_returns_as_errors.bas -->

The extension `PARAMS` joined `next` after release 0.7.0, through the group `QB64RUST`, and it breaks
programs. Every argument of a SUB or FUNCTION defined in a file of the project is then a copy, so a procedure
that changed its caller's variable through a parameter no longer does. The parameter and each argument that
should share the variable take `BYREF`: `SUB Bump (BYREF n AS LONG)` and `Bump BYREF total&`
([Procedures](procedures.md#copied-arguments-and-byref)). `BYVAL` in a SUB's or FUNCTION's header is an error.
A project that keeps the old passing turns the extension off in its `[extensions]` table (`params = false`).
<!-- src: compiler/extensions "Named features and groups"; tests\frontend\params_ir.bas; tests\frontend\params_errors.bas -->

The extension `REFTYPES` joined `next` after release 0.8.0, through the group `QB64RUST`, and it reserves three
words. A `REF TYPE` block defines a record that is shared and not copied ([REF TYPE](../entries/ref-type.md)). `REF`,
`NEW` and `NOTHING` can then no longer name a variable or a procedure. A project that uses one as a name sets
`reftypes = "underscore"` in its `[extensions]` table, which spells the words with an underscore, or turns the extension off
(`reftypes = false`).
<!-- src: compiler/extensions "Named features and groups"; compiler/extensions "The plain spelling and the underscore spelling"; tests\frontend\reftypes_underscore_check.bas -->

The extension `TRYCATCH` joined `next` in release 0.11.0, through the group `QB64RUST`. `TRY` and `CATCH` can then no
longer name a variable or a procedure, and a statement that fails stores nothing
([Handling errors](error-handling.md#what-a-failing-statement-leaves-behind)). A project that uses one of the words as a
name sets `trycatch = "underscore"` in its `[extensions]` table.
<!-- src: compiler/extensions "The plain spelling and the underscore spelling"; crates\driver\tests\it\tries.rs; verification\v105_a1_failing_stores; verification\v105_a2_failing_stores_off -->

`FINALLY` joined `TRYCATCH` after release 0.11.0, and it is a reserved word too, with the same setting for a project that uses
it as a name. Since then a program of `next` no longer asks "Continue?" at an error that nothing takes: it ends, with the exit
code 1.
<!-- src: crates\driver\tests\it\tries.rs -->

The forms that `next` [leaves out](#forms-that-next-leaves-out) became errors after release 0.8.0, and `ON ERROR` and
`RESUME` in release 0.11.0. A program that has one no longer compiles until it is written the other way.
<!-- src: compiler/editions "Forms the next edition leaves out" -->

The forms [only `next` allows](#forms-only-next-allows) joined it in release 0.10.0. Each was an error before, so
no project changes.
<!-- src: compiler/editions "Forms only the next edition allows" -->

The [order of evaluation](evaluation-order.md) of `next` came after release 0.11.0: from left to right, each part once,
the store last. It changes only a program in which a FUNCTION called in a statement changes a variable of that statement, or
in which two FUNCTIONs called in one statement depend on each other. No setting turns it off.
<!-- src: crates\driver\tests\it\source_order.rs -->

[`SELECT CASE`](../entries/select-case.md) changed with it, in two ways. It reads its selector once, also when that is a
variable, so in `SELECT EVERYCASE` a body that changes the variable no longer leads to a later `CASE`. And a `CASE` compares
as an `IF` does: with an `INTEGER` of 2, `CASE 1.6` no longer matches, and `CASE IS > 1.6` does.
<!-- src: crates\driver\tests\it\source_order.rs -->

A variable that a [`DIM`](../entries/dim.md) declares in a block became known only in that block after release 0.11.0,
and this breaks programs that use one below it. The message names the block and its line. Move the `DIM` above the block.
<!-- src: tests\frontend\next_blocks_errors.bas -->

Two more changes after release 0.11.0 break programs. A `DIM` that runs again, as in a loop, now gives its variables their
first values again: declare a variable that keeps its value above the loop. And the `DIM` now says whether an array can be
resized: declare one that a `REDIM` resizes with `DIM a() AS LONG`
([Arrays in the edition next](arrays-and-types.md#arrays-in-the-edition-next)). `DIM a() AS LONG` declared a number `a`
before.
<!-- src: crates\driver\tests\it\declarations.rs; tests\frontend\next_arrays_errors.bas -->

After the last pass of a [`FOR EACH`](../entries/enum.md) over an enum, the variable holds what the body left in it. Before,
it held the last member again.
<!-- src: crates\driver\tests\it\declarations.rs -->

[Numbers](numeric-semantics.md#numbers-in-the-edition-next) changed after release 0.11.0, and this breaks programs. A whole
number that does not fit raises error 6 where it lost its high bits before: use a wider type, or `_CAST` where the low bits
are wanted. A 32-bit color needs an `_UNSIGNED LONG`. `&HFFFF` is 65535. `s = 2.1` stays true for a SINGLE set to 2.1, but a
SINGLE beside a DOUBLE now compares and computes in DOUBLE. A value that may be a fraction needs `\`, `CLNG`, `INT` or `FIX`
to become a whole number. `/` by 0 raises error 11, an infinite result error 6, and a `FOR` no longer rounds its limit.
`AND`, `OR` and `NOT` need `d <> 0` for a fraction, and `_SHL(1, k)` for `2 ^ k`. A `CONST` groups `^` from the left:
`CONST c = 2 ^ 3 ^ 2` was 512 and is 64.
<!-- src: crates\driver\tests\it\numbers\whole.bas; crates\driver\tests\it\numbers\written.bas; tests\frontend\next_numbers_errors.bas -->

An unused label became an error in `next` after release 0.8.0, and it breaks programs that have one. Take the
label out. `qb64rust -w` names them all in a program of the edition `qb64pe` (the lint `unused-label`).
<!-- src: compiler/editions "What the next edition turns on"; compiler/lints "Unused label" -->

UTF-8 strings joined `next` after release 0.6.0. `LEN("é")` is then 2, and `CHR$(196)` is one byte, no
character by itself, where it drew a box line before. `qb64rust -w` names each `CHR$` above 127 (the lint
`chr-above-127`), and `strings = "cp437"` under `[project]` keeps code page 437 strings
([Unicode strings](unicode-strings.md)).
<!-- src: compiler/editions "What the next edition turns on"; compiler/lints "CHR$ of a byte above 127 in a UTF-8 program"; crates\driver\tests\it\editions.rs -->