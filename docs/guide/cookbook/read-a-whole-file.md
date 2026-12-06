# Read a whole file

The program reads a text file twice: all at once into one string, then line by line.

<!-- begin generated: recipe:read-a-whole-file -->
```qb64
DIM text AS STRING, lineText AS STRING, count AS INTEGER

' All at once: the whole file in one string.
text = _READFILE$("poem.txt")
PRINT "The file holds"; LEN(text); "bytes."

' Line by line, numbering each line.
OPEN "poem.txt" FOR INPUT AS #1
DO UNTIL EOF(1)
    LINE INPUT #1, lineText
    count = count + 1
    PRINT count; lineText
LOOP
CLOSE #1
SYSTEM
```

Output:

```text
The file holds 144 bytes.
 1 The cursor blinks, the screen is blue,
 2 a program waits for something new.
 3 Type RUN and press the Enter key:
 4 the lines come back to life for me.
```
<!-- end generated -->

## How it works

[`_READFILE$`](../../reference/entries/_readfile-str.md) gives the whole file as one string, line ends included.
That suits a file the program searches or passes on whole.

To work through a file line by line, [`OPEN`](../../reference/entries/open.md) it `FOR INPUT`.
[`LINE INPUT #`](../../reference/entries/line-input.md) reads the next line, without its line end, and
[`EOF`](../../reference/entries/eof.md) becomes true after the last one, so the `DO UNTIL EOF(1)` loop stops there.
[`CLOSE`](../../reference/entries/close.md) closes the file when the program is done with it.

## Tips

`_READFILE$` and `OPEN … FOR INPUT` raise error 53, "File not found", when the file is not there. Check first with
[`_FILEEXISTS`](../../reference/entries/_fileexists.md), as [Save a high score](save-high-score.md) does.
<!-- src: language/file-io "Whole files and full paths"; language/file-io "OPEN and CLOSE"; tests\reference\examples\kill_1 -->
