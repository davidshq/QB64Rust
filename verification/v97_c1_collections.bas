$CONSOLE:ONLY
' Verification (2026-12-15): lists, maps and their items as arguments where the language extension PARAMS is on
' (OpenSpec change parameter-passing), with COLLECTIONS. QB64pe rejects the $EXTENSIONS line, so this program is
' judged by its diverged output. A list or a map is copied whole, and changes only through a BYREF parameter. An
' item is a copy, and a BYREF item is copied in and back.
$EXTENSIONS:PARAMS, COLLECTIONS
TYPE Rec
    n AS LONG
    s AS STRING
END TYPE
DIM names AS LIST OF STRING, ages AS MAP OF STRING TO LONG, recs AS LIST OF Rec, r AS Rec
names.Add "ann": names.Add "bob"
ages["ann"] = 30
r.n = 1: r.s = "one": recs.Add r
' A list and a map are copies: the procedure's changes stay inside it.
Grow names: Older ages
PRINT names.Count; names[0]; " "; ages.Count; ages["ann"]
' Shared with BYREF.
GrowShared BYREF names: OlderShared BYREF ages
PRINT names.Count; names[0]; " "; names[2]; " "; ages.Count; ages["ann"]; ages["cy"]
' An item of each is a copy; a BYREF item is copied in and back.
Shout names[1]: Bump ages["ann"]: Change recs[0]
PRINT names[1]; ages["ann"]; recs[0].n; recs[0].s
ShoutShared BYREF names[1]: BumpShared BYREF ages["ann"]: ChangeShared BYREF recs[0]
PRINT names[1]; ages["ann"]; recs[0].n; recs[0].s
' A member of an item.
BumpShared BYREF recs[0].n
PRINT recs[0].n
' A FUNCTION that takes a list as a copy and sorts it leaves the caller's order as it was.
names.Clear
names.Add "c": names.Add "a": names.Add "b"
PRINT Sorted$(names); " "; names[0]; names[1]; names[2]
' An item removed by the procedure: the copy back raises error 9 at the call's line.
ON ERROR GOTO handler
names.Clear
names.Add "x"
10 Drop BYREF names, BYREF names[0]
PRINT names.Count
SYSTEM
handler:
PRINT "error"; ERR; "at"; ERL
RESUME NEXT

SUB Grow (l AS LIST OF STRING)
    l.Add "zed": l[0] = "ANN"
    PRINT l.Count; l[0]; " ";
END SUB

SUB Older (m AS MAP OF STRING TO LONG)
    m["ann"] = 31: m["bo"] = 1
    PRINT m.Count; m["ann"]
END SUB

SUB GrowShared (BYREF l AS LIST OF STRING)
    l.Add "cy": l[0] = "ANN"
END SUB

SUB OlderShared (BYREF m AS MAP OF STRING TO LONG)
    m["ann"] = 32: m["cy"] = 2
END SUB

SUB Shout (s AS STRING)
    s = UCASE$(s)
END SUB

SUB ShoutShared (BYREF s AS STRING)
    s = UCASE$(s)
END SUB

SUB Bump (n AS LONG)
    n = n + 1
END SUB

SUB BumpShared (BYREF n AS LONG)
    n = n + 1
END SUB

SUB Change (x AS Rec)
    x.n = 50: x.s = "fifty"
END SUB

SUB ChangeShared (BYREF x AS Rec)
    x.n = 60: x.s = "sixty"
END SUB

FUNCTION Sorted$ (l AS LIST OF STRING)
    l.Sort
    Sorted$ = l[0] + l[1] + l[2]
END FUNCTION

SUB Drop (BYREF l AS LIST OF STRING, BYREF s AS STRING)
    l.Clear
    s = "gone"
END SUB
