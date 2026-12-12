# _BLEND

`_BLEND` makes drawing on an image mix with what is there by the alpha, and `_DONTBLEND` makes it replace the pixels.
The function `_BLEND` gives whether blending is on.

## Syntax

```text
_BLEND [handle]
_DONTBLEND [handle]
value = _BLEND(handle)
```

## Behavior

A new 32-bit image blends: `_BLEND(img&)` is -1, 0 after `_DONTBLEND img&`, and -1 again after `_BLEND img&`.
<!-- src: language/images "Transparency, blending and palettes"; tests\reference\examples\_blend_1 -->

Left out, the handle is `_DEST` ([Handles](../chapters/images.md#handles)). A 256-color image does not blend:
`_BLEND` of one is 0.
<!-- src: verification\v82_n1_image_handles -->

Only a 32-bit image can blend. The statement `_BLEND` on a palette or a text image raises error 5, while
`_DONTBLEND` there does nothing and the function gives 0.
<!-- src: verification\v82_r1_mode_effects -->

`_PUTIMAGE` blends only when both images blend, the source and the destination. When either does not, it copies
the source's pixels as they are, alpha included: a half-transparent white put on blue stays `&H80FFFFFF`, where
blending would give `&HFF7F7FFE`.
<!-- src: tests\reference\examples\_blend_2 -->

## Errors

- A form QB64pe rejects is a compile error, for example:
  - `_BLEND 1, 2`: "this `_BLEND` statement matches none of its forms".
  - `PRINT _BLEND(1, 2)`: "`_BLEND` takes 0 or 1 arguments".
  - `_DONTBLEND 1, 2`: "this `_DONTBLEND` statement matches none of its forms".
  <!-- src: language/images "Forms of the image built-ins"; verification\v31_x93_blend_two; verification\v31_x94_blend_fn_two; verification\v31_x95_dontblend_two -->
- A handle of no image, such as a freed one, raises error 258.
  <!-- src: verification\v82_n1_image_handles -->

## Availability

<!-- begin generated: availability -->
Supported. All 13 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_blend_1 -->
```qb64
img& = _NEWIMAGE(4, 4, 32)
PRINT "Blending is on:"; _BLEND(img&)
_DONTBLEND img&
PRINT "After _DONTBLEND:"; _BLEND(img&)
_BLEND img&
PRINT "After _BLEND:"; _BLEND(img&)
END
```

Output:

```text
Blending is on:-1 
After _DONTBLEND: 0 
After _BLEND:-1 

Press any key to continue
```
<!-- end generated -->

<!-- begin generated: example:_blend_2 -->
```qb64
DIM spot AS LONG, bg AS LONG, s AS LONG, d AS LONG
PRINT "source blends, destination blends, pixel"
spot = _NEWIMAGE(1, 1, 32)
_DONTBLEND spot
_DEST spot: CLS , _RGBA32(255, 255, 255, 128)
bg = _NEWIMAGE(1, 1, 32)
_SOURCE bg
FOR s = 0 TO 1
    FOR d = 0 TO 1
        IF s THEN _BLEND spot ELSE _DONTBLEND spot
        IF d THEN _BLEND bg ELSE _DONTBLEND bg
        _DEST bg: CLS , _RGB32(0, 0, 255)
        _PUTIMAGE (0, 0), spot, bg
        _DEST _CONSOLE
        PRINT s; d; HEX$(POINT(0, 0))
    NEXT
NEXT
END
```

Output:

```text
source blends, destination blends, pixel
 0  0 80FFFFFF
 0  1 80FFFFFF
 1  0 80FFFFFF
 1  1 FF7F7FFE

Press any key to continue
```
<!-- end generated -->

## See also

[`_SETALPHA`](_setalpha.md), [`_RGBA32`](_rgb32.md).
