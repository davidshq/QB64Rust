$CONSOLE:ONLY
$EXTENSIONS:COLLECTIONS
DIM names AS LIST OF STRING
names = ["Cy", "Ann"]
names.Add "Bob"
names.Sort
FOR i = 0 TO names.Count - 1
    PRINT i; names[i]
NEXT
names[0] = "Abe"
PRINT names.Find("Bob"); names.Has("Ann")
END
