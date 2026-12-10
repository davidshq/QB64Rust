# _SCREENIMAGE

`_SCREENIMAGE` gives a new image of the desktop, or of a rectangle of it.

## Syntax

```text
handle& = _SCREENIMAGE[(column1, row1, column2, row2)]
```

## Behavior

The upstream tests run it; what it reads is the desktop's, so it is not compared.
<!-- src: language/images "Image built-ins that no test runs"; tests\upstream\compile_tests\screenimage\test -->

## Errors

- Two arguments, and `_SCREENIMAGE()`, are compile errors.
  <!-- src: language/images "Image built-ins that no test runs"; verification\v31_x81_screenimage_two; verification\v31_x82_screenimage_empty -->

## Differences

On Linux `_SCREENIMAGE` does not read the desktop. It gives a new 32-bit image of the desktop's size, whose pixels
are all 0, transparent black. QB64pe's Linux build does the same.
<!-- src: verification\v82_a2_windows_words_window; read: libqb\internal\c\libqb-cpp\screen-capture.cpp:94-97 -->

## Availability

<!-- begin generated: availability -->
Supported. All 6 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

<!-- probe: IF 0 THEN h& = _SCREENIMAGE -->

## See also

[`_CLIPBOARDIMAGE`](_clipboardimage.md), [`_NEWIMAGE`](_newimage.md).
