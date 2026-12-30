# Lints

A lint is a warning about code that compiles but is probably a mistake: a misspelled name, a routine or label
nothing uses, a local variable that hides a shared one or is never set, a SINGLE that holds a fraction it cannot
hold exactly, and code that can never run.

The pages of this area: [SHARED](../entries/shared.md), [SELECT CASE](../entries/select-case.md),
[$IF](../entries/meta-if.md), [OPTION](../entries/option.md).

## When lints are given

The lints run after the whole program has been checked, and only when it has no errors. A lint is an ordinary
warning: the compiler prints it only with `-w`, and the editor shows it. It never counts as an error, never changes
the exit status, and never changes the program that is built.
<!-- src: compiler/lints "When lints run" -->

Each lint has a code. Five of QB64Rust's own fifteen warn only about the file being compiled, not about a file it
includes with `$INCLUDE` or a module it imports; `undeclared-utf8`, `pds-function`, `never-set`, `single-fraction`, `sets-clock`, `chr-above-127`, `hides-standard-module`, `gosub-no-return`, `power-chain` and `computed-equality` are given for any file. QB64pe's four are given wherever QB64pe gives
them, included files too.
<!-- src: compiler/lints "Codes"; compiler/lints "Only the file being compiled" -->

## The lints

| Code | The warning |
|---|---|
| `used-once` | "`x` is used only once: is it misspelled?", for a variable no declaration made whose name occurs once. Not for a `FOR` counter or a target of `INPUT`, `LINE INPUT` or `READ`, and never with `OPTION _EXPLICIT` |
| `unused-procedure` | "SUB `s` is never called", for a SUB or FUNCTION no statement calls or names. A `DECLARE` line is no call. Not for `SUB _GL`, a routine of a `DECLARE LIBRARY` block, or a test SUB |
| `unused-label` | "label `done` is never used", for a named label nothing names. Not for a line number. A label such as `cities.Clear`, where `cities` is a list, gets a message that says to write it on a line of its own. In the edition `next` it is an error, and `[lints]` does not turn it off ([Editions](editions.md)) |
| `hides-shared` | "this `n` is a new local variable, which hides the `DIM SHARED` one of the main module", for a `DIM` or `REDIM` in a procedure, also of another type under the plain name; "a new local array" for an array of another type than the `DIM SHARED` one |
| `unreachable` | "this code is never run: no label follows the GOTO on line 1", once, at the first statement after `GOTO`, `END`, `SYSTEM`, `STOP`, an `EXIT`, `RETURN`, `RESUME` or `RUN`, with no label between |
| `undeclared-utf8` | "this file looks like UTF-8 but is read as code page 437, so `─` is 3 characters in the program", once per file, at the first string or `DATA` item with a byte above 127, for a file that declares no encoding ([$ENCODING](../entries/meta-encoding.md)) |
| `pds-function` | "`CURDIR$` is a BASIC PDS 7.1 function that QB64 does not have: here it is a variable that is never set, so it is always `""`", at each use of `CURDIR$`, `DIR$`, `STACK` or `SAVEPOINT` with no argument, unless the program declares or sets the variable. Such a name gets no `used-once` |
| `never-set` | "`n` is never set, so it is always 0", once, at the first read of a variable of a SUB or FUNCTION that nothing sets. It goes on with "is the shared array `n()` meant?" when a `DIM SHARED` array has the name. Not for a parameter, an array, a fixed-length string or a record |
| `single-fraction` | "`s!` is a SINGLE set to .3 on line 4, which a SINGLE cannot hold exactly: this product, rounded to an integer, can differ from the same product with .3 written out, which is a DOUBLE; …", where the variable is a factor of a product stored in an integer. `.5`, which a SINGLE holds exactly, is not reported, nor is a variable that an assignment computes with an operator or that a `FOR` counts |
| `sets-clock` | "`TIME$ =` does nothing in QB64: it does not change the computer's clock, so `TIME$` and `TIMER` still give the computer's time. To time something, keep `TIMER` in a variable and subtract", and the same for `DATE$ =`, at each statement that sets the clock. In QB 4.5 it set the computer's clock; QB64pe builds it to do nothing, with no message ([DATE$](../entries/date-str.md), [TIME$](../entries/time-str.md)) |
| `chr-above-127` | "`CHR$(196)` is one byte, which is no character by itself in a UTF-8 string: in code page 437 it is `─`, U+2500, which `Text.Char$(9472)` gives", at each `CHR$` of a constant from 128 to 255, by number or by a `CONST`'s name, in a program whose strings are UTF-8 ([Unicode strings](unicode-strings.md), [CHR$](../entries/chr-str.md)). Not for a value known only at run time, nor in a program whose strings are code page 437 |
| `hides-standard-module` | "`Text` is the file `text.bas`, so the standard module `Text` is not used: name the file with `FROM` to say it is meant", at the module's name in an `IMPORT` line that names no file and finds a file of the program's own with a standard module's name ([Modules](modules.md)). A line with `FROM` and a file gets none |
| `gosub-no-return` | "the GOSUB routine `crsr` can reach the END SUB on line 27, by the GOTO on line 23, without a RETURN: …", at the label of a [GOSUB](../entries/gosub.md) routine in a SUB or FUNCTION from which a path leads out of the procedure with no `RETURN`. The `GOSUB` then stays pending, and the caller's next `RETURN` can stop with "RETURN without GOSUB". To mend it, let the routine set a flag and `RETURN`, and make the jump after the `GOSUB`. A condition is taken to go either way, so lines that run both in line and by `GOSUB`, with a flag that chooses the `RETURN`, are reported too |
| `power-chain` | "BASIC computes a chain of `^` from the left, unlike Python and mathematics: write `(2 ^ 3) ^ 2` to say so, or `2 ^ (3 ^ 2)`", for two or more `^` in a row without parentheses. Only in [the edition `next`](editions.md), where a `CONST` groups from the left too |
| `computed-equality` | "a computed fraction is seldom exactly equal to another number: to ask whether they are nearly equal, write `ABS((x + y) - .3) < .000001`", at an `=` or `<>` between two numbers with a fraction on one side that an operator or a function such as `SQR` computes. For `<>` it says "to ask whether they differ" and shows `>= .000001`. Not for a variable compared with a number, as in `s = 2.1`, nor against a whole number written out, as in `x - y = 0`. Only in the edition `next` |
| `unused-variable`, `empty-select`, `duplicate-const`, `debug-incompatible` | QB64pe's own warnings: "Unused variable", "Empty SELECT CASE block", "Duplicate constant definition" and "Feature incompatible with $DEBUG mode", where `qb64pe -w` gives them |
<!-- src: compiler/lints "Codes"; compiler/lints "Name used once"; compiler/lints "Unused procedure"; compiler/lints "Unused label"; compiler/lints "Local hiding a shared variable"; compiler/lints "Unreachable code"; compiler/lints "A BASIC PDS 7.1 function read as a variable"; compiler/lints "A local variable that is never set"; compiler/lints "A SINGLE that holds a fraction"; compiler/lints "A statement that sets the clock"; compiler/lints "CHR$ of a byte above 127 in a UTF-8 program"; compiler/lints "A file that hides a standard module"; compiler/lints "A GOSUB routine that can leave without RETURN"; tests\frontend\lints_next_warnings_next.bas; compiler/lints "QB64pe's warnings" -->

