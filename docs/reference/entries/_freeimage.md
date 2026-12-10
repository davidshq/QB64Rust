# _FREEIMAGE

`_FREEIMAGE handle` frees an image made by `_NEWIMAGE`, `_LOADIMAGE` or `_COPYIMAGE`.

## Syntax

```text
_FREEIMAGE handle
```

## Behavior

After `_FREEIMAGE img&`, the handle names no image: `_WIDTH(img&)` raises error 258.
<!-- src: language/images "Image handles"; tests\reference\examples\_freeimage_1 -->

Freeing the image that is `_DEST` or `_SOURCE` makes the screen's visible page the destination or the source.
<!-- src: verification\v82_s1_argument_errors; read: libqb\internal\c\libqb-cpp\image-api.cpp:167-181 -->

## Errors

- A handle that is no image raises error 258, "Invalid handle". So does an image freed twice.
  <!-- src: language/images "Image handles"; tests\reference\examples\_freeimage_1; verification\v82_s1_argument_errors -->
- A page of the screen raises error 5, "Illegal function call": a handle of 0 or more, `_DISPLAY`, and an image
  made the screen by `SCREEN handle` while it is the screen. After another `SCREEN` the image can be freed.
  <!-- src: verification\v82_s1_argument_errors; read: libqb\internal\c\libqb-cpp\image-api.cpp:118-174 -->

## Availability

<!-- begin generated: availability -->
Supported. All 12 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_freeimage_1 -->
```qb64
img& = _NEWIMAGE(10, 10, 32)
_FREEIMAGE img&
ON ERROR GOTO handler
PRINT _WIDTH(img&)
END

handler:
PRINT "The freed handle is no image: error"; ERR
RESUME NEXT
```

Output:

```text
The freed handle is no image: error 258 

Press any key to continue
```
<!-- end generated -->

## See also

[`_NEWIMAGE`](_newimage.md), [`_COPYIMAGE`](_copyimage.md).
