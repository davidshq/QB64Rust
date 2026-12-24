# Conventional memory

QuickBASIC programs reach memory by segment and offset with `DEF SEG`, `PEEK`, `POKE`, `VARPTR` and `VARSEG`. QB64Rust
emulates that memory, so such a program finds its variables where QB64pe's does.

The pages of this area: [DEF SEG](../entries/def-seg.md), [PEEK](../entries/peek.md), [POKE](../entries/poke.md),
[VARPTR](../entries/varptr.md), [VARSEG](../entries/varseg.md), [VARPTR$](../entries/varptr-str.md),
[SADD](../entries/sadd.md), [BLOAD](../entries/bload.md), [BSAVE](../entries/bsave.md),
[ABSOLUTE](../entries/absolute.md), [INP](../entries/inp.md), [OUT](../entries/out.md), [WAIT](../entries/wait.md).

## What lives there

A variable or array that `VARPTR`, `VARSEG`, `SADD` or `VARPTR$` names anywhere in the program lives in libqb's
emulated conventional memory, in QB64pe's order and sizes. `PEEK` and `POKE` through its address reach its bytes.
<!-- src: language/conventional-memory "Variables in conventional memory"; language/conventional-memory "Arrays in conventional memory"; tests\corpus\slice\s158_varptr_strings -->

A static array is placed in the order of its `DIM`, each rounded up to 16 bytes; a dynamic one at each allocation.
<!-- src: language/conventional-memory "Arrays in conventional memory"; tests\corpus\slice\s73_conventional_arrays -->

A procedure's variables are placed there too when their address is taken, and so is the argument of every call to a
parameter whose address is taken.
<!-- src: language/conventional-memory "A procedure's variables in conventional memory"; language/conventional-memory "Parameters whose address is taken" -->

The strings there share 64 KB with the other variables. When a variable needs the room of freed strings, QB64Rust gives
it back; QB64pe ends the program with "Out of memory" (`DIVERGENCES-QB64PE.md` D-125). A variable larger than all the
room left, such as a `STRING * 70000`, ends the program with "Out of memory"; QB64pe's program crashes (D-126).
<!-- src: language/conventional-memory "Room in conventional memory"; D-125; D-126 -->

## The screen

In `SCREEN 0` the text is at segment `&HB800`, as on a PC's color text screen. Each cell is two bytes, the character
and then its color (`COLOR 14, 1` gives `&H1E`), row by row from the top left: in 80 columns, row 2 column 3 is at
offset 164. A `POKE` there changes what `SCREEN(row, column)` and `SCREEN(row, column, 1)` give.
<!-- src: verification\v82_s2_screen_memory; tests\corpus\screen\d20_bload_text_memory; read: libqb\internal\c\libqb\src\screen.cpp:950-981 -->

The pages of `SCREEN 0` follow each other there: 4096 bytes apart in 80 by 25, 2048 in 40 by 25, and one page's
size otherwise (8000 bytes in 80 by 50). Up to 8 pages are there, at most 64 KB in all.
<!-- src: verification\v82_s2_screen_memory; read: libqb\internal\c\libqb\src\screen.cpp:950-981 -->

In `SCREEN 13` the pixels are at segment `&HA000`, one byte each, 320 to a row: `PEEK(320)` is the color of the
pixel at (0, 1), and a `POKE` there draws. The other graphics modes keep their pixels elsewhere: in `SCREEN 12`, a
`PSET` changes nothing at `&HA000`.
<!-- src: verification\v82_s2_screen_memory; read: libqb\internal\c\libqb\src\screen.cpp:654 -->

## Ports and machine code

`INP`, `OUT` and `WAIT` reach the ports libqb emulates: the palette, the keyboard and the display status. `CALL
ABSOLUTE` runs 16-bit machine code through libqb's emulator.
<!-- src: language/conventional-memory "INP, OUT and WAIT"; language/conventional-memory "CALL ABSOLUTE"; tests\reference\examples\absolute_1 -->
