' QB 4.5: a float beyond the range of the integer it is converted to.
' Its manual says logical operators and \ raise "Overflow" outside the LONG range.
' The values are in variables, so BC cannot fold them at compile time.
ON ERROR GOTO h
OPEN "OUT.TXT" FOR OUTPUT AS #1
d# = 40000
PRINT #1, "1.";: i% = d#: PRINT #1, i%
d# = -40000
PRINT #1, "2.";: i% = d#: PRINT #1, i%
d# = 3E+09
PRINT #1, "3.";: l& = d#: PRINT #1, l&
PRINT #1, "4.";: l& = d# \ 2: PRINT #1, l&
PRINT #1, "5.";: l& = NOT d#: PRINT #1, l&
PRINT #1, "6.";: l& = d# AND 1: PRINT #1, l&
PRINT #1, "7.";: PRINT #1, HEX$(d#)
PRINT #1, "8.";: l& = CLNG(d#): PRINT #1, l&
d# = 40000
PRINT #1, "9.";: i% = CINT(d#): PRINT #1, i%
PRINT #1, "end"
CLOSE #1
SYSTEM
h:
PRINT #1, "[error"; ERR; "]";
RESUME NEXT
