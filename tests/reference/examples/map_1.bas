$CONSOLE:ONLY
$EXTENSIONS:COLLECTIONS
DIM counts AS MAP OF STRING TO LONG
DIM words AS LIST OF STRING
words = ["red", "blue", "red", "green", "red"]
FOR i = 0 TO words.Count - 1
    w$ = words[i]
    IF counts.Has(w$) THEN counts[w$] = counts[w$] + 1 ELSE counts[w$] = 1
NEXT
DIM k AS LIST OF STRING
k = counts.Keys
FOR i = 0 TO k.Count - 1
    PRINT k[i]; counts[k[i]]
NEXT
PRINT counts.Has("blue"); counts.Count
END
