' QB 4.5: arguments its manual puts out of range, each expected to raise
' error 5, "Illegal function call". The values are in variables, so BC cannot
' reject them at compile time.
ON ERROR GOTO h
OPEN "OUT.TXT" FOR OUTPUT AS #1
z = 0: m = -1: n = -1: k = 256: e = 256
PRINT #1, "1. 0^-1";: PRINT #1, z ^ m
PRINT #1, "2. INSTR(0)";: PRINT #1, INSTR(0, "abc", "b")
PRINT #1, "3. INSTR(3, empty)";: PRINT #1, INSTR(3, "abc", "")
PRINT #1, "4. MID$(0)";: PRINT #1, "[" + MID$("abc", 0) + "]"
PRINT #1, "5. MID$(1, -1)";: PRINT #1, "[" + MID$("abc", 1, n) + "]"
PRINT #1, "6. MID$(1, 0)";: PRINT #1, "[" + MID$("abc", 1, 0) + "]"
a$ = "abc"
PRINT #1, "7. MID$ stmt 0";: MID$(a$, 0) = "x": PRINT #1, "[" + a$ + "]"
PRINT #1, "8. MID$ stmt 5";: MID$(a$, 5) = "x": PRINT #1, "[" + a$ + "]"
PRINT #1, "9. SPACE$(-1)";: PRINT #1, LEN(SPACE$(n))
PRINT #1, "10. STRING$(-1)";: PRINT #1, LEN(STRING$(n, 65))
PRINT #1, "11. STRING$(2, 256)";: PRINT #1, LEN(STRING$(2, k))
PRINT #1, "12. SPC(-1)";: PRINT #1, "["; SPC(n); "]"
PRINT #1, "13. USING 25#";: PRINT #1, USING "#########################"; 1
PRINT #1, "14. USING 24#";: PRINT #1, USING "########################"; 1
PRINT #1, "15. ERROR 256";: ERROR e: PRINT #1, " no error"
p& = 70000
PRINT #1, "16. OUT 70000";: OUT p&, 0: PRINT #1, " no error"
PRINT #1, "17. OUT 128, 256";: OUT 128, k: PRINT #1, " no error"
PRINT #1, "end"
CLOSE #1
SYSTEM
h:
PRINT #1, "[error"; ERR; "]"
RESUME NEXT
