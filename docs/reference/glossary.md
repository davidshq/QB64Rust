# Glossary of BASIC terms

The words this reference uses for the parts of a BASIC program, for readers new to BASIC. Each entry says what
the term means here and links to the page or chapter with the rules. The compiler's own terms (the front end,
the lowering, the runtime) are in the project's glossary, `docs\GLOSSARY.md`.

## A to C

**Argument.** A value given to a procedure or a built-in word when it is called. In `LEFT$(a$, 3)` the arguments
are `a$` and `3`. Compare *parameter*. See [Procedures](chapters/procedures.md).

**Array.** A variable that holds many values of one type, picked out by one or more numbers, the *subscripts*.
`DIM scores(1 TO 10) AS INTEGER` makes an array of ten integers. See [`DIM`](entries/dim.md) and
[Arrays and user types](chapters/arrays-and-types.md).

**Bitwise operator.** `AND`, `OR`, `XOR`, `NOT`, `EQV` and `IMP` work on each bit of whole numbers. Because
*true* is -1 (every bit set) and *false* is 0, the same operators also combine conditions. See
[`AND`](entries/and.md).

**Block.** Lines that belong together between an opening and a closing word, such as `IF` … `END IF`, `FOR` …
`NEXT`, `DO` … `LOOP` or `SUB` … `END SUB`. See [Control flow](chapters/control-flow.md).

**Built-in.** A word the language itself provides, such as `PRINT` or `LEN`, as opposed to a procedure the
program defines. See [Built-in functions](chapters/builtin-functions.md) and
[Built-in statements](chapters/builtin-statements.md).

**By reference, by value.** A variable written plainly as an argument, of exactly the parameter's type, is passed
by reference: when the procedure changes its parameter, the caller's variable changes too. Anything else is passed
as a copy, by value, so the caller's variable stays as it was. Putting a variable in parentheses, as in
`CALL Bump((n))`, makes a copy. See [Procedures](chapters/procedures.md).

**Comment.** Text the compiler ignores, for the reader. It starts with an apostrophe `'` or with
[`REM`](entries/rem.md) and runs to the end of the line.

**Compile time, run time.** Compile time is when the compiler reads the program and turns it into an executable.
Run time is when that executable runs. A *compile error* stops the build. A *run-time error* happens while the
program runs, and the program can catch it (*error trapping*).

**Concatenation.** Joining strings end to end with `+`: `"ab" + "cd"` gives `"abcd"`.

**Condition.** An expression whose value decides what runs next, as in `IF x > 3 THEN`. Any value other than 0
counts as true.

**Console.** The text window of a program run from a command line. [`$CONSOLE`](entries/meta-console.md) gives a
program one. See [The console and the window](chapters/console-and-window.md).

**Constant.** A name for a value that never changes, made with [`CONST`](entries/const.md). Some constants are
built in. See [Constants](chapters/constants.md) and [The auto-included constants](appendix-constants.md).

## D to H

**Declaration.** A statement that makes a name known before its use, with its type: [`DIM`](entries/dim.md),
[`CONST`](entries/const.md), [`DECLARE`](entries/declare.md), [`TYPE`](entries/type.md).

**Default type.** The type a variable gets when its name has no suffix and no `AS` clause. It is `SINGLE` unless
a [`DEFINT`](entries/defint.md)-style statement or [`_DEFINE`](entries/_define.md) says otherwise. See
[Default types](chapters/default-types.md).

**Dynamic array, static array.** A static array has constant bounds and keeps its size for the whole program. A
dynamic array's size is set when its `DIM` runs, and [`REDIM`](entries/redim.md) can change it. See
[`$DYNAMIC`](entries/meta-dynamic.md) and [`$STATIC`](entries/meta-static.md).

**Element.** One value of an array, such as `scores(3)`.

**Error code.** The number of a run-time error, given by [`ERR`](entries/err.md). See
[Run-time errors](appendix-errors.md).

**Error trapping.** Catching a run-time error so the program can carry on, with
[`ON ERROR`](entries/on-error.md) and [`RESUME`](entries/resume.md). See
[Handling errors](chapters/error-handling.md).

**Event trapping.** Running a routine when something happens, such as a key press or a timer tick, with
`ON KEY`, `ON TIMER` and their kin. See [Events](chapters/events.md).

**Expression.** Anything that has a value: a literal, a variable, a function call, or these joined by operators,
such as `(a + 1) * 2`.

**File number.** The number a program gives a file when it opens it, as in `OPEN "data.txt" FOR INPUT AS #1`.
Later statements name the file by that number. [`FREEFILE`](entries/freefile.md) gives one not in use. See
[Files](chapters/file-io.md).

**Fixed-length string.** A string that always holds the same number of characters, declared `STRING * n`. See
[Fixed-length strings](chapters/fixed-length-strings.md).

**Function.** A procedure that returns a value and is used inside an expression, defined with
[`FUNCTION`](entries/function.md). Compare *SUB*.

