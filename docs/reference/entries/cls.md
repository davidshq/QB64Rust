# CLS

`CLS` clears the screen, or the text or graphics viewport, and puts the cursor at the top left.

## Syntax

<!-- begin generated: syntax -->
```text
CLS [method%][, bgColor&][, dest&]
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Behavior

After `CLS`, the screen is empty and the cursor is at row 1.
<!-- src: language/screen-output "Text-screen statements"; tests\reference\examples\cls_1 -->

`CLS` is compiled in every form QB64pe accepts, with its arguments, and changes the screen as its program does.
<!-- src: language/screen-output "Text-screen statements" -->

What each method clears:

| Form | On a text screen | On a graphics screen |
|---|---|---|
| `CLS` | The `VIEW PRINT` rows and the bottom row | The `VIEW` area, or the whole image without a `VIEW` |
| `CLS 0` | The whole screen | The whole image |
| `CLS 1` | Nothing | The `VIEW` area, or the whole image without a `VIEW` |
| `CLS 2` | The `VIEW PRINT` rows | The pixel rows of the `VIEW PRINT` rows, across the whole width |
<!-- src: verification\v82_c1_cls_methods; read: libqb\internal\c\libqb-cpp\text-output.cpp:1148-1293 -->

Every method puts the text cursor at the top row of the `VIEW PRINT` area, column 1. `CLS`, `CLS 0` and `CLS 1`
on a graphics screen put the graphics cursor in the middle of the `VIEW` area; `CLS 2` leaves it. Every method
sets `DRAW`'s angle and scale back.
<!-- src: verification\v82_c1_cls_methods; read: libqb\internal\c\libqb-cpp\text-output.cpp:1133-1139 -->

The second argument is the color to clear with; without it, the background color. On a text screen it is the
background of the cleared cells: after `CLS , 1` their attribute is 23, light grey (7) on blue (1). On a 32-bit image the color
is written as it is, alpha included: `CLS , _RGBA32(10, 20, 30, 0)` leaves the pixels `&H000A141E`.
<!-- src: verification\v82_c1_cls_methods -->

The third argument is the image to clear. `CLS 0, 7, img&` clears `img&` and leaves `_DEST` as it was.
<!-- src: verification\v82_c1_cls_methods; read: libqb\internal\c\libqb-cpp\text-output.cpp:1084-1096 -->

On the console, every form clears the whole console.
<!-- src: read: libqb\internal\c\libqb-cpp\text-output.cpp:1105-1116 -->

## Errors

- A form QB64pe rejects is a compile error, for example:
  - `CLS 1, 2, 3, 4`: "this `CLS` statement matches none of its forms".
  <!-- src: language/screen-output "Text-screen statements"; verification\v27_x37_cls_four -->
- A method other than 0, 1 or 2 raises error 5, and so does a color above the image's last color, such as
  `CLS 0, 256` on a 256-color image.
  <!-- src: verification\v82_c1_cls_methods -->

## Availability

<!-- begin generated: availability -->
Supported. All 24 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:cls_1 -->
```qb64
img& = _NEWIMAGE(80, 25, 0)
_DEST img&: _SOURCE img&
PRINT "This line is cleared."
CLS
r = CSRLIN
_DEST _CONSOLE
PRINT "After CLS, row 1 holds ["; RowText$(1); "] and the cursor is at row"; r
END

FUNCTION RowText$ (r)
    t$ = ""
    FOR c = 1 TO 30
        t$ = t$ + CHR$(SCREEN(r, c))
    NEXT c
    RowText$ = RTRIM$(t$)
END FUNCTION
```

Output:

```text
After CLS, row 1 holds [] and the cursor is at row 1 

Press any key to continue
```
<!-- end generated -->

## See also

[`LOCATE`](locate.md), [`COLOR`](color.md), [`VIEW PRINT`](view-print.md).
