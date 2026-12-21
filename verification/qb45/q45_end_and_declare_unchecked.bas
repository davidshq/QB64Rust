' QB 4.5: END SUB closing a FUNCTION, END FUNCTION closing a SUB, and DECLARE lines
' that QB64pe skips whole (verification\v100_a1, v100_a2). The record lists what BC
' rejects; BC still writes an object file, so the lines it accepts run too.
TYPE FLen
    s AS STRING * 4
END TYPE
DECLARE SUB Show (SEG e AS FLen, n)
DECLARE SUB Count (SEG e AS NoSuchType, BYVAL n)
DECLARE SUB Broken (((a b c
DECLARE SUB NeverDefined (x AS LONG)
DECLARE FUNCTION Twice (x)
DECLARE SUB Hello (who$)
OPEN "OUT.TXT" FOR OUTPUT AS #1
DIM a AS FLen
a.s = "abcd"
Show a, 1
PRINT #1, Twice(21)
Hello "world"
CLOSE #1
SYSTEM

SUB Show (e AS FLen, n)
    PRINT #1, e.s; n
END SUB

FUNCTION Twice (x)
    Twice = x * 2
END SUB

SUB Hello (who$)
    PRINT #1, "hello, "; who$
END FUNCTION
