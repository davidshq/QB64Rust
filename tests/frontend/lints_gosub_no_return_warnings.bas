' TEST: warnings
' `gosub-no-return` (spec `compiler/lints`, "A GOSUB routine that can leave without RETURN"). Each SUB whose name
' starts with `Bad` has one routine that is reported, at its label. No SUB whose name starts with `Good` has one,
' and neither has the main module, whose routine `mainly` ends the program.
$CONSOLE:ONLY
DIM SHARED k AS LONG
GOSUB mainly
BadGoto: BadExit: BadFall: BadOn: BadLoop: BadSelect: BadNumber: k = BadFunction
GoodPlain: GoodLoops: GoodForever: GoodSelect: GoodEnds: GoodNested: GoodGoto
END
mainly:
IF k = 0 THEN GOTO finish
RETURN
finish:
SYSTEM

' The menu of two games by W.R. Hutsell: the routine leaves by GOTO when an item is picked.
SUB BadGoto
    again:
    GOSUB crsr
    GOTO again
    crsr:
    IF k = 13 THEN GOTO called
    RETURN
    called:
    PRINT "picked"
END SUB

SUB BadExit
    GOSUB ask
    EXIT SUB
    ask:
    IF k = 27 THEN EXIT SUB
    RETURN
END SUB

SUB BadFall
    GOSUB last
    PRINT "never"
    last:
    PRINT "no RETURN"
END SUB

SUB BadOn
    ON k GOSUB one, two
    EXIT SUB
    one:
    RETURN
    two:
    ON k GOTO out1, out2
    RETURN
    out1:
    RETURN
    out2:
END SUB

SUB BadLoop
    GOSUB waits
    EXIT SUB
    waits:
    DO
        FOR i = 1 TO 3
            IF k = i THEN EXIT DO
        NEXT
    LOOP
END SUB

SUB BadSelect
    GOSUB picks
    EXIT SUB
    picks:
    SELECT CASE k
        CASE 1: RETURN
        CASE 2: EXIT SELECT
        CASE ELSE: RETURN
    END SELECT
END SUB

SUB BadNumber
    GOSUB 100
    EXIT SUB
    100 PRINT "a line number"
END SUB

FUNCTION BadFunction
    GOSUB sets
    EXIT FUNCTION
    sets:
    BadFunction = 1
END FUNCTION

SUB GoodPlain
    GOSUB show
    IF k THEN EXIT SUB
    GOTO done
    show:
    IF k THEN PRINT k ELSE RETURN
    RETURN
    done:
END SUB

' Every way out of the loops leads to the RETURN.
SUB GoodLoops
    GOSUB counts
    EXIT SUB
    counts:
    FOR i = 1 TO 3
        IF i = 2 THEN _CONTINUE
        WHILE k < 3
            k = k + 1
            IF k = 2 THEN EXIT FOR
        WEND
    NEXT
    DO UNTIL k > 5: k = k + 1: LOOP
    DO: k = k + 1: LOOP WHILE k < 9
    RETURN
END SUB

' A loop whose test is a number written out never ends by it.
SUB GoodForever
    GOSUB a
    GOSUB b
    GOSUB c
    GOSUB d
    EXIT SUB
    a:
    WHILE 1
        IF k THEN RETURN
    WEND
    b:
    DO WHILE -1
        IF k THEN RETURN
    LOOP
    c:
    DO
        IF k THEN RETURN
    LOOP UNTIL 0
    d:
    DO
        IF k THEN RETURN
    LOOP
END SUB

SUB GoodSelect
    GOSUB picks
    GOSUB everyone
    EXIT SUB
    picks:
    SELECT CASE k
        CASE 1: RETURN
        CASE ELSE: RETURN
    END SELECT
    everyone:
    SELECT EVERYCASE k
        CASE 1: EXIT CASE
        CASE 1 TO 3: PRINT "three"
        CASE ELSE: RETURN
    END SELECT
    RETURN
END SUB

' A routine that ends the program leaves no caller to return to.
SUB GoodEnds
    GOSUB quits
    EXIT SUB
    quits:
    IF k THEN SYSTEM
    END
END SUB

SUB GoodNested
    GOSUB outer
    EXIT SUB
    outer:
    GOSUB inner
    RETURN
    inner:
    RETURN
END SUB

' A GOTO out of the lines of the routine to a RETURN elsewhere.
SUB GoodGoto
    GOSUB starts
    EXIT SUB
    back:
    RETURN
    starts:
    GOTO back
END SUB
