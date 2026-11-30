' QB 4.5: COLOR and WIDTH in the screen modes where its manual says they raise
' error 5: COLOR in SCREEN 2 and 11, a background in SCREEN 12 and 13, and
' WIDTH with columns other than 40 or 80.
ON ERROR GOTO h
OPEN "OUT.TXT" FOR OUTPUT AS #1
SCREEN 2
PRINT #1, "1. SCREEN 2: COLOR 1";: COLOR 1: PRINT #1, " no error"
SCREEN 11
PRINT #1, "2. SCREEN 11: COLOR 1";: COLOR 1: PRINT #1, " no error"
SCREEN 12
PRINT #1, "3. SCREEN 12: COLOR 1, 2";: COLOR 1, 2: PRINT #1, " no error"
SCREEN 13
PRINT #1, "4. SCREEN 13: COLOR 1, 2";: COLOR 1, 2: PRINT #1, " no error"
SCREEN 0
PRINT #1, "5. WIDTH 60";: WIDTH 60: PRINT #1, " no error"
PRINT #1, "6. WIDTH 40";: WIDTH 40: PRINT #1, " no error"
PRINT #1, "7. WIDTH 100";: WIDTH 100: PRINT #1, " no error"
WIDTH 80
PRINT #1, "8. SCREEN 1: COLOR 1, 0";: SCREEN 1: COLOR 1, 0: PRINT #1, " no error"
SCREEN 0
PRINT #1, "end"
CLOSE #1
SYSTEM
h:
PRINT #1, "[error"; ERR; "]"
RESUME NEXT
