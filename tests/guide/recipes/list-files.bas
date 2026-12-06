$CONSOLE:ONLY
DIM names(1 TO 100) AS STRING, found AS STRING
DIM count AS INTEGER, i AS INTEGER, j AS INTEGER

' Collect the names of the level files in the program's folder.
found = _FILES$("*.lvl")
DO WHILE found <> ""
    count = count + 1
    names(count) = found
    found = _FILES$
LOOP

' The file system gives no fixed order, so sort the names.
FOR i = 2 TO count
    found = names(i)
    j = i - 1
    DO WHILE j >= 1 _ANDALSO names(j) > found
        names(j + 1) = names(j)
        j = j - 1
    LOOP
    names(j + 1) = found
NEXT

PRINT count; "levels:"
FOR i = 1 TO count
    PRINT "  "; names(i)
NEXT
SYSTEM
