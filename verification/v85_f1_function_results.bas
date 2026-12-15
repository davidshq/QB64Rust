$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): a FUNCTION's result written with AS (OpenSpec change lists-and-maps, task 5.2;
' spec language/collections "A FUNCTION's result written with AS": "A FUNCTION that returns a list", "A
' FUNCTION that returns a record", "A FUNCTION that returns a number", "The result is new on each call"; "FOR
' EACH over a list or a map": "A FUNCTION's result"; "An operation is used on a place": a result in an
' assignment, as an argument and after IN). Also a STRING result, a map result, a record that holds a list, a
' result stored into an item and an element, items as the arguments, EXIT FUNCTION, a recursive FUNCTION, and
' the helper's counters (v85_lib/v85h.h), which show that the results are freed. QB64pe rejects the
' $EXTENSIONS line, so this program is judged by tests\verification\diverged.
DECLARE LIBRARY "v85_lib/v85h"
    FUNCTION v85_items&& ()
    FUNCTION v85_colls&& ()
END DECLARE
TYPE Pt
    x AS LONG
    y AS LONG
END TYPE
TYPE Person
    nm AS STRING
    tags AS LIST OF STRING
END TYPE
DIM SHARED calls AS LONG
DIM names AS LIST OF STRING
names = Pair("x", "y")
PRINT names.Count; names[1]
DIM p AS Pt
p.y = 5
p = Origin
PRINT p.x; p.y
PRINT Twice(4)
PRINT Greet("Ann")
' Each call's result is new: the second call does not add to the first's.
DIM other AS LIST OF STRING
other = Pair("a", "b")
names = Pair("c", "d")
PRINT names.Count; other.Count; names[0]; other[0]
' After IN, the FUNCTION is called once.
calls = 0
DIM n AS STRING
FOR EACH n IN Pair("p", "q"): PRINT n;: NEXT
PRINT calls
' As an argument.
Show Pair("s", "t")
' A map result, and a record that holds a list.
DIM ages AS MAP OF STRING TO LONG
ages = Ages3
PRINT ages.Count; ages["Cy"]
DIM who AS Person
who = Make("Di")
PRINT who.nm; who.tags.Count; who.tags[1]
' Into an item and an element.
DIM grid AS LIST OF LIST OF STRING
grid.Add other
grid[0] = Pair("g", "h")
PRINT grid[0][1]
DIM pts(1 TO 2) AS Pt
pts(2) = Origin
PRINT pts(2).x
DIM crowd AS LIST OF Person
crowd.Add who
crowd[0] = Make("Ed")
PRINT crowd[0].nm; crowd[0].tags.Count
' Items as the arguments: Make changes its parameter, which is stored back into the item after the call.
DIM pals AS LIST OF STRING
pals = ["Hal", "Ivy"]
who = Make(pals[0])
other = Pair(pals[0], pals[1])
PRINT who.nm; " "; pals[0]; other[0]
' EXIT FUNCTION returns what the result holds so far; a recursive FUNCTION builds a list.
DIM r AS LIST OF LONG
r = Upto(5)
PRINT r.Count;
r = Upto(0)
PRINT r.Count
r = Countdown(3)
FOR EACH v& IN r: PRINT v&;: NEXT
PRINT
' The counters: 200 rounds of calls in a SUB leave nothing behind. In the main module a result's temporary
' is static and keeps its last value until its next use, as a literal's does (v85_e7).
DIM items0 AS _INTEGER64, colls0 AS _INTEGER64
items0 = v85_items: colls0 = v85_colls
FOR round = 1 TO 200
    Churn
NEXT
PRINT "after the loop"; v85_items - items0; v85_colls - colls0
SYSTEM

SUB Churn
    DIM names AS LIST OF STRING, who AS Person, ages AS MAP OF STRING TO LONG, n AS STRING
    names = Pair("x", "y")
    who = Make("Fay")
    who = Make("Gil")
    Take Pair("u", "w")
    FOR EACH n IN Pair("p", "q"): NEXT
    ages = Ages3
END SUB

SUB Take (l AS LIST OF STRING)
    l.Add "v"
END SUB

FUNCTION Pair (a AS STRING, b AS STRING) RETURNS LIST OF STRING
    calls = calls + 1
    Pair.Add a
    Pair.Add b
END FUNCTION

FUNCTION Origin RETURNS Pt
    Origin.x = 3
END FUNCTION

FUNCTION Twice (n AS LONG) RETURNS LONG
    Twice = n * 2
END FUNCTION

FUNCTION Greet (nm AS STRING) RETURNS STRING
    Greet = "hello " + nm
END FUNCTION

FUNCTION Ages3 RETURNS MAP OF STRING TO LONG
    Ages3["Ann"] = 30
    Ages3["Bob"] = 41
    Ages3["Cy"] = 7
END FUNCTION

FUNCTION Make (nm AS STRING) RETURNS Person
    Make.nm = nm
    Make.tags = ["new", nm]
    nm = nm + "!"
END FUNCTION

FUNCTION Upto (n AS LONG) RETURNS LIST OF LONG
    FOR i = 1 TO 10
        IF i > n THEN EXIT FUNCTION
        Upto.Add i
    NEXT
END FUNCTION

FUNCTION Countdown (n AS LONG) RETURNS LIST OF LONG
    IF n = 0 THEN EXIT FUNCTION
    Countdown = Countdown(n - 1)
    Countdown.Insert 0, n
END FUNCTION

SUB Show (l AS LIST OF STRING)
    PRINT l.Count; l[0]; l[1]
END SUB
