$STRINGS:UTF8
$EXTENSIONS:COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-09): FOR EACH over a string's characters in a UTF-8 program (OpenSpec change utf8-strings,
' design D4; spec language/unicode-strings, "FOR EACH over a string's characters", "The variable of a loop over a
' string" and "A character is a code point"). QB64pe rejects it, at the list literal; this program is judged by its
' output in tests\verification\diverged\.
DIM c AS LONG, s AS STRING
s = "Zü"
FOR EACH c IN s: PRINT c;: NEXT
PRINT
' The string changed in the body: the loop reads the copy it took.
s = "ab"
FOR EACH c IN s: s = s + "x": NEXT
PRINT LEN(s); c
' An empty string: no pass, and the variable keeps its value.
c = 9
FOR EACH c IN "": PRINT "in": NEXT
PRINT c
' A FUNCTION's result: called once.
FOR EACH c IN Greeting$: PRINT c;: NEXT
PRINT
FOR EACH c IN "日": PRINT c: NEXT
' Each type that holds every code point, and NEXT naming the variable.
DIM ul AS _UNSIGNED LONG, i6 AS _INTEGER64, u6 AS _UNSIGNED _INTEGER64
DIM sg AS SINGLE, db AS DOUBLE, fl AS _FLOAT
FOR EACH ul IN "😀": PRINT ul;: NEXT ul
FOR EACH i6 IN "😀": PRINT i6;: NEXT i6
FOR EACH u6 IN "😀": PRINT u6;: NEXT u6
FOR EACH sg IN "😀": PRINT sg;: NEXT sg
FOR EACH db IN "😀": PRINT db;: NEXT db
FOR EACH fl IN "😀": PRINT fl;: NEXT fl
PRINT
' EXIT FOR leaves the variable at the character of that pass.
FOR EACH c IN "aéb"
    IF c > 127 THEN EXIT FOR
NEXT
PRINT c
' Nested loops, and a loop in a SUB.
FOR EACH c IN "ab"
    DIM d AS LONG
    FOR EACH d IN "─": PRINT c; d;: NEXT
NEXT
PRINT
Codes "ñ!"
' A list of strings is still a list.
DIM names AS LIST OF STRING, n AS STRING
names = ["é", "日本"]
FOR EACH n IN names: PRINT LEN(n);: NEXT
PRINT
SYSTEM

FUNCTION Greeting$
    PRINT "called";
    Greeting$ = "hi"
END FUNCTION

SUB Codes (t AS STRING)
    DIM k AS LONG
    FOR EACH k IN t: PRINT k;: NEXT
    PRINT
END SUB
