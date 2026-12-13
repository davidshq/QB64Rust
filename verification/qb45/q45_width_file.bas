' QB 4.5: WIDTH #n, columns on a file. QB64pe raises error 5 for every WIDTH #n (qbsub_width has no
' code for its file form). Does QB 4.5 set the file's line width, so that PRINT # wraps at it?
ON ERROR GOTO h
OPEN "OUT.TXT" FOR OUTPUT AS #1
OPEN "F.TXT" FOR OUTPUT AS #2
PRINT #1, "1. width 10"
WIDTH #2, 10
PRINT #2, "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
PRINT #2, "abc"; "defghij"; "klmno"
PRINT #2, 12345; 67890; 11111
PRINT #1, "2. width 255"
WIDTH #2, 255
PRINT #2, "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
PRINT #1, "3. width 0"
WIDTH #2, 0
PRINT #1, "4. width 256, in a variable (a literal 256 is BC's compile error Math overflow)"
w% = 256
WIDTH #2, w%
PRINT #1, "5. width of a closed file number"
WIDTH #3, 10
CLOSE #2
PRINT #1, "6. F.TXT:"
OPEN "F.TXT" FOR INPUT AS #2
DO WHILE NOT EOF(2)
    LINE INPUT #2, l$
    PRINT #1, "["; l$; "]"
LOOP
CLOSE #2
PRINT #1, "end"
CLOSE #1
SYSTEM
h:
PRINT #1, "[error"; ERR; "]"
RESUME NEXT
