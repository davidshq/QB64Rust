$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): a list's operations (OpenSpec change lists-and-maps, spec language/collections
' "Adding and removing a list's items", "Asking a list", "Sorting a list", "An operation is named after a dot":
' "Any letter case"; design D6, D7). The array twin of Add, Count and Sort is v85_d6. Under RESUME NEXT an index
' outside its range is error 9 at its line and changes nothing. QB64pe rejects the $EXTENSIONS line, so this
' program is judged by tests\verification\diverged.
ON ERROR GOTO handler
DIM l AS LIST OF STRING
l.Add "b"
l.Insert 0, "a"
l.Insert 2, "c"
PRINT l.Count; l[0]; l[1]; l[2]
l.Remove 1
PRINT l.Count; l[1]
10 l.Insert 3, "x": PRINT "count"; l.Count
20 l.Remove 2: PRINT "count"; l.Count
l.Clear
PRINT l.Count
l.Add "a": l.Add "b": l.Add "a"
PRINT l.Find("a"); l.Find("z"); l.Has("b"); l.Has("z")
FOR i = 0 TO l.Count - 1: PRINT l[i];: NEXT: PRINT
DIM s AS LIST OF STRING
s.Add "pear": s.Add "Apple": s.Add "fig"
s.Sort
PRINT s[0]; " "; s[1]; " "; s[2]
DIM n AS LIST OF LONG
n.Add 3: n.Add 1: n.Add 2
n.Sort
n.Reverse
PRINT n[0]; n[1]; n[2]
DIM d AS LIST OF DOUBLE
d.Add 2.5: d.Add -1: d.Add 2.5: d.Add 0
d.Sort
PRINT d[0]; d[1]; d[2]; d[3]; d.Find(2.5)
DIM f AS LIST OF _FLOAT
f.Add 1.5: f.Insert 0, -2: f.Add 1.5
PRINT f.Count; f[0]; f[1]; f[2]; f.Find(1.5)
DIM names AS LIST OF STRING
names.ADD "a"
PRINT names.count
SYSTEM

handler:
PRINT "err"; ERR; "erl"; ERL
RESUME NEXT
