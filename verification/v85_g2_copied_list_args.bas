$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-18): a list or a map copied for a call is copied in its turn, before a later argument's
' FUNCTION changes the original (spec language/collections, "An item as an argument" and "A list and a map are
' values"). Until this date such a call stopped the compiler with an internal error. Copied are a variable and an
' item in parentheses, a FUNCTION's result, a map, a map's Keys and literals; in the main module, a SUB, a loop,
' nested calls and a recursive FUNCTION. QB64pe rejects the $EXTENSIONS line, so this program is judged by
' tests\verification\diverged.
DIM SHARED nums AS LIST OF LONG, m AS MAP OF STRING TO LONG, rows AS LIST OF LIST OF LONG
DIM i AS LONG
Fill
PRINT "variable";
CALL Show((nums), Wipe(1))
Fill
PRINT "item";
CALL Show((rows[0]), Wipe(1))
Fill
PRINT "result";
CALL Show(Made(3), Wipe(1))
Fill
PRINT "map";
CALL ShowMap((m), Wipe(1))
Fill
PRINT "keys";
CALL ShowWords(m.Keys, Wipe(1))
Fill
InASub
PRINT "nested"; Total([1, 2], Total([3, 4], Wipe(5)))
PRINT "loop";
FOR i = 1 TO 3
    PRINT Total([i, i], Wipe(i));
NEXT
PRINT
PRINT "recursive"; Deep(4)
SYSTEM

SUB Fill
    nums = [7, 8, 9]
    rows = [nums]
    m.Clear
    m["a"] = 1
    m["b"] = 2
END SUB

' Empties every original, then takes memory, so that a use of what was freed shows.
FUNCTION Wipe& (v AS LONG)
    DIM x AS LIST OF LONG, i AS LONG
    nums.Clear
    rows.Clear
    m.Clear
    FOR i = 1 TO 50
        x.Add -1
    NEXT
    Wipe& = v
END FUNCTION

FUNCTION Made (n AS LONG) RETURNS LIST OF LONG
    DIM r AS LIST OF LONG, i AS LONG
    FOR i = 1 TO n
        r.Add i
    NEXT
    Made = r
END FUNCTION

' Ten times the sum of the items, plus b.
FUNCTION Total& (a AS LIST OF LONG, b AS LONG)
    DIM t AS LONG, i AS LONG
    FOR i = 0 TO a.Count - 1
        t = t + a[i]
    NEXT
    Total& = t * 10 + b
END FUNCTION

FUNCTION Deep& (n AS LONG)
    IF n > 0 THEN Deep& = Total([n, n], Deep(n - 1))
END FUNCTION

SUB InASub
    PRINT "in a SUB";
    CALL Show((nums), Wipe(1))
END SUB

SUB Show (a AS LIST OF LONG, b AS LONG)
    PRINT a.Count; Total(a, b)
END SUB

SUB ShowMap (a AS MAP OF STRING TO LONG, b AS LONG)
    PRINT a.Count; a["b"]; b
END SUB

SUB ShowWords (a AS LIST OF STRING, b AS LONG)
    PRINT a.Count; a[0]; a[1]; b
END SUB
