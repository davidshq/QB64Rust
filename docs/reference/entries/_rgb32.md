# _RGB32

`_RGB32(red, green, blue)` makes a 32-bit color, and `_RGBA32` one with an alpha: `_RGB32(255, 128, 0)` is orange,
`&HFFFF8000`.

## Syntax

```text
color~& = _RGB32(red, green, blue)
color~& = _RGBA32(red, green, blue, alpha)
color~& = _RGB32(gray)
color~& = _RGB32(gray, alpha)
```

## Result

An `_UNSIGNED LONG`.

## Behavior

The color is `&HAARRGGBB`: `_RGB32` gives an alpha of 255, `_RGBA32` the one given. `_RGB32(n)` with one argument is
the gray of `n`.
<!-- src: language/images "The colour functions"; tests\reference\examples\_rgb32_1 -->

With two arguments, `_RGB32(gray, alpha)` is that gray with that alpha: `_RGB32(5, 6)` is `&H06050505`.
<!-- src: verification\v31_a_colours -->

Each part takes 0 to 255. A value outside is clipped: `_RGB32(300, -5, 128)` is `&HFFFF0080`, and an alpha of
300 is 255. A fraction is rounded to the nearest whole number, a half to the even one: `_RGB32(1.6, 2.4, 2.5)` is
`&HFF020202`.
<!-- src: verification\v82_q1_color_ranges -->

Kept in a `LONG`, a color with an alpha of 128 or more becomes a negative number: opaque red is -65536. `POINT` of
a pixel of that color gives the `_UNSIGNED LONG` 4294901760, so it is not equal to the `LONG`. Keep a color in an
`_UNSIGNED LONG`.
<!-- src: tests\reference\examples\_rgb32_2 -->

## Availability

<!-- begin generated: availability -->
Supported. All 16 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_rgb32_1 -->
```qb64
c~& = _RGB32(255, 128, 0)
PRINT HEX$(c~&)
PRINT HEX$(_RGBA32(255, 128, 0, 64))
PRINT HEX$(_RGB32(5))
END
```

Output:

```text
FFFF8000
40FF8000
FF050505

Press any key to continue
```
<!-- end generated -->

<!-- begin generated: example:_rgb32_2 -->
```qb64
DIM img AS LONG, signed AS LONG, unsigned AS _UNSIGNED LONG
img = _NEWIMAGE(4, 4, 32)
_DEST img: _SOURCE img
PSET (1, 1), _RGB32(255, 0, 0)
_DEST _CONSOLE
signed = _RGB32(255, 0, 0)
unsigned = _RGB32(255, 0, 0)
PRINT signed; unsigned
PRINT POINT(1, 1) = signed; POINT(1, 1) = unsigned
END
```

Output:

```text
-65536  4294901760 
 0 -1 

Press any key to continue
```
<!-- end generated -->

## See also

[`_RED32`](_red32.md), [`_RGB`](_rgb.md), [`_HSB32`](_hsb32.md), [`POINT`](point.md).
