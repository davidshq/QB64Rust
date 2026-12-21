$CONSOLE:ONLY
' QB64pe skips a DECLARE SUB or DECLARE FUNCTION line outside a library whole: nothing after the name is checked.
' QuickBASIC 4.5's SEG, a type no TYPE names, BYREF, a count of parameters that differs from the SUB's, expressions,
' unbalanced parentheses and a procedure that is never defined all compile (QuickPakPro's QB64\APRINTT.BAS declares
' SEG parameters; found by the community check, 2026-12-21). Calls are checked against the definitions.
TYPE FLen
    s AS STRING * 4
END TYPE

DECLARE SUB Show (SEG e AS FLen, n)
DECLARE SUB Count (SEG e AS NoSuchType, BYVAL n, BYREF q%, extra AS LONG)
DECLARE FUNCTION Half! (1 + 2, "text", SEG q AS WHATEVER) AS NOTHING
DECLARE SUB Broken (((a b c
DECLARE SUB NeverDefined (x AS LONG)

DIM a(1) AS FLen
a(0).s = "abcd"
Show a(0), 1
Count 3
PRINT Half!(9)
SYSTEM

SUB Show (e AS FLen, n)
    PRINT e.s; n
END SUB

SUB Count (n)
    FOR i = 1 TO n: PRINT i;: NEXT
    PRINT
END SUB

FUNCTION Half! (x)
    Half! = x / 2
END FUNCTION
