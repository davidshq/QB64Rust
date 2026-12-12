$CONSOLE:ONLY
' Verification: WIDTH #n, columns on a file (DIVERGENCES-QB45.md Q-067). QB64pe's qbsub_width has no code for
' the file form, so every WIDTH #n raises error 5, also for a file number that is not open, and PRINT # never
' wraps. QuickBASIC 4.5 and PDS 7.1 set the file's line width instead (verification\qb45\q45_width_file, the
' same steps).
ON ERROR GOTO h
f$ = "v91_a1.tmp"
OPEN f$ FOR OUTPUT AS #2
PRINT "1. width 10"
WIDTH #2, 10
PRINT #2, "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
PRINT #2, "abc"; "defghij"; "klmno"
PRINT #2, 12345; 67890; 11111
PRINT "2. width 255"
WIDTH #2, 255
PRINT #2, "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
PRINT "3. width 0"
WIDTH #2, 0
PRINT "4. width 256"
w% = 256
WIDTH #2, w%
PRINT "5. width of a closed file number"
WIDTH #3, 10
CLOSE #2
PRINT "6. the file:"
OPEN f$ FOR INPUT AS #2
DO WHILE NOT EOF(2)
    LINE INPUT #2, l$
    PRINT "["; l$; "]"
LOOP
CLOSE #2
KILL f$
PRINT "end"
SYSTEM
h:
PRINT "[error"; ERR; "]"
RESUME NEXT
