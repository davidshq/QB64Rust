' QB 4.5: the type of an unsuffixed literal and of a CONST without a suffix.
' Its manual (QB45ADVR.HLP, "Constants"): a literal with a decimal point and few
' digits is SINGLE, and a CONST takes "the simplest type that can represent it".
' Stored into a DOUBLE, a SINGLE shows its binary error. Also &HFFFF and VAL.
CONST c13 = 1 / 3, c11 = 1.1
ON ERROR GOTO h
OPEN "OUT.TXT" FOR OUTPUT AS #1
PRINT #1, "1.";: x# = 1.1: PRINT #1, x#
PRINT #1, "2.";: x# = .01: PRINT #1, x#
PRINT #1, "3.";: x# = c13: PRINT #1, x#
PRINT #1, "4.";: x# = c11: PRINT #1, x#
PRINT #1, "5.";: x# = 1.1#: PRINT #1, x#
PRINT #1, "6.";: x# = 1.234567890123: PRINT #1, x#
PRINT #1, "7.";: PRINT #1, 3000000000
PRINT #1, "8.";: PRINT #1, &HFFFF; VAL("&HFFFF")
PRINT #1, "9.";: PRINT #1, &O177777; VAL("&O177777")
PRINT #1, "end"
CLOSE #1
SYSTEM
h:
PRINT #1, "[error"; ERR; "]";
RESUME NEXT
