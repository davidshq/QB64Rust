# GET

`GET #n, position, variable` reads bytes of a binary or random file into a variable. `GET (x1, y1)-(x2, y2), array` is
the graphics form, which saves part of the screen.

## Syntax

```text
GET [#]filenumber[, [position][, variable]]
GET [STEP](x1, y1)-[STEP](x2, y2), array[, color]
```

## Arguments

- `position`: a byte from 1 in a binary file, a record from 1 in a random file. Left out, the one after the last read
  or write.
- `variable`: a number, a string, a `TYPE` variable, an array element or a whole array `a()`.
- `(x1, y1)-(x2, y2)`: in the graphics form, two corners of the rectangle, both inside it.
- `array`: in the graphics form, where the rectangle goes, whole (`a` or `a()`) or from an element (`a(i)`).

## Behavior

`GET` reads as many bytes as the variable holds: a `TYPE` variable reads one record of its size.
<!-- src: language/record-files "What a variable reads and writes"; tests\reference\examples\get_1 -->

A variable-length string reads as many characters as it holds. In a random file it reads the length and characters
that `PUT` wrote.
<!-- src: language/record-files "What a variable reads and writes"; language/record-files "Records of a random file" -->

In a binary file, a `GET` at or past the end sets the bytes it cannot read to 0 and sets `EOF`, without growing the
file.
<!-- src: language/record-files "The position in a binary file" -->

With no variable, `GET #n, record` reads the record into the buffer that `FIELD` names.
<!-- src: language/record-files "GET and PUT with no variable" -->

On a network handle, from `_OPENCLIENT` or `_OPENCONNECTION`, `GET` never waits, and the position is ignored.
A variable-length string takes everything that has arrived, which may be nothing. A number or a fixed-length
string reads only when enough bytes have arrived. Otherwise it is left as it was and `EOF` becomes -1.
<!-- src: tests\corpus\slice\s141_tcp_loopback; read: libqb\internal\c\libqb\src\file-get-put.cpp:39-87; read: libqb\internal\c\libqb\src\file-get-put.cpp:184-234 -->

The graphics form copies the rectangle of the image into the array, for `PUT` to draw. In a 256-color image the
bytes start with the width in bits and the height, two bytes each, then one byte per pixel. A rectangle 3 pixels wide
and 2 high gives 24 and 2 as the first two elements of an INTEGER array.
<!-- src: language/screen-output "Graphics GET and PUT"; verification\v56_d_get_put_kinds; tests\reference\examples\put_2 -->

The array of the graphics form is numeric, static or dynamic, or an array parameter. A plain variable, a string, a
`TYPE` variable or member, and an array of strings or of a `TYPE` are taken too, as the bytes from that place on.
<!-- src: language/screen-output "Forms of graphics GET and PUT"; verification\v56_d_get_put_kinds -->

## Errors

- It raises error 52 for a file that is not open, 54 for one open for input, output or append, 63 for a position of 0
  or below, and 75 for a file open with `ACCESS WRITE`.
  <!-- src: language/record-files "Run-time errors of GET and PUT" -->
- A variable-length string whose stored length is more than its random record holds, such as 9 in a record of 10,
  raises error 59 and keeps its value. QB64pe reads past the record instead (`DIVERGENCES-QB64PE.md` D-099).
  <!-- src: language/record-files "Run-time errors of GET and PUT"; verification\v90_a2_get_length_past_record -->

- In the graphics form, a value too small for the rectangle raises error 5.
  <!-- src: language/screen-output "Forms of graphics GET and PUT"; verification\v56_d_get_put_kinds; verification\v90_a5_get_screen1 -->
- A literal in the array's place, as `GET (1, 2)-(3, 4), 5`, is a compile error: "`GET` needs an array here". One
  point instead of two, as `GET (1, 2), a`, is a compile error too.
  <!-- src: language/screen-output "Forms of graphics GET and PUT" -->
- A list or a map (language extension `COLLECTIONS`), or a `TYPE` value with one in it, is a compile error that
  names the member: "`GET` of an `INDEX` value: its member `WORDS` is a `MAP OF STRING TO LONG`, which has no
  bytes to write".
  <!-- src: language/collections "A collection in a TYPE"; language/collections "What a list or a map is refused for"; tests\frontend\coll_type_member_errors.bas -->
- A `_BIT` array is a compile error: "`GET` of a `_BIT` variable".
  <!-- src: language/screen-output "Forms of graphics GET and PUT"; verification\v66_a17_get_bit_array -->

## Differences

- An index that calls a FUNCTION, as `GET (1, 2)-(3, 4), a(f(1))`, calls it once, as in QuickBASIC 4.5. QB64pe calls
  it twice (`DIVERGENCES-QB64PE.md` D-061).
  <!-- src: D-061; tests\corpus\slice\s162_get_put_index_once -->
- `GET #f, , q()` of an array of a type with a `_DYNAMIC` member array, where one element's member has fewer elements
  than declared, raises error 9 there and still writes the declared bytes, past the end of the member's block.
  QB64Rust raises error 9 and leaves that member as it was (D-019).
  <!-- src: D-019 -->
- `GET #f, , p()` into such an array that `ERASE` released raises error 9 there and then ends the program with "Out
  of memory". QB64Rust raises error 9 and reads nothing (D-021).
  <!-- src: D-021 -->
- In `SCREEN 1` and `10`, QB64pe stores wrong pixels at the end of each row when the rectangle's width is no
  multiple of 4, and can write past an array that is too small. QB64Rust stores the row's pixels and raises
  error 5 (D-104, D-105).
  <!-- src: D-104; D-105; verification\v90_a5_get_screen1 -->

## Availability

<!-- begin generated: availability -->
Supported. All 61 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:get_1 -->
```qb64
TYPE Rec
    nm AS STRING * 8
    men AS LONG
END TYPE
DIM r AS Rec, back AS Rec
OPEN "get_1.tmp" FOR RANDOM AS #1 LEN = LEN(r)
r.nm = "Davout": r.men = 26000: PUT #1, 1, r
r.nm = "Lannes": r.men = 20000: PUT #1, 2, r
GET #1, 2, back
PRINT back.nm; back.men
GET #1, 1, back
PRINT back.nm; back.men
CLOSE #1
KILL "get_1.tmp"
END
```

Output:

```text
Lannes   20000 
Davout   26000 

Press any key to continue
```
<!-- end generated -->

## See also

[`PUT`](put.md), [`OPEN`](open.md), [`SEEK`](seek.md), [`FIELD`](field.md), [`EOF`](eof.md).
