$EXTENSIONS:MODULES, COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): lists in a module (OpenSpec change lists-and-maps, task 5.3; spec language/modules
' "An export's list or map type": "An exported FUNCTION returns a list", "An exported list variable"). Also a
' list of the module's exported TYPE, and FOR EACH over an exported FUNCTION's result. The module is
' v85_mod\words.bas. QB64pe rejects the $EXTENSIONS line, so this program is judged by
' tests\verification\diverged.
IMPORT Words FROM "v85_mod/words.bas"
DIM parts AS LIST OF STRING
parts = Words.Split("a,b", ",")
PRINT parts.Count
Words.seen.Add "x"
PRINT Words.seen.Count; Words.seen[0]; Words.seen[1]
DIM pts AS LIST OF Words.Pt
pts = Words.Points(3)
PRINT pts.Count; pts[2].x
DIM p AS Words.Pt
FOR EACH p IN Words.Points(2): PRINT p.x;: NEXT
PRINT
DIM w AS STRING
FOR EACH w IN Words.Split("one two", " "): PRINT w; "/";: NEXT
PRINT
SYSTEM
