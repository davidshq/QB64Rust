# PAINT

`PAINT (x, y), color, border` fills an area with a color, from a point outward until it meets the border color.

## Syntax

```text
PAINT [STEP](x, y)[, [color][, [border][, background$]]]
```

## Behavior

After a box is drawn in color 9, `PAINT (10, 10), 14, 9` fills its inside with 14 and leaves the border and the
outside alone.
<!-- src: language/screen-output "Drawing statements"; tests\reference\examples\paint_1 -->

With the border left out, the fill color is the border: `PAINT (5, 5), 9` inside a box of 9 fills it. A start on a
pixel of the border paints nothing. `STEP` makes the point relative to the last one drawn.
<!-- src: verification\v82_s6_newimage_paint; read: libqb\internal\c\libqb\src\drawing.cpp:808-820 -->

A string in place of the color is a tile, repeated over the area. Its columns follow `x MOD` its width and its rows
`y MOD` the number of rows. How the bytes make pixels depends on the mode:

| Mode | A row of the tile |
|---|---|
| 2 | One byte, 8 pixels of a bit each, the high bit at the left |
| 1 | One byte, 4 pixels of two bits each, the high bits at the left |
| 13 | One byte, the color of every pixel of the row |
| 7 to 12, 256 and 32 | Four bytes, 8 pixels, one byte per bit plane: the first gives bit 0 of each pixel's color, the fourth bit 3. A last row that is short is filled with zeros |
<!-- src: verification\v82_s6_newimage_paint; read: libqb\internal\c\libqb\src\drawing.cpp:845-896 -->

A tile may have any number of rows, each painted as given. QB64pe kept 64 rows per column, so a longer tile
overlapped the next column or wrote past its array (`DIVERGENCES-QB64PE.md` D-098). QuickBASIC 4.5 raises error 5
for a tile of more than 64 bytes (`DIVERGENCES-QB45.md` Q-068).
<!-- src: verification\v90_a4_paint_long_tile; verification\qb45\q45_paint_long_tile -->


## Errors

- An empty tile string, and `PAINT` with a color on a text screen, raise error 5, "Illegal function call". With a
  tile, `PAINT` on a text screen raises no error.
  <!-- src: verification\v82_s6_newimage_paint; read: libqb\internal\c\libqb\src\drawing.cpp:915-918; read: libqb\internal\c\libqb\src\drawing.cpp:785-788 -->
- `PAINT` raises error 7, "Out of memory", when there is no memory for its lists of pixels. They grow as the area
  needs. QB64pe's lists held 65,536 pixels each, and `PAINT` wrote past them (`DIVERGENCES-QB64PE.md` D-113).
  <!-- src: read: libqb\internal\c\libqb\src\drawing.cpp:562-602 -->
- A form QB64pe rejects is a compile error, for example:
  - `PAINT (1, 2), 3, t`: "argument 4 of `PAINT` needs a number".
  - `PAINT (1, 2), 3, 4, 5`: "argument 5 of `PAINT` needs a string".
  - `PAINT (1, 2), 3, 4, t, 5`: "this `PAINT` statement matches none of its forms".
  <!-- src: language/screen-output "Drawing statements"; verification\v27_x12_paint_border_string; verification\v27_x13_paint_tile_number; verification\v27_x46_paint_five -->

## Availability

<!-- begin generated: availability -->
Supported. All 28 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:paint_1 -->
```qb64
img& = _NEWIMAGE(40, 30, 256)
_DEST img&: _SOURCE img&
LINE (5, 5)-(25, 20), 9, B
PAINT (10, 10), 14, 9
_DEST _CONSOLE
PRINT "Inside:"; POINT(10, 10); "border:"; POINT(5, 5); "outside:"; POINT(30, 25)
END
```

Output:

```text
Inside: 14 border: 9 outside: 0 

Press any key to continue
```
<!-- end generated -->

## See also

[`LINE`](line.md), [`CIRCLE`](circle.md), [`DRAW`](draw.md).
