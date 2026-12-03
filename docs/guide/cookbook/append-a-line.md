# Add a line to a file

The program starts a log file with one line, adds two more lines at its end, and reads the log back.

<!-- begin generated: recipe:append-a-line -->
```qb64
DIM entry AS STRING

' A new log with one line.
OPEN "log.txt" FOR OUTPUT AS #1
PRINT #1, "Game started"
CLOSE #1

' Two more lines, added at the end. FOR APPEND keeps what the file holds.
OPEN "log.txt" FOR APPEND AS #1
PRINT #1, "Level 1 finished"
CLOSE #1
OPEN "log.txt" FOR APPEND AS #1
PRINT #1, "Game over"
CLOSE #1

OPEN "log.txt" FOR INPUT AS #1
DO UNTIL EOF(1)
    LINE INPUT #1, entry
    PRINT entry
LOOP
CLOSE #1
SYSTEM
```

Output:

```text
Game started
Level 1 finished
Game over
```
<!-- end generated -->

## How it works

[`OPEN`](../../reference/entries/open.md) `FOR OUTPUT` starts the log empty, as in
[Write lines to a file](write-lines.md). `OPEN … FOR APPEND` keeps what the file holds, and each
[`PRINT #`](../../reference/entries/print.md) adds a line after it. Each `APPEND` here is opened and closed on its
own, as a game would do each time something happens.

The last part reads the log back line by line, as [Read a whole file](read-a-whole-file.md) does.
