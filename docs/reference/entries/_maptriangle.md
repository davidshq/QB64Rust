# _MAPTRIANGLE

`_MAPTRIANGLE` copies a triangle of one image onto a triangle of another, stretching it to fit.

## Syntax

```text
_MAPTRIANGLE [{_CLOCKWISE|_ANTICLOCKWISE}] [_SEAMLESS] (sx1, sy1)-(sx2, sy2)-(sx3, sy3)[, source]
    TO (dx1, dy1[, dz1])-(dx2, dy2[, dz2])-(dx3, dy3[, dz3])[, [destination][, {_SMOOTH|_SMOOTHSHRUNK|_SMOOTHSTRETCHED}]]
```

## Arguments

- `(sx1, sy1)` to `(sx3, sy3)`: the corners of the triangle in the source image.
- `(dx1, dy1)` to `(dx3, dy3)`: the corners of the triangle in the destination. With a third coordinate `dz` on each
  corner, it is the 3-D form.

## Behavior

The 2-D form maps the triangle of the source onto that of the destination: the inside of the destination's triangle
takes the source's pixels, and the rest is untouched.
<!-- src: language/images "Drawing between images"; tests\reference\examples\_maptriangle_1 -->

With the destination left out, it draws on `_DEST`. Source corners outside the source image repeat the image: on a
4 by 4 image, the source points 4 to 7 take the pixels of 0 to 3.
<!-- src: verification\v82_s7_maptriangle -->

`_SEAMLESS` draws the triangle without the pixels of its right and bottom edges. A triangle with sides of 10 pixels
covers 55 pixels, and 45 with `_SEAMLESS`. A 10 by 10 square drawn as two triangles covers 100 pixels, and 81, 9 by
9, with `_SEAMLESS`.
<!-- src: verification\v82_s7_maptriangle -->

The 3-D form compiles to QB64pe's call; no test runs it, since it draws with OpenGL.
<!-- src: language/images "Image built-ins that no test runs" -->

## Errors

- A form QB64pe rejects is a compile error, for example:
  - Two points before `TO`, as in `_MAPTRIANGLE (0, 0)-(9, 0), img TO (10, 10)-(50, 10)-(10, 50)`: "this
    `_MAPTRIANGLE` statement matches none of its forms".
  - `_MAPTRIANGLE (0, 0)-(9, 0)-(0, 9), img`: "this `_MAPTRIANGLE` statement matches none of its forms".
  <!-- src: language/images "Forms of the image built-ins"; verification\v31_x72_maptriangle_two_points; verification\v31_x73_maptriangle_no_to -->

## Availability

<!-- begin generated: availability -->
Supported. All 16 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_maptriangle_1 -->
```qb64
src& = _NEWIMAGE(10, 10, 32)
_DEST src&: CLS , _RGB32(0, 0, 255)
dst& = _NEWIMAGE(20, 20, 32)
_MAPTRIANGLE (0, 0)-(9, 0)-(0, 9), src& TO(0, 0)-(19, 0)-(0, 19), dst&
_SOURCE dst&
_DEST _CONSOLE
PRINT HEX$(POINT(2, 2)); " "; HEX$(POINT(18, 18))
END
```

Output:

```text
FF0000FF 0

Press any key to continue
```
<!-- end generated -->

## See also

[`_PUTIMAGE`](_putimage.md).
