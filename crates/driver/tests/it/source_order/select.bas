' The selector is read once, before the first test, and compared as in an IF: no line prints "wrong".
$CONSOLE:ONLY
ENUM Tint
    Red
    Green
    Blue
END ENUM
DIM SHARED v AS LONG, t AS STRING, c AS Tint, i AS INTEGER, m AS LONG, f3 AS STRING * 3, z(0 TO 1) AS LONG, d AS DOUBLE
v = 1
SELECT CASE v
    CASE Two: PRINT "two"
    CASE 2: PRINT "wrong"
    CASE 1: PRINT "one"
END SELECT
v = 1
SELECT EVERYCASE v
    CASE 1: PRINT "first": v = 2
    CASE 2: PRINT "wrong"
END SELECT
PRINT v
PRINT Again(1)
t = "a"
SELECT CASE t
    CASE NewT: PRINT "wrong"
    CASE "b": PRINT "wrong"
    CASE "a": PRINT "string"; t
END SELECT
t = "a"
SELECT EVERYCASE t
    CASE "a": PRINT "every": t = "b"
    CASE "b": PRINT "wrong"
    CASE ELSE: PRINT "wrong"
END SELECT
f3 = "abc"
SELECT CASE f3
    CASE "x" TO "z": PRINT "wrong"
    CASE "abc": PRINT "fixed"
END SELECT
c = Tint.Green
SELECT CASE c
    CASE Tint.Red, Tint.Blue: PRINT "wrong"
    CASE Tint.Green: PRINT "green"
END SELECT
SELECT EVERYCASE c
    CASE Tint.Green: PRINT "green": c = Tint.Blue
    CASE Tint.Blue, Tint.Red: PRINT "wrong"
END SELECT
z(1) = 1
SELECT EVERYCASE z(1)
    CASE 1: PRINT "element": z(1) = 2
    CASE 2: PRINT "wrong"
END SELECT
i = 2
SELECT CASE i
    CASE 1.6: PRINT "wrong"
    CASE IS > 1.6: PRINT "above 1.6"
END SELECT
m = 1
SELECT CASE m
    CASE 1.4 TO 1.6: PRINT "wrong"
    CASE ELSE: PRINT "else"
END SELECT
SELECT CASE m
    CASE 0.6 TO 1.4: PRINT "within"
END SELECT
PRINT Text("x"); Text("y")
SYSTEM

FUNCTION Two () RETURNS LONG
    v = 2
    RETURN 0
END FUNCTION

FUNCTION NewT () RETURNS STRING
    t = "b"
    RETURN "none"
END FUNCTION

FUNCTION Again (n AS LONG) RETURNS STRING
    SELECT CASE n * 10
        CASE Inner(n): RETURN "inner"
        CASE 10: RETURN "ten"
        CASE 20: RETURN "twenty"
    END SELECT
    RETURN "none"
END FUNCTION

FUNCTION Inner (n AS LONG) RETURNS LONG
    DIM s AS STRING
    IF n = 1 THEN s = Again(2): PRINT s
    RETURN 0
END FUNCTION

FUNCTION Text (s AS STRING) RETURNS STRING
    SELECT CASE s + "1"
        CASE "x1": RETURN "x returns;"
        CASE ELSE: RETURN "else returns;"
    END SELECT
END FUNCTION
