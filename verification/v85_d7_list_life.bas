$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): the life of a list (OpenSpec change lists-and-maps, spec language/collections "The
' LIST and MAP types": "A list and a map" (its list half; the map's Count is task 4.2), "The life of a
' collection": "A local list is new on each call", "A STATIC list keeps its items"). QB64pe rejects the
' $EXTENSIONS line, so this program is judged by tests\verification\diverged.
DIM names AS LIST OF STRING
DIM ages AS MAP OF STRING TO LONG
PRINT names.Count
Fresh
Fresh
Kept
Kept
SYSTEM

SUB Fresh
    DIM l AS LIST OF LONG
    l.Add 1
    PRINT l.Count
END SUB

SUB Kept
    STATIC l AS LIST OF LONG
    l.Add 1
    PRINT l.Count
END SUB
