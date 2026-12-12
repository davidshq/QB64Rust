# Images

An image is a surface of pixels with a handle. A program makes, loads, copies and frees images, draws on them by
making one the destination, and copies between them with `_PUTIMAGE`.

The pages of this area: [_NEWIMAGE](../entries/_newimage.md), [_LOADIMAGE](../entries/_loadimage.md),
[_SAVEIMAGE](../entries/_saveimage.md), [_COPYIMAGE](../entries/_copyimage.md),
[_FREEIMAGE](../entries/_freeimage.md), [_PUTIMAGE](../entries/_putimage.md), [_DEST](../entries/_dest.md),
[_SOURCE](../entries/_source.md), [_WIDTH](../entries/_width.md), [_PIXELSIZE](../entries/_pixelsize.md),
[_CLEARCOLOR](../entries/_clearcolor.md), [_SETALPHA](../entries/_setalpha.md), [_BLEND](../entries/_blend.md),
[_RGB32](../entries/_rgb32.md), [_RGB](../entries/_rgb.md), [_RED32](../entries/_red32.md),
[_MAPTRIANGLE](../entries/_maptriangle.md).

## Handles

`_NEWIMAGE(w, h, mode)` gives a handle below -1 of a new image: mode 32 for 32-bit color, 256 for a palette, 0 for
text. `_DEST` and `_SOURCE` choose the image that statements draw on and read from.
<!-- src: language/images "Image handles"; tests\reference\examples\_newimage_1 -->

A handle of no image raises error 258, "Invalid handle"; after `_FREEIMAGE` the handle names nothing.
<!-- src: language/images "Image handles"; tests\reference\examples\_freeimage_1; verification\v82_n1_image_handles -->

Most words that work on an image take its handle as their last argument, and it may be left out. Left out, it is
the destination, `_DEST`: so it is for `_WIDTH`, `_HEIGHT`, `_PIXELSIZE`, `_RED`, `_GREEN`, `_BLUE`, `_ALPHA`,
`_RGB`, `_DEFAULTCOLOR`, `_FONT`, `_BLEND`, `_CLEARCOLOR` and `_PRINTSTRING`. `_FONTWIDTH` and `_FONTHEIGHT`
take a font, not an image; left out, it is the font of `_DEST`. `POINT` reads the source, `_SOURCE`, and
`_COPYPALETTE` copies from `_SOURCE` to `_DEST`.
<!-- src: verification\v82_n1_image_handles; read: libqb\internal\c\libqb-cpp\image-api.cpp:796-829 -->

One exception: on Windows, while `_SOURCE` is the console, `_WIDTH` and `_HEIGHT` with no handle give the size of
the console's window.
<!-- src: read: libqb\internal\c\libqb-cpp\image-api.cpp:518-530; tests\reference\examples\_width_1 -->

A handle of 0 or more is a page of the screen, not an image: 0 is page 0, the screen of a program that has one
page. `_RED(1, 0)` reads the screen's palette, and after `_DEST 0`, `_DEST` gives the screen's own handle, a
negative number like an image's. A page that does not exist yet is made when a handle names it.
<!-- src: verification\v82_n1_image_handles; read: libqb\internal\c\libqb-cpp\screen.cpp:413-440; read: libqb\internal\c\libqb-cpp\colors.cpp:191-207 -->

A freed handle raises error 258 in each of these words, and in `_DEST`, `_SOURCE`, `_PUTIMAGE` and `_FREEIMAGE`.
`_DEST` and `_SOURCE` then stay as they were.
<!-- src: verification\v82_n1_image_handles -->

## Between images

`_PUTIMAGE` copies a rectangle of one image onto another, scaled to the rectangle given. `_CLEARCOLOR` and `_SETALPHA`
make colors transparent, and `_BLEND` decides whether alpha blends: `_PUTIMAGE` blends only when both images do.
<!-- src: language/images "Drawing between images"; language/images "Transparency, blending and palettes"; tests\reference\examples\_putimage_1; tests\reference\examples\_blend_2 -->

`_LOADIMAGE` and `_SAVEIMAGE` read and write image files.
<!-- src: language/images "Loading and saving images" -->
