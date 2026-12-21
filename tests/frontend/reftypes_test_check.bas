' TEST: check-ok
' The tests that let a field of a value that may be NOTHING be named (spec `language/shared-records`, "A dot on a
' value that may be NOTHING needs a test"; design D9 of `ref-type`).
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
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
DIM all AS LIST OF City

' IF, both ways round, and a member of a TYPE.
IF c.army <> NOTHING THEN c.army.supply -= 1
IF c.army = NOTHING THEN
    PRINT "none"
ELSE
    PRINT c.army.title
END IF
IF NOTHING <> w THEN PRINT w.cname
IF NOT w = NOTHING THEN PRINT w.cname
IF o.dest <> NOTHING THEN PRINT o.dest.cname
IF n = 1 THEN
    PRINT n
ELSEIF w = NOTHING THEN
    PRINT "none"
ELSEIF w.cname = "b" THEN
    PRINT w.cname
END IF
' _ANDALSO and _ORELSE.
IF c.army <> NOTHING _ANDALSO c.army.supply > 0 THEN PRINT c.army.title
IF c.near = NOTHING _ORELSE c.near.army = NOTHING THEN
    PRINT "neither"
ELSE
    PRINT c.near.army.title
END IF
PRINT _IIF(w <> NOTHING, 1, 2)
' Loops.
DO WHILE w <> NOTHING
    PRINT w.cname
    w = w.near
LOOP
WHILE w <> NOTHING
    PRINT w.cname
    w = w.near
WEND
DO UNTIL w = NOTHING
    w = w.near
LOOP
' A loop left only with a record.
DO
    n += 1
    w = Find(n)
    IF w <> NOTHING THEN EXIT DO
    IF n > 99 THEN SYSTEM
LOOP
PRINT w.cname
DO
    w = Find(n)
LOOP WHILE w = NOTHING
PRINT w.cname
' An assignment of a record.
w = NEW City(cname = "new")
PRINT w.cname
w = c
PRINT w.cname
DIM v AS City OR NOTHING = w
PRINT v.cname
FOR EACH v IN all
    PRINT v.cname
NEXT
IF v = NOTHING THEN v = NEW City
PRINT v.cname
' A value where a record must be.
c = v
Show(v)
' A test that leaves.
Leave(c, w)
SELECT CASE n
    CASE 1: IF v = NOTHING THEN END
    CASE 2: v = c
    CASE ELSE: SYSTEM
END SELECT
PRINT v.cname

SUB Leave (c AS City, w AS City OR NOTHING)
    DIM i AS LONG
    FOR i = 1 TO 3
        IF c.army = NOTHING THEN _CONTINUE
        PRINT c.army.title
    NEXT
    IF w = NOTHING THEN EXIT SUB
    PRINT w.cname
    IF c.army = NOTHING THEN EXIT SUB
    Show(w)
    PRINT c.army.title
END SUB
SUB Show (x AS City)
    PRINT x.cname
END SUB
FUNCTION Find (n AS LONG) RETURNS City OR NOTHING
    IF n > 3 THEN RETURN NEW City
    RETURN NOTHING
END FUNCTION
