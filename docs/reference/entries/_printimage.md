# _PRINTIMAGE

`_PRINTIMAGE handle` prints an image on the printer.

## Syntax

```text
_PRINTIMAGE handle
```

## Behavior

`_PRINTIMAGE` sends the image to the default printer as one print job, stretched over the page. The sandbox
family runs it in a test VM, on Windows' "Microsoft Print to PDF" printer, and compares the printed page with
QB64pe's (`tests\sandbox\printimage_page`).
<!-- src: language/images "Image built-ins that no test runs"; tests\sandbox\printimage_page -->

## Differences

On Linux `_PRINTIMAGE` does nothing and raises no error. QB64pe's Linux build does the same.
<!-- src: verification\v82_a2_windows_words_window; read: libqb\internal\c\libqb-cpp\screen-capture.cpp:1204-1301 -->

## Availability

<!-- begin generated: availability -->
Supported. All 4 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

<!-- probe: _PRINTIMAGE _NEWIMAGE(10, 10, 32) -->

## See also

[`LPRINT`](lprint.md).
