# DRAW

`DRAW` draws with a string of short commands: `"C3 R10 D10"` sets color 3, then draws 10 pixels right and 10 down.

## Syntax

```text
DRAW commands$
```

## Behavior

The commands move from the last point drawn and draw as they go: `C` sets the color, `R`, `L`, `U` and `D` move right,
left, up and down.
<!-- src: language/screen-output "Drawing statements"; tests\reference\examples\draw_1 -->

The pixels are those QB64pe's program draws.
<!-- src: language/screen-output "Drawing statements" -->

The commands, each in upper or lower case. `n` is a number, which may have a fraction or a sign:

| Command | What it does |
|---|---|
| `U n`, `D n`, `L n`, `R n` | Draw `n` units up, down, left or right. Without `n`, 1 unit |
| `E n`, `F n`, `G n`, `H n` | Draw `n` units diagonally: up and right, down and right, down and left, up and left |
| `M x,y` | Draw to the point `x`, `y` |
| `M +x,y`, `M -x,y` | With a sign before `x`, draw `x` units across and `y` units down from the current point |
| `B` | Before a move: move without drawing |
| `N` | Before a move: draw, then go back to where the move started |
| `C n` | Set the color |
| `P fill,border` | Paint from the current point with `fill` up to the color `border`, as `PAINT` does |
| `A n` | Turn the moves that follow: `n` is 0, 1, 2 or 3, for 0, 90, 180 or 270 degrees counterclockwise |
| `TA n` | Turn the moves that follow by `n` degrees counterclockwise; a negative `n` turns clockwise |
| `S n` | Set the scale: a unit is `n` / 4 pixels. `S4` is the start, 1 pixel per unit |
| `X` + `VARPTR$(s$)` | Run the commands in `s$`, then go on |
| `=` + `VARPTR$(v)` | In place of a number: the value of the numeric variable `v` |
<!-- src: verification\v82_b1_draw_commands; read: libqb\internal\c\libqb\src\draw.cpp:40-200; read: libqb\internal\c\libqb\src\draw.cpp:340-640 -->

From (50, 50), `E10` ends at (60, 40), `M+10,-5` at (60, 45), `BM10,10` at (10, 10) with nothing drawn, and
`N R10` draws to (60, 50) but ends at (50, 50). `S8 R10` draws 20 pixels and `R2.5` draws to (52, 50), the end
rounded. Blanks, tabs and `;` between commands are skipped.
<!-- src: verification\v82_b1_draw_commands -->

The color, the angle and the scale stay set for the next `DRAW` on that image. `CLS`, `VIEW` and a change of
`SCREEN` set the angle and the scale back. A graphics statement with a color, such as `PSET (x, y), 9`, sets the
color that `DRAW` uses next.
<!-- src: verification\v82_b1_draw_commands; read: libqb\internal\c\libqb\src\text-output.cpp:1059-1060; read: libqb\internal\c\libqb\src\text-output.cpp:1202-1203; read: libqb\internal\c\libqb\src\drawing.cpp:1407 -->

In `SCREEN` 1 to 13 a turned move follows the mode's aspect ratio, as on a 4:3 monitor: `A1 R10` from (50, 50)
ends at (50, 42) in `SCREEN 13`, at (50, 46) in `SCREEN 2`, and at (50, 40) in `SCREEN 12`. A move that is not
turned is the same in every mode. On a 256-color or 32-bit image a unit is a pixel in every direction.
<!-- src: verification\v82_b2_draw_aspect; read: libqb\internal\c\libqb\src\draw.cpp:272-296 -->

## Errors

- A form QB64pe rejects is a compile error, for example:
  - `DRAW 1`: "`DRAW` needs a string".
  - `DRAW t, k`: "`DRAW` takes 1 argument".
  - `DRAW: l = 1`: "`DRAW` needs its arguments".
  <!-- src: language/screen-output "Drawing statements"; verification\v27_x11_draw_number; verification\v27_x48_draw_two; verification\v27_x60_draw_colon -->
- A command string with an error raises error 5: an unknown command (`Q`), `A4`, `M10` with no comma, `M` alone,
  `C1.5`, `S-1` and `TB`. The commands before the error are drawn, but the graphics cursor stays where it was
  before the `DRAW`. `DRAW` on a text screen raises error 5 too.
  <!-- src: verification\v82_b1_draw_commands -->

## Differences

From QuickBASIC 4.5: at scale 6 (`S6`) some lines end one pixel elsewhere there, so an outline QB 4.5 closes can be
open by one pixel row in QB64Rust, as in QB64pe (`DIVERGENCES-QB45.md` Q-019).
<!-- src: Q-019 -->

From QB64pe: in a string longer than 65,535 characters, the commands after an `X` substring could be lost there, as
it kept the string's length and position in 16 bits. QB64Rust runs the whole string (`DIVERGENCES-QB64PE.md`
D-112).
<!-- src: D-112; tests\libqb\whole\draw.h -->

## Availability

<!-- begin generated: availability -->
Supported. All 6 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:draw_1 -->
```qb64
img& = _NEWIMAGE(40, 30, 256)
_DEST img&: _SOURCE img&
PSET (5, 5), 0
DRAW "C3 R10 D10"
_DEST _CONSOLE
PRINT POINT(10, 5); POINT(15, 5); POINT(15, 10); POINT(15, 15); POINT(5, 15)
END
```

Output:

```text
 3  3  3  3  0 

Press any key to continue
```
<!-- end generated -->

## See also

[`LINE`](line.md), [`PSET`](pset.md).
