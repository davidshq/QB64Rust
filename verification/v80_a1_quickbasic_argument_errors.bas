$CONSOLE:ONLY
' Verification (studies\56, the fix quickbasic-argument-errors): arguments QuickBASIC 4.5 rejects with error 5
' (DIVERGENCES-QB45.md Q-044 to Q-048, Q-050; measured in verification\qb45\q45_illegal_calls), in variables,
' under a handler. With the fixes off, QB64pe's values: no error, and ERROR 256 ends the program. Its fixes-on
' output is tests\verification\fixed\v80_a1_quickbasic_argument_errors.out.txt.
ON ERROR GOTO h
z = 0: m = -1: n = -1: k = 256: e = 256
a$ = "abc"
PRINT "0^-1:"; : x = z ^ m: PRINT x = 0
PRINT "2^-1:"; z + 2 ^ m
PRINT "INSTR(0):"; INSTR(0, a$, "b")
PRINT "INSTR(3, empty):"; INSTR(3, a$, "")
PRINT "MID$(0): ["; MID$(a$, 0); "]"
PRINT "MID$(1, -1): ["; MID$(a$, 1, n); "]"
PRINT "MID$(1, 0): ["; MID$(a$, 1, 0); "]"
PRINT "MID$(2): ["; MID$(a$, 2); "]"
b$ = a$: PRINT "MID$ stmt 0: ";: MID$(b$, 0) = "x": PRINT "["; b$; "]"
b$ = a$: PRINT "MID$ stmt 4: ";: MID$(b$, 4) = "x": PRINT "["; b$; "]"
b$ = a$: PRINT "MID$ stmt 3: ";: MID$(b$, 3) = "xy": PRINT "["; b$; "]"
PRINT "SPACE$(-1):"; LEN(SPACE$(n))
PRINT "STRING$(-1):"; LEN(STRING$(n, 65))
PRINT "STRING$(-1, s$):"; LEN(STRING$(n, "x"))
PRINT "STRING$(2, 256):"; LEN(STRING$(2, k))
e = 255: PRINT "ERROR 255: ";: ERROR e: PRINT
e = 256: PRINT "ERROR 256: ";: ERROR e: PRINT
PRINT "done"
SYSTEM
h:
PRINT "[error"; ERR; "]";
RESUME NEXT
