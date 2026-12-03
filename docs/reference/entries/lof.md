# LOF

`LOF(n)` gives the length in bytes of open file `n`.

## Syntax

<!-- begin generated: syntax -->
```text
LOF(fileNumber&)
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Arguments

- `filenumber`: the number of an open file.

## Result

An `_INTEGER64`.

## Behavior

`LOF` is the file's size: after six bytes are written to a binary file, it is 6.
<!-- src: language/file-io "File functions"; tests\reference\examples\lof_1 -->

Of a handle from `_OPENCLIENT` or `_OPENCONNECTION`, `LOF` gives the bytes received and not yet read. Of an HTTP
handle it gives the length the server's `Content-Length` header states, or -1 when the response has none.
<!-- src: read: libqb\internal\c\libqb.cpp:16896-16930 -->

## Errors

- A number that is not open, as `LOF(7)` with no file 7, raises error 52. So does the handle of a host.
  <!-- src: verification\v82_s9_pairs_80; read: libqb\internal\c\libqb.cpp:16896-16930 -->

## Availability

<!-- begin generated: availability -->
Supported. All 5 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:lof_1 -->
```qb64
OPEN "lof_1.tmp" FOR BINARY AS #1
s$ = "abcdef"
PUT #1, , s$
PRINT "The file holds"; LOF(1); "bytes."
CLOSE #1
KILL "lof_1.tmp"
END
```

Output:

```text
The file holds 6 bytes.

Press any key to continue
```
<!-- end generated -->

## See also

[`EOF`](eof.md), [`LOC`](loc.md), [`SEEK`](seek.md).
