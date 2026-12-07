$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-07): a list's items by index (OpenSpec change lists-and-maps, spec language/collections
' "A list's items by index": "Read and replace", "Past the end", "Assigning past the end does not add"; design
' D7). The array twin is v85_d3; the error lines are the twins of v85_b1 and v85_b2. Under RESUME NEXT a missing
' index is error 9 at its line and the statements after the colon run. A failed read gives the item type's zero
' value (an array gives its first element, v85_b1), and a failed store neither evaluates its value nor stores.
' Line 60 runs the path where one expression fails twice; it shows one error 9, but would not show a freed zero
' string, which only a sanitizer build sees.
' QB64pe rejects the $EXTENSIONS line, so this program is judged by tests\verification\diverged.
ON ERROR GOTO handler
DIM names AS LIST OF STRING
names.Add "Ann"
names.Add "Bob"
names[1] = "Bea"
PRINT names[0]; names[1]
10 PRINT "read ["; names[2]; "]": PRINT "same line"
DIM n AS LIST OF LONG
n.Add 5
n.Add 6
20 k = n[2] + 1: PRINT "same line"; k
30 names[2] = "Cy": PRINT "count"; names.Count
40 n[2] = Side&(7): PRINT "same line"; n[0]; n[1]
50 n[-1] = 9: PRINT "count"; n.Count
n[0.6] = 8
PRINT "rounded"; n[1]; n[1.4]
60 PRINT "two ["; names[5] + names[6]; "]": PRINT "same line"
PRINT "next line"
SYSTEM

handler:
PRINT "err"; ERR; "erl"; ERL
RESUME NEXT

FUNCTION Side& (v AS LONG)
    PRINT "side"; v
    Side& = v
END FUNCTION
