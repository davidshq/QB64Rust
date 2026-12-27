$CONSOLE:ONLY
' NOT after an item of PRINT #, with no separator between them.
OPEN "v101_x1.tmp" FOR OUTPUT AS #1
PRINT #1, 15 NOT 7
CLOSE #1
KILL "v101_x1.tmp"
SYSTEM
