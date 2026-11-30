# OPEN

`OPEN` opens a file and gives it a number, for `PRINT #`, `INPUT #`, `GET` and the other file statements: `OPEN
"scores.txt" FOR INPUT AS #1`.

## Syntax

```text
OPEN name$ [FOR mode] [ACCESS access] [SHARED | LOCK lock] AS [#]filenumber [LEN = recordlength]
OPEN mode$, [#]filenumber, name$[, recordlength]
```

## Arguments

- `mode`: `INPUT` to read text, `OUTPUT` to write a new text file, `APPEND` to add to one, `BINARY` to read and write
  bytes, `RANDOM` (the default) for records.
- `filenumber`: a number from 1, which the other statements name. `FREEFILE` gives a free one.
- `recordlength`: the length of a record of a `RANDOM` file, 128 when left out.

## Behavior

`OPEN` opens the file as QB64pe's runtime does, for every mode, `ACCESS` and lock word. `OUTPUT` makes a new, empty
file; `APPEND` writes after what the file holds.
<!-- src: language/file-io "OPEN and CLOSE"; tests\reference\examples\open_1 -->

The file number may be any expression. The old form `OPEN "O", #1, name$` works too.
<!-- src: language/file-io "OPEN and CLOSE" -->

A file opened `FOR INPUT` that does not exist raises error 53.
<!-- src: language/file-io "OPEN and CLOSE"; tests\reference\examples\kill_1 -->

## Errors

- Opening a file that cannot be found, for input, raises run-time error 53.
  <!-- src: language/file-io "OPEN and CLOSE" -->
- It raises error 76 for a folder that is not there and for an empty name, 52 for a file number of 0, 55 for a file
  number already open, 54 for a mode letter that is no mode, as `OPEN "Q", #1, name$`, and 70 for a folder opened
  as a file.
  <!-- src: language/file-io "OPEN and CLOSE"; tests\reference\examples\open_2 -->
- QuickBASIC's device names `KYBD:`, `CONS:` and `LPT1:` are not devices. On Windows `OPEN` of each raises error
  53 in every mode. On Linux each is an ordinary file of that name, colon included. The runtime takes only `SCRN:`
  and `COMn:` as devices.
  <!-- src: verification\v77_a1_device_names -->

## Differences

From QuickBASIC 4.5: `OPEN … FOR OUTPUT` of a file already open for output under another number raises error 55
there. QB64Rust opens it, as QB64pe (`DIVERGENCES-QB45.md` Q-054).
<!-- src: Q-054; verification\qb45\q45_file_open_rules -->

## Availability

<!-- begin generated: availability -->
Supported. All 39 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:open_1 -->
```qb64
OPEN "open_1.tmp" FOR OUTPUT AS #1
PRINT #1, "first line"
CLOSE #1
OPEN "open_1.tmp" FOR APPEND AS #1
PRINT #1, "added line"
CLOSE #1
OPEN "open_1.tmp" FOR INPUT AS #1
DO UNTIL EOF(1)
    LINE INPUT #1, l$
    PRINT l$
LOOP
CLOSE #1
KILL "open_1.tmp"
END
```

Output:

```text
first line
added line

Press any key to continue
```
<!-- end generated -->

The run-time errors:

<!-- begin generated: example:open_2 -->
```qb64
' The run-time errors of OPEN, each caught by the handler, which prints its number.
ON ERROR GOTO failed
step$ = "a file that is not there, for input": OPEN "open_2.none" FOR INPUT AS #1
step$ = "a folder that is not there": OPEN "open_2_nodir/x.txt" FOR OUTPUT AS #1
step$ = "an empty name": OPEN "" FOR OUTPUT AS #1
step$ = "a file number of 0": OPEN "open_2.tmp" FOR OUTPUT AS #0
step$ = "a file number already open": OPEN "open_2.tmp" FOR OUTPUT AS #1: OPEN "open_2.tmp" FOR OUTPUT AS #1
CLOSE #1
step$ = "a mode letter that is no mode": OPEN "Q", #1, "open_2.tmp"
step$ = "a folder as the file": OPEN "." FOR INPUT AS #1
CLOSE
KILL "open_2.tmp"
END

failed:
PRINT step$; ": error"; ERR
RESUME NEXT
```

Output:

```text
a file that is not there, for input: error 53 
a folder that is not there: error 76 
an empty name: error 76 
a file number of 0: error 52 
a file number already open: error 55 
a mode letter that is no mode: error 54 
a folder as the file: error 70 

Press any key to continue
```
<!-- end generated -->

## See also

[`CLOSE`](close.md), [`PRINT`](print.md), [`INPUT`](input.md), [`LINE INPUT`](line-input.md), [`GET`](get.md), [`PUT`](put.md), [`FREEFILE`](freefile.md).
