$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-18): an item that a FUNCTION removes while the same statement still uses it (spec
' language/collections, "An item is a place"). A string read before the FUNCTION keeps its text. An index, an argument
' or an assigned list whose FUNCTION replaces the lists is evaluated first, and the item is then found in the new
' lists. A path that is missing before the FUNCTION raises error 9. Before the fix each of these used freed memory.
' QB64pe rejects the $EXTENSIONS line, so this program is judged by its output in
' tests\verification\diverged.
TYPE Person
    nm AS STRING
    code AS STRING * 4
    n(3) AS LONG
    kids AS LIST OF STRING
END TYPE
DIM SHARED l AS LIST OF STRING, m AS MAP OF STRING TO STRING, p AS LIST OF Person
DIM SHARED g AS LIST OF LIST OF STRING, r AS MAP OF STRING TO LIST OF LONG
REDIM SHARED a(1) AS LIST OF LONG
DIM nums AS LIST OF LONG, i AS LONG, none AS STRING

' A string of an item, then a FUNCTION that empties every list and map.
Fill "old", 1
PRINT "list: "; l[0] + Wipe$
Fill "old", 1
PRINT "map: "; m["k"] + Wipe$
Fill "old", 1
PRINT "member: "; p[0].nm + Wipe$
Fill "old", 1
PRINT "fixed: "; p[0].code + Wipe$
Fill "old", 1
PRINT "nested: "; g[0][0] + Wipe$
Fill "old", 1
PRINT "chosen: "; _IIF(i = 0, l[0], "none") + Wipe$
Fill "old", 1
PRINT "built-in: "; MID$(l[0], LEN(Wipe$), 5)
Fill "old", 1
PRINT "compared:"; l[0] = "old item, long enough for a block" + LEFT$(Wipe$, 0)

' The same through what gives its string back unchanged: a concatenation with nothing, LEFT$ of all of it, _TRIM$.
Fill "old", 1
PRINT "with nothing: "; l[0] + none + Wipe$
Fill "old", 1
PRINT "after nothing: "; (none + m["k"]) + Wipe$
Fill "old", 1
PRINT "whole LEFT$: "; LEFT$(p[0].nm, 100) + Wipe$
Fill "old", 1
PRINT "trimmed: "; _TRIM$(g[0][0]) + Wipe$

' Passed to a procedure that empties them itself, or changes its parameter.
Fill "old", 1
Eat (l[0])
Fill "old", 1
Eat l[0] + none
Fill "old", 1
PRINT "to a FUNCTION: "; Eaten$(LEFT$(m["k"], 100))
Fill "old", 1
Change l[0] + none
PRINT "not changed: "; l[0]
' The same beside an argument that may raise an error, before which the string is held.
Fill "old", 1
EatTwo l[0] + none, 6 MOD p.Count
Fill "old", 1
ChangeTwo l[0] + none, 6 MOD p.Count
PRINT "not changed: "; l[0]

' An index or an argument whose FUNCTION fills them anew.
Fill "old", 1
PRINT "list of lists: "; g[0][Renew(0)]
Fill "old", 1
PRINT "map of lists:"; r["a"][Renew(0)]
Fill "old", 1
PRINT "member array:"; p[0].n(Renew(1))
Fill "old", 1
PRINT "list in a record: "; p[0].kids[Renew(0)]
Fill "old", 1
PRINT "array of lists:"; a(1)[Renew(0)]
Fill "old", 1
PRINT "Find:"; r["a"].Find(Renew(2))
Fill "old", 1
g[0][Renew(0)] = "stored"
PRINT "store: "; g[0][0]; g.Count

' A whole list stored where the FUNCTION fills them anew.
Fill "old", 1
g[0] = [STR$(Renew(5))]
PRINT "row:"; g[0][0]; g.Count
Fill "old", 1
p[0].kids = [STR$(Renew(6))]
PRINT "member list:"; p[0].kids[0]; p.Count
Fill "old", 1
a(1) = [Renew(7)]
PRINT "element:"; a(1)[0]; a(1).Count
Fill "old", 1
r[LTRIM$(STR$(Renew(8)))] = r["a"]
PRINT "map row:"; r["8"][0]; r.Count

' Not there before the FUNCTION, and not there after it.
Fill "old", 1
ON ERROR GOTO Failed
nums.Add r["zz"][Renew(0)]
nums.Add LEN(g[0][LEN(Wipe$) - 1])
PRINT "items added:"; nums.Count
SYSTEM
Failed:
PRINT "error"; ERR; _ERRORLINE
RESUME NEXT

SUB Fill (s AS STRING, v AS LONG)
    DIM q AS Person, i AS LONG, words AS LIST OF STRING
    Empty
    l.Add s + " item, long enough for a block"
    m["k"] = s + " value, long enough for a block"
    words.Add s + " word, long enough for a block"
    g.Add words
    q.nm = s + " name, long enough for a block"
    q.code = s
    FOR i = 0 TO 3
        q.n(i) = v
    NEXT
    q.kids = words
    ' Each time one more, so that the items lie in other memory than before.
    FOR i = 0 TO v
        p.Add q
    NEXT
    r["a"] = [v, v + 1]
    REDIM a(1) AS LIST OF LONG
    a(1).Add v
END SUB

SUB Empty
    l.Clear
    m.Clear
    p.Clear
    g.Clear
    r.Clear
END SUB

' Empties the lists and maps, then takes memory, so that a use of what was freed shows.
FUNCTION Wipe$
    DIM x AS LIST OF STRING, i AS LONG
    Empty
    FOR i = 1 TO 2000
        x.Add STRING$(25 + i MOD 20, "X")
    NEXT
    Wipe$ = "!"
END FUNCTION

SUB Eat (s AS STRING)
    DIM w AS STRING
    w = Wipe$
    PRINT "to a SUB: "; s
END SUB

FUNCTION Eaten$ (s AS STRING)
    DIM w AS STRING
    w = Wipe$
    Eaten$ = s
END FUNCTION

SUB Change (s AS STRING)
    s = "changed"
END SUB

SUB EatTwo (s AS STRING, v AS LONG)
    Eat s
END SUB

SUB ChangeTwo (s AS STRING, v AS LONG)
    s = "changed"
END SUB

FUNCTION Renew& (v AS LONG)
    Fill "new", 2
    Renew& = v
END FUNCTION
