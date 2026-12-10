# PSET

`PSET (x, y), color` sets one pixel to a color. `PRESET (x, y)` sets it to the background color when no color is
given.

## Syntax

```text
PSET [STEP](x, y)[, color]
PRESET [STEP](x, y)[, color]
```

## Behavior

`PSET (5, 5), 4` sets the pixel to color 4. Without a color, `PSET` uses the current foreground color and `PRESET` the
background color, 0 by default.
<!-- src: language/screen-output "Drawing statements"; tests\reference\examples\pset_1 -->

`STEP` makes the point relative to the last one drawn.
<!-- src: language/screen-output "Drawing statements" -->

In a palette image only the low bits of the color count, as many as the mode has colors: in the monochrome modes
2 and 11 the color is `color AND 1`, so 5 and -1 draw white and 2 and 256 draw black. In `SCREEN 12` 255 draws
15 and 256 draws 0.
<!-- src: verification\v82_r1_mode_effects; read: libqb\internal\c\libqb-cpp\images.cpp:152-158 -->

The examples draw on an image made with `_NEWIMAGE` and read its pixels back with `POINT`, so that their output is
text.
<!-- src: tests\reference\examples\pset_1 -->

## Errors

- A form QB64pe rejects is a compile error, for example:
  - `CALL PSET(1, 2)`: "this `PSET` statement matches none of its forms".
  - `PSET (1, 2),`: "this `PSET` statement matches none of its forms".
  - `PSET 1, 2`: "this `PSET` statement matches none of its forms".
  <!-- src: language/screen-output "Drawing statements"; verification\v27_x14_call_pset_plain; verification\v27_x20_pset_comma; verification\v27_x36_pset_no_parens -->

## Availability

<!-- begin generated: availability -->
Supported. All 29 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:pset_1 -->
```qb64
img& = _NEWIMAGE(40, 30, 256)
_DEST img&: _SOURCE img&
PSET (5, 5), 4
PRESET (6, 5)
PSET (10, 10), 15: PRESET (10, 10)
_DEST _CONSOLE
PRINT POINT(5, 5); POINT(6, 5); POINT(10, 10); POINT(0, 0)
END
```

Output:

```text
 4  0  0  0 

Press any key to continue
```
<!-- end generated -->

## See also

[`POINT`](point.md), [`LINE`](line.md), [`COLOR`](color.md), [`_DEST`](_dest.md).
