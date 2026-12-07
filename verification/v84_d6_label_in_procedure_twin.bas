$CONSOLE:ONLY
' Verification (2026-12-06): the twin in plain QB64 of v84_d5, a label in a procedure (OpenSpec change modules, task
' 3.6): the SUB with a dotted name jumps with GOTO and GOSUB to its own labels. v84_d5 prints what this prints.
Words.Count 3
SYSTEM

SUB Words.Count (n AS LONG)
    DIM i AS LONG
    i = 1
again:
    GOSUB show
    i = i + 1
    IF i <= n THEN GOTO again
    PRINT "done"
    EXIT SUB
show:
    PRINT i;
    RETURN
END SUB
