$CONSOLE:ONLY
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
