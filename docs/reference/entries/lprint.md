# LPRINT

`LPRINT` prints to the printer, as `PRINT` prints to the screen. `LPOS(n)` gives the column of the printer's print
head.

## Syntax

```text
LPRINT [items] [;|,]
LPRINT USING format$; values
value = LPOS(n)
```

## Behavior

`LPRINT` takes every form console `PRINT` takes: items, `;` and `,`, `TAB`, `SPC` and `USING`. It compiles to QB64pe's
printer calls.
<!-- src: language/builtin-statements "LPRINT"; language/print-using "LPRINT USING" -->

The text goes onto a page-sized image, which is sent to the default printer as one print job in three cases: at a
form feed (`LPRINT CHR$(12);`), 10 seconds after the last `LPRINT`, and when the program ends. A comma does not
move to the next print zone on the printer, as it does on the screen: `LPRINT "a", "b"` prints `ab`. That is
QB64pe's behavior, and this compiler's. `WIDTH LPRINT n` wraps the lines at `n` characters.
<!-- src: tests\sandbox\lprint_page; read: libqb\internal\c\libqb-cpp\text-output.cpp:640-644; read: libqb\internal\c\libqb.cpp:4628; read: libqb\internal\c\libqb.cpp:4703 -->

`LPOS(n)` gives the column the next `LPRINT` prints at: 8 after `LPRINT "pending";`, and 1 after a whole line.
<!-- src: language/builtin-functions "System information functions"; tests\sandbox\lprint_page -->

The sandbox family runs `LPRINT`, `WIDTH LPRINT` and `LPOS` in a test VM, on Windows' "Microsoft Print to PDF"
printer, and compares each printed page with QB64pe's (`tests\sandbox\lprint_page`).
<!-- src: tests\sandbox\lprint_page -->

## Differences

On Linux `LPRINT` prints nothing and raises no error: libqb sends a page to a printer only on Windows. QB64pe's
Linux build does the same.
<!-- src: verification\v82_a1_windows_words_console; read: libqb\internal\c\libqb-cpp\screen-capture.cpp:1179-1276 -->

## Availability

<!-- begin generated: availability -->
Supported. All 19 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

<!-- probe: LPRINT "x" -->

<!-- probe: n = LPOS(0) -->

## See also

[`PRINT`](print.md), [`PRINT USING`](print-using.md).
