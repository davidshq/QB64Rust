# _RED

`_RED`, `_GREEN`, `_BLUE` and `_ALPHA` give the parts of a color of an image: in a palette image, of a palette entry.

## Syntax

```text
value = _RED(color[, image])
value = _GREEN(color[, image])
value = _BLUE(color[, image])
value = _ALPHA(color[, image])
```

## Result

A number from 0 to 255.

## Behavior

Entry 4 of a 256-color image's default palette is dark red: its parts are 170, 0, 0 and 255.
<!-- src: language/images "The colour functions"; tests\reference\examples\_red_1 -->

Left out, the image whose palette is read is `_DEST` ([Handles](../chapters/images.md#handles)).
<!-- src: verification\v82_n1_image_handles -->

## Errors

- A handle of no image, such as a freed one, raises error 258.
  <!-- src: verification\v82_n1_image_handles -->
- In a palette image, a color past the image's last color raises error 5, "Illegal function call", and gives 0:
  past 15 in a 16-color image, 255 in a 256-color one. On a text image, the console included, `_RED`, `_GREEN`
  and `_BLUE` take 0 to 255, its palette's 256 entries; `_ALPHA` takes up to 65535.
  <!-- src: tests\libqb\whole\colors.h; read: libqb\internal\c\libqb\src\colors.cpp:16-19 -->

## Differences

From QB64pe: in a `CONST`, `_RED`, `_GREEN` or `_BLUE` of a color above 255 in screen mode 0, as `CONST c = _RED(2222,
0)`, reads past the palette, so its value changes from build to build. QB64Rust gives 0 (`DIVERGENCES-QB64PE.md`
D-035).
<!-- src: D-035 -->

From QB64pe: at run time, `_RED`, `_GREEN` and `_BLUE` of a color from 256 to 65535 on a text image read past its
palette, giving whatever lies there or crashing. QB64Rust raises error 5 (`DIVERGENCES-QB64PE.md` D-102).
<!-- src: D-102 -->

## Availability

<!-- begin generated: availability -->
Supported. All 12 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_red_1 -->
```qb64
img& = _NEWIMAGE(20, 20, 256)
PRINT "Entry 4 of the palette:"; _RED(4, img&); _GREEN(4, img&); _BLUE(4, img&); _ALPHA(4, img&)
END
```

Output:

```text
Entry 4 of the palette: 170  0  0  255 

Press any key to continue
```
<!-- end generated -->

## See also

[`_RED32`](_red32.md), [`_RGB`](_rgb.md), [`_PALETTECOLOR`](_palettecolor.md).