A variable gets at most one of `used-once` and "Unused variable". Where QB64pe's rule reports it, the warning is
"Unused variable".
<!-- src: compiler/lints "One warning per variable" -->

A `$IF` line between a leaving statement and the next ends an `unreachable` stretch, as a label does, and a name used
in a `$IF` branch the compile skips counts as used. `RUN file$` starts no `unreachable` stretch, since a handler can go
on after it.
<!-- src: compiler/lints "Code that may run after all"; compiler/lints "Names used in a skipped branch" -->

## Turning lints off

Every lint is on unless the program's settings file says otherwise. The `[lints]` table of `qb64rust.toml`, the file
that also holds the fixes ([Fixes](fixes.md)), holds `all = true` or `false` and `<code> = true` or `false`, which
overrides `all`. A lint that is off gives no warning, with `-w` or in the editor:
<!-- src: compiler/lints "Lints table of the settings file" -->

```toml
[lints]
used-once = false
```

On the command line, `--lints on` or `--lints off` replaces the file's whole set, and each `--lint <code>=on` or
`--lint <code>=off` then sets one lint. An unknown code or value, on the command line or in the file, is an error
that names the known codes.
<!-- src: compiler/lints "Command-line lints"; compiler/lints "A bad lints table" -->

`qb64rust --report warnings` counts every lint's warnings, whatever the `[lints]` table says.
<!-- src: compiler/lints "The warning report counts every lint" -->
