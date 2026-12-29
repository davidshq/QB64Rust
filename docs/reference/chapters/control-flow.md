# Control flow

Blocks choose and repeat: `IF`, `SELECT CASE`, `FOR`, `DO` and `WHILE`. Jumps go to a label of the same body with
`GOTO`, `GOSUB` and `ON`. `END`, `SYSTEM`, `STOP` and `RUN` end or restart the program.

The pages of this area: [IF](../entries/if.md), [SELECT CASE](../entries/select-case.md), [FOR](../entries/for.md),
[DO](../entries/do.md), [WHILE](../entries/while.md), [EXIT](../entries/exit.md),
[_CONTINUE](../entries/_continue.md), [GOTO](../entries/goto.md), [GOSUB](../entries/gosub.md),
[ON](../entries/on.md), [END](../entries/end.md), [SYSTEM](../entries/system.md), [STOP](../entries/stop.md),
[RUN](../entries/run.md).

## Conditions

A condition is true when its value is not 0. A string condition is a compile error.
<!-- src: language/control-flow "IF"; language/control-flow "DO and WHILE loops" -->

`SELECT CASE` runs the first `CASE` with a matching item; `SELECT EVERYCASE` runs every one. An item is a value, a
range `a TO b` or a comparison `IS op v`, compared with the selector as QB64pe compares them.
<!-- src: language/control-flow "SELECT CASE"; language/control-flow "SELECT EVERYCASE"; tests\reference\examples\select-case_1 -->

## Loops

A `FOR` loop computes its start, limit and step once, and runs while the variable has not passed the limit: a loop
from 5 to 1 does not run. Its test uses a type wider than the variable, as QB64pe's does.
<!-- src: language/control-flow "FOR loops"; tests\reference\examples\for_1 -->

In the edition `next`, a whole-number counter is compared with the limit by value, a fraction too. The loop ends at the last
value of the counter's type, and a step of 0 raises error 5 ([`FOR`](../entries/for.md)).
<!-- src: crates\driver\tests\it\numbers\for.bas -->

With the language extension `DIMINIT`, `FOR i AS INTEGER = 1 TO 3` declares its counter, which is known only
inside that loop.
<!-- src: language/control-flow "A FOR line that declares its counter"; language/control-flow "The scope of a declared FOR counter" -->

`EXIT FOR`, `EXIT DO` and `EXIT WHILE` leave the innermost loop of that kind; `_CONTINUE` goes on with the next pass
of the innermost loop, its step and test included.
<!-- src: language/control-flow "EXIT from loops"; language/control-flow "_CONTINUE" -->

## Labels and jumps

A label, or a line number, belongs to the body it stands in: the main module or one procedure. A jump to a label of
another body is a compile error.
<!-- src: language/control-flow "Labels per body"; language/control-flow "Line numbers" -->

The program has one stack of pending `GOSUB`s. `RETURN` with none pending raises error 3.
<!-- src: language/control-flow "GOSUB and RETURN" -->

`ON n GOTO` and `ON n GOSUB` go to the n-th label, and on with the next statement for 0 or an `n` past the list; a
negative `n` raises error 5.
<!-- src: language/control-flow "ON GOTO and ON GOSUB" -->

With the language extension `RETURNVALUE`, which the edition `next` turns on, `GOSUB`, `ON n GOSUB` and `RETURN`
in the main module are compile errors that say to write a SUB and call it. `RETURN` in a SUB or FUNCTION then
leaves it, a FUNCTION's with its result ([Procedures](procedures.md#return-and-several-results)). `GOTO` and
`ON n GOTO` are unchanged.
<!-- src: tests\frontend\returnvalue_gosub_errors.bas; tests\frontend\returnvalue_check.bas -->

## Ending and starting again

`END n` and `SYSTEM n` end the program with exit code `n`. `STOP` ends it as `SYSTEM` does.
<!-- src: language/control-flow "END and SYSTEM with an exit code"; language/control-flow "STOP" -->

`RUN` starts the program again from its first line, or from a label of the main module, after resetting the screen and
clearing every variable as `CLEAR` does.
<!-- src: language/control-flow "RUN" -->
