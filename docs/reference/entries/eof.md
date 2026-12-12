# EOF

`EOF(n)` tells whether file `n` has been read to its end: -1 when it has, 0 when there is more.

## Syntax

<!-- begin generated: syntax -->
```text
EOF(fileNumber&)
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Arguments

- `filenumber`: the number of an open file.

## Result

-1 or 0.

## Behavior

`EOF` is 0 while there is more to read and -1 after the last line, so `WHILE NOT EOF(1)` reads a whole file.
<!-- src: language/file-io "File functions"; tests\reference\examples\eof_1 -->

In a binary file, a `GET` at or past the end sets `EOF`.
<!-- src: language/record-files "The position in a binary file" -->

A file read `FOR INPUT` ends at the byte `CHR$(26)`, the old end-of-file mark. `LINE INPUT` and `INPUT` read up
to it, `EOF` is then -1, and a further read raises error 62, "Input past end of file". `INPUT$` past it raises
error 62 too, and gives NUL bytes for the characters it could not read. One exception: when `CHR$(26)` is the
file's first byte, `EOF` is 0 until the first read. `FOR BINARY` reads `CHR$(26)` as any other byte.
<!-- src: verification\v82_h2_eof_chr26; read: libqb\internal\c\libqb-cpp\files.cpp:344-377 -->

On a network handle, `EOF` follows the last `GET`. On a TCP/IP connection it is -1 after a `GET` of a number or
fixed-length string found fewer bytes than it needs, and 0 after any other `GET`. On an HTTP handle it is -1
after such a short `GET` and 0 after one that read. After a `GET` of a variable-length string, it is -1 only once
the response has arrived in full and all of it has been read.
<!-- src: read: libqb\internal\c\libqb.cpp:2412-2456 -->

## Availability

<!-- begin generated: availability -->
Supported. All 5 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:eof_1 -->
```qb64
OPEN "eof_1.tmp" FOR OUTPUT AS #1
PRINT #1, "one": PRINT #1, "two"
CLOSE #1
OPEN "eof_1.tmp" FOR INPUT AS #1
n = 0
WHILE NOT EOF(1)
    LINE INPUT #1, l$
    n = n + 1
WEND
CLOSE #1
PRINT "Read"; n; "lines."
KILL "eof_1.tmp"
END
```

Output:

```text
Read 2 lines.

Press any key to continue
```
<!-- end generated -->

## See also

[`OPEN`](open.md), [`LINE INPUT`](line-input.md), [`LOF`](lof.md).
