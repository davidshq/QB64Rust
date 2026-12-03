# Write lines to a file

The program writes a shopping list to a text file, one item per line, and reads it back.

<!-- begin generated: recipe:write-lines -->
```qb64
DIM item AS STRING

' Write three lines. FOR OUTPUT starts the file empty.
OPEN "shopping.txt" FOR OUTPUT AS #1
PRINT #1, "bread"
PRINT #1, "milk"
PRINT #1, "apples"
CLOSE #1

' Read the file back to show what it holds.
OPEN "shopping.txt" FOR INPUT AS #1
DO UNTIL EOF(1)
    LINE INPUT #1, item
    PRINT "- "; item
LOOP
CLOSE #1
SYSTEM
```

Output:

```text
- bread
- milk
- apples
```
<!-- end generated -->

## How it works

[`OPEN`](../../reference/entries/open.md) `"shopping.txt" FOR OUTPUT AS #1` creates the file, or empties it when
it is already there, and gives it the file number 1. [`PRINT #1`](../../reference/entries/print.md) writes to the
file what `PRINT` would write on the screen, line end included.
[`CLOSE`](../../reference/entries/close.md) `#1` finishes the file, so another program, or this one, can read it.

The second half reads the file back as [Read a whole file](read-a-whole-file.md) does.

To add lines to a file without emptying it, see [Add a line to a file](append-a-line.md).

## Tips

`PRINT #` writes text as it would appear on the screen, so a number gets a space before it. To write values that
a program reads back exactly, strings with commas among them, use [`WRITE #`](../../reference/entries/write.md),
which puts strings in quotes and separates values with commas.
<!-- src: language/file-io "WRITE"; language/file-io "INPUT and LINE INPUT from a file"; tests\reference\examples\write_1 -->
