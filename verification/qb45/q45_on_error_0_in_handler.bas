' QB 4.5: ON ERROR GOTO 0 inside a running handler. Its manual: it "halts
' program execution and prints the error message for the error that caused the
' trap". The file is closed before it, so what was written stays.
OPEN "OUT.TXT" FOR OUTPUT AS #1
ON ERROR GOTO h
x = LOG(0)
PRINT #1, "back"
CLOSE #1
SYSTEM
h:
PRINT #1, "in handler, err"; ERR
CLOSE #1
OPEN "OUT.TXT" FOR APPEND AS #1
ON ERROR GOTO 0
PRINT #1, "after ON ERROR GOTO 0"
CLOSE #1
SYSTEM
