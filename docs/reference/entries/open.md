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
- `recordlength`: the length of a record of a `RANDOM` file, 128 when left out or -1. It may be above 32767:
  `LEN = 40000` makes records of 40000 bytes. In the other modes it is checked and then ignored; there is no
  buffer size to set.
  <!-- src: verification\v82_h1_open_records; read: libqb\internal\c\libqb\src\files.cpp:254-262 -->

## Behavior

`OPEN` opens the file as QB64pe's runtime does, for every mode, `ACCESS` and lock word. `OUTPUT` makes a new, empty
file; `APPEND` writes after what the file holds.
<!-- src: language/file-io "OPEN and CLOSE"; tests\reference\examples\open_1 -->

The file number may be any expression. The old form `OPEN "O", #1, name$` works too.
<!-- src: language/file-io "OPEN and CLOSE" -->

A file opened `FOR INPUT` that does not exist raises error 53.
<!-- src: language/file-io "OPEN and CLOSE"; tests\reference\examples\kill_1 -->

In a `RANDOM` file, `PUT` of a variable-length string writes its length first: 2 bytes for up to 32767
characters, 8 bytes for more. So `"abcdefgh"` needs a record of 10 bytes. `GET` reads the length back.
A string that does not fit its record raises error 59, "Bad record length".
<!-- src: verification\v82_h1_open_records; read: libqb\internal\c\libqb\src\file-get-put.cpp:513-539 -->

`OPEN "SCRN:"`, in any letter case, `FOR OUTPUT` or `FOR APPEND`, sends `PRINT #` and `WRITE #` to the
screen, as `PRINT`. `SEEK` of it gives 0, and `LOC`, `LOF` and `EOF` raise error 5.
<!-- src: verification\v82_h1_open_records; read: libqb\internal\c\libqb\src\gfs.cpp:618-639 -->

`OPEN "COMn:options" FOR RANDOM AS #f` opens serial port `n`, 1 to 255, on Windows. The options, separated by
commas, in any letter case:

| Place | Option | Values | Left out |
|---|---|---|---|
| 1 | Speed | A number above 0, with no leading 0 | 300 |
| 2 | Parity | `N` none, `E` even, `O` odd, `S` space, `M` mark. `PE` is taken but not applied: the port's parity is then left at an unrelated value | `E` |
| 3 | Data bits | 5, 6, 7 or 8 | 7 |
| 4 | Stop bits | 1 or 2. `1.5` is not taken, as `.` is not | 1; 2 at a speed of 110 or less (1.5 with 5 data bits) |
| 5 on | `BIN` or `ASC` | The port's binary mode on or off | `BIN` |
| | `RS` | The Request To Send line is turned off | |
| | `DSn` | Milliseconds a read waits, 0 to 65535. `DS0` returns at once with what has arrived | `DS1000` |
| | `CSn` | Milliseconds a write waits, 0 to 65535 | `CS1000` |
| | `CDn`, `OPn`, `LF`, `TBn`, `RBn` | Checked as the others, then not used. `CD` and `OP` take 0 to 65535 | |
<!-- src: verification\v82_g1_open_com_options; read: libqb\internal\c\libqb\src\gfs.cpp:186-599; read: libqb\internal\c\libqb\src\gfs.cpp:768-785; read: libqb\internal\c\libqb\src\gfs.cpp:786-810 -->

A string it cannot read raises error 64, "Bad file name", before any port is opened. That covers an unknown or
repeated option, a value out of range, a blank, a speed of 0 or with a leading 0, and a port above 255. A string
it reads goes on to the port: a port the machine does not have raises error 68, "Device unavailable".
<!-- src: verification\v82_g1_open_com_options; read: libqb\internal\c\libqb\src\gfs.cpp:735-797 -->

On Linux no port is opened: a string libqb reads opens an ordinary file of that name, colon included.
<!-- src: read: libqb\internal\c\libqb\src\gfs.cpp:653-721 -->

## Errors

- Opening a file that cannot be found, for input, raises run-time error 53.
  <!-- src: language/file-io "OPEN and CLOSE" -->
- It raises error 76 for a folder that is not there and for an empty name, 52 for a file number of 0, 55 for a file
  number already open, 54 for a mode letter that is no mode, as `OPEN "Q", #1, name$`, and 70 for a folder opened
  as a file.
  <!-- src: language/file-io "OPEN and CLOSE"; tests\reference\examples\open_2 -->
- `LEN = 0`, or a length below -1, raises error 5.
  <!-- src: verification\v82_h1_open_records -->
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
