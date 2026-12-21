' TEST: check-fail
' A field of a value that may be NOTHING, and such a value where a record must be, without a test (spec
' `language/shared-records`, "A dot on a value that may be NOTHING needs a test"; design D9 of `ref-type`).
$CONSOLE:ONLY
$EXTENSIONS:REFTYPES, DIMINIT, COLLECTIONS
REF TYPE Army
    title AS STRING
    supply AS LONG
END TYPE
REF TYPE City
    cname AS STRING
    army AS Army OR NOTHING
    near AS City OR NOTHING
END TYPE
TYPE Order
    dest AS City OR NOTHING
END TYPE
DIM c AS City = NEW City(cname = "a"), w AS City OR NOTHING, n AS LONG, o AS Order

' No test.
c.army.supply = c.army.supply - 1
PRINT w.cname
PRINT o.dest.cname
' The test ended by an assignment, of the name and of what leads to it.
IF c.army <> NOTHING THEN
    c.army = NOTHING
    PRINT c.army.title
END IF
IF c.army <> NOTHING THEN
    c = NEW City
    PRINT c.army.title
END IF
' AND and OR are no tests.
IF c.army <> NOTHING AND c.army.supply > 0 THEN PRINT "ok"
IF w = NOTHING OR w.cname = "" THEN PRINT "none"
IF w <> NOTHING AND n > 0 THEN PRINT w.cname
' The other part, and after the block.
IF w = NOTHING THEN PRINT w.cname
IF w <> NOTHING THEN PRINT w.cname ELSE PRINT w.cname
IF w <> NOTHING THEN n = 1
PRINT w.cname
' A loop whose next pass may have NOTHING.
IF w <> NOTHING THEN
    DO
        PRINT w.cname
        w = w.near
    LOOP UNTIL n > 3
END IF
DO WHILE w <> NOTHING
    w = w.near
    PRINT w.cname
LOOP
' After a loop that its test ends.
DO UNTIL w = NOTHING
    w = w.near
LOOP
PRINT w.cname
' A jump into the block.
IF w <> NOTHING THEN
    inside:
    PRINT w.cname
END IF
IF n = 5 THEN GOTO inside
' The lines at the label of a GOSUB may assign.
IF w <> NOTHING THEN
    GOSUB lines
    PRINT w.cname
END IF
' Given by reference, as every argument is with PARAMS off.
IF w <> NOTHING THEN
    Change w
    PRINT w.cname
END IF
' A value where a record must be.
c = w
Show w
' A part of a SELECT that does not leave.
SELECT CASE n
    CASE 1
        IF w = NOTHING THEN END
    CASE 2
        w = NEW City
    CASE ELSE
        PRINT "else"
END SELECT
PRINT w.cname
END
lines:
w = NOTHING
RETURN

SUB Change (x AS City OR NOTHING)
    x = NOTHING
END SUB
SUB Show (x AS City)
    PRINT x.cname
END SUB
