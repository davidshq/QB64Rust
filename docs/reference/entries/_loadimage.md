# _LOADIMAGE

`_LOADIMAGE(name$, mode)` loads an image file and gives its handle, or -1 when it cannot.

## Syntax

<!-- begin generated: syntax -->
```text
_LOADIMAGE(fileName$[, [mode&][, requirements$]])
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Arguments

- `name$`: the file, or with the word `MEMORY` the file's bytes.
- `mode`: 32, 256, 33 or 257 (below), or left out for the mode of `_DEST`.
- `requirements$`: words, in any letter case, separated as you like: `HARDWARE`, `ADAPTIVE`, `MEMORY` and the
  name of one pixel scaler.

## Result

A LONG handle, or -1.

## Behavior

`_LOADIMAGE` loads the file as libqb does, into the mode its second argument names.
<!-- src: language/images "Loading and saving images"; tests\reference\examples\_saveimage_1 -->

A file that cannot be loaded gives -1, with no error.
<!-- src: tests\reference\examples\_loadimage_1 -->

The error comes later, where the program uses the -1: `_PUTIMAGE` from it raises error 258, "Invalid handle",
which does not name the file. So check the result before using it: a picture that loaded has a handle below -1.
<!-- src: tests\reference\examples\_loadimage_2 -->

The modes:

| Mode | The image |
|---|---|
| 32 | A 32-bit image |
| 256 | A 256-color image with QB64's default palette. Each pixel takes the nearest color: pure red, blue and green become 40, 32 and 48 |
| 257 | A 256-color image with the file's own colors as its palette, in the order they first appear |
| 33 | A hardware image, as `_COPYIMAGE` with mode 33 makes |
| Left out | 256 when `_DEST` has fewer than 32 bits per pixel, as on the console or a 256-color image; else 32 |
<!-- src: verification\v82_d1_loadimage_modes; read: libqb\internal\c\parts\video\image\image.cpp:685-709 -->

`ADAPTIVE` with mode 256 is mode 257. `HARDWARE` with mode 32 is mode 33. Each is ignored in the other mode.
<!-- src: verification\v82_d1_loadimage_modes; read: libqb\internal\c\parts\video\image\image.cpp:719-725 -->

`MEMORY` loads the image from the bytes of the first argument, such as a file read into a string, in place of a
file name.
<!-- src: verification\v82_d1_loadimage_modes -->

A pixel scaler enlarges the image as it loads. `SXBR2`, `MMPX2`, `HQ2XA` and `HQ2XB` double the width and the
height; `SXBR3`, `HQ3XA` and `HQ3XB` triple them; `SXBR4` makes them four times as large. `NONE` is the start.
A scaler works with `MEMORY` and in mode 256 too.
<!-- src: verification\v82_d1_loadimage_modes; read: libqb\internal\c\parts\video\image\image.cpp:45-49 -->

The format is found from the file's contents, not its name: a PNG file named `.dat` loads. The formats are PNG,
BMP, TGA, QOI, GIF, JPEG, ICO, CUR, HDR, PCX, WebP, SVG, PSD, PIC and PNM. A file of each kind `_SAVEIMAGE` writes
loads back at its size and colors, except JPEG and GIF, whose colors can change slightly.
<!-- src: verification\v82_d1_loadimage_modes; read: libqb\internal\c\parts\video\image\image.cpp:318-361 -->

## Errors

- A form QB64pe rejects is a compile error, for example:
  - `l = _LOADIMAGE()`: "`_LOADIMAGE` with empty parentheses".
  - `l = _LOADIMAGE`: "`_LOADIMAGE` takes 1 to 3 arguments".
  - `l = _LOADIMAGE(5)`: "argument 1 of `_LOADIMAGE` needs a string".
  <!-- src: language/images "Forms of the image built-ins"; verification\v31_x03_loadimage_empty; verification\v31_x04_loadimage_bare; verification\v31_x05_loadimage_number -->
- A mode other than 32, 33, 256 and 257, such as 0 or 16, raises error 5 and gives -1.
  <!-- src: verification\v82_d1_loadimage_modes -->

## Availability

<!-- begin generated: availability -->
Supported. All 12 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_loadimage_1 -->
```qb64
h& = _LOADIMAGE("no such picture.png", 32)
PRINT "A file that cannot be loaded gives"; h&
END
```

Output:

```text
A file that cannot be loaded gives-1 

Press any key to continue
```
<!-- end generated -->

<!-- begin generated: example:_loadimage_2 -->
```qb64
DIM img AS LONG, pic AS LONG
img = _NEWIMAGE(8, 8, 32)
pic = _LOADIMAGE("missing.png", 32)
PRINT "The handle is"; pic
_PUTIMAGE (0, 0), pic, img
PRINT "Not reached"
END
```

Output:

```text
The handle is-1 

Runtime error: Line: 6 (in main module)
Invalid handle
```
<!-- end generated -->

## See also

[`_SAVEIMAGE`](_saveimage.md), [`_PUTIMAGE`](_putimage.md), [`_FREEIMAGE`](_freeimage.md).
