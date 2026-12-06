# Split a string

The program cuts a line of names at each comma and puts the pieces in an array.

<!-- begin generated: recipe:split-a-string -->
```qb64
DIM parts(1 TO 20) AS STRING, count AS INTEGER, i AS INTEGER

count = Split("Ada,Grace,Alan,,Edsger", ",", parts())
PRINT count; "parts:"
FOR i = 1 TO count
    PRINT i; "["; parts(i); "]"
NEXT
SYSTEM

' Cuts text at each separator, puts the pieces in parts() from 1 on, and gives how many there are.
FUNCTION Split% (text AS STRING, separator AS STRING, parts() AS STRING)
    DIM start AS LONG, found AS LONG, n AS INTEGER
    start = 1
    DO
        found = INSTR(start, text, separator)
        n = n + 1
        IF found = 0 THEN
            parts(n) = MID$(text, start)
            EXIT DO
        END IF
        parts(n) = MID$(text, start, found - start)
        start = found + LEN(separator)
    LOOP
    Split% = n
END FUNCTION
```

Output:

```text
 5 parts:
 1 [Ada]
 2 [Grace]
 3 [Alan]
 4 []
 5 [Edsger]
```
<!-- end generated -->

## How it works

The function `Split` looks for each separator with [`INSTR`](../../reference/entries/instr.md)`(start, text,
separator)`, which gives the position of the first one from `start` on, or 0 when there is none left.
[`MID$`](../../reference/entries/mid-str.md)`(text, start, length)` takes the piece before it. After the last
separator, `MID$(text, start)` with no length takes the rest of the text.

The array `parts()` is passed to the function whole, and the function fills it: an array parameter is the
caller's own array, not a copy. The function gives the number of pieces as its value.

Two separators side by side give an empty piece, as the fourth one shows. A program that wants to skip empty
pieces checks `LEN(parts(i))`.

## Tips

The separator may be longer than one character, as `", "`. The function moves past it with `LEN(separator)`.
<!-- src: tests\guide\recipes\split-a-string; verification\v20_c_string_edges -->