**Handle.** A number the runtime gives for something it made, such as an image from
[`_NEWIMAGE`](entries/_newimage.md) or a sound from [`_SNDOPEN`](entries/_sndopen.md). The program passes the
handle back to name the thing, and frees it when done. See [Images](chapters/images.md).

## I to O

**Identifier, name.** The name of a variable, constant, procedure, label or type. See
[The program's text](chapters/pipeline.md).

**Keyword.** A word the language reserves, such as `PRINT` or `FOR`. A program cannot use it as a name. See
[Reserved words](appendix-reserved.md).

**Label, line number.** A name followed by a colon (`Start:`), or a number at the start of a line, that marks a
place `GOTO`, `GOSUB` and `RESTORE` can go to. See [Control flow](chapters/control-flow.md).

**Literal.** A value written out in the program: `42`, `3.5`, `&HFF`, `"hello"`.

**Loop.** Lines that run again and again: a set number of times with `FOR` … `NEXT`, or until a *condition*
says to stop with `DO` … `LOOP`. See [`FOR`](entries/for.md), [`DO`](entries/do.md) and
[Control flow](chapters/control-flow.md).

**Main module.** The part of the program outside every `SUB` and `FUNCTION`. It runs first.

**Metacommand.** A line starting with `$` that tells the compiler how to build the program, rather than doing
something at run time, such as `$CONSOLE`. The ones QuickBASIC already had stand in a comment: `'$DYNAMIC`,
`'$INCLUDE: 'file.bi'`. See [Metacommands](appendix-metacommands.md).

**Operator.** A symbol or word that combines values: `+`, `-`, `*`, `/`, `\`, `^`, `MOD`, the comparisons `=`,
`<>`, `<`, `>`, `<=`, `>=`, and the *bitwise operators*. See
[The order of evaluation](chapters/evaluation-order.md).

## P to S

**Page.** One of several screens a screen mode keeps in memory. The program can draw on one page while another is
shown. See [`SCREEN`](entries/screen.md) and [`PCOPY`](entries/pcopy.md).

**Palette.** The table that maps a color number to the color shown, in the screen modes of 256 colors or fewer.
See [`PALETTE`](entries/palette.md).

**Parameter.** A name in a procedure's heading that stands for an argument the caller passes, such as `n` in
`SUB Bump (n AS INTEGER)`. Compare *argument*.

**Pixel.** One dot of a graphics screen. A pixel is found by two numbers, x across from the left edge and y down
from the top, both counted from 0. See [`SCREEN`](entries/screen.md) and [`_NEWIMAGE`](entries/_newimage.md).

**Prefix.** The underscore that starts QB64's own words, such as `_NEWIMAGE`, so that they do not clash with the
names of older programs. It cannot be left out: [`$NOPREFIX`](entries/meta-noprefix.md), which allowed that in
older versions of QB64, does not compile.

**Procedure.** A named piece of the program that can be called from elsewhere: a *SUB* or a *function*. See
[Procedures](chapters/procedures.md).

**Record.** A fixed-size block of data in a random-access file, often one variable of a *user type*. See
[Binary and random files](chapters/record-files.md).

**Scope.** Where in the program a name can be used. A variable of the main module is not seen inside a `SUB`
unless it is [`SHARED`](entries/shared.md). See [Procedures](chapters/procedures.md).

**Screen mode.** The kind of display set by [`SCREEN`](entries/screen.md): `SCREEN 0` shows text only; the
others draw pixels, each with its own size and number of colors. See [The screen](chapters/screen-output.md).

**Statement.** One instruction, such as `PRINT x` or `x = 5`. A colon `:` separates statements on one line.

**String.** A piece of text. A string literal is written in double quotes. See [`STRING`](entries/string.md).

**SUB.** A procedure that does something and returns no value, defined with [`SUB`](entries/sub.md) and run with
[`CALL`](entries/call.md) or by writing its name.

**Subscript.** The number in parentheses that picks an element of an array, such as the `3` in `scores(3)`.

**Suffix.** A character at the end of a name that gives its type: `%` for `INTEGER`, `&` for `LONG`, `!` for
`SINGLE`, `#` for `DOUBLE`, `$` for `STRING`, and others. See [Types](appendix-types.md).

## T to Z

**True and false.** A comparison gives -1 when it is true and 0 when it is false. A condition treats any value
other than 0 as true.

**Type.** The kind of value a variable holds, and so its size and range: `INTEGER`, `LONG`, `SINGLE`, `DOUBLE`,
`STRING`, `_INTEGER64` and others. See [Types](appendix-types.md) and [Numbers](chapters/numeric-semantics.md).

**Unsigned.** A whole-number type with no negative values, which reaches twice as high instead. See
[`_UNSIGNED`](entries/_unsigned.md).

**User type.** A type the program defines with [`TYPE`](entries/type.md) … `END TYPE`, made of named fields of
other types. See [Arrays and user types](chapters/arrays-and-types.md).

**Variable.** A name for a place that holds a value the program can change, as in `count = count + 1`.
