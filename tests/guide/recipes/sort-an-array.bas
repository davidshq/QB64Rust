$CONSOLE:ONLY
DIM scores(1 TO 8) AS INTEGER
DIM i AS INTEGER, j AS INTEGER, value AS INTEGER

DATA 42,7,19,88,3,56,19,61
FOR i = 1 TO UBOUND(scores)
    READ scores(i)
NEXT

' Insertion sort: take each value in turn, and move the larger ones before it one place to the right.
FOR i = 2 TO UBOUND(scores)
    value = scores(i)
    j = i - 1
    DO WHILE j >= 1 _ANDALSO scores(j) > value
        scores(j + 1) = scores(j)
        j = j - 1
    LOOP
    scores(j + 1) = value
NEXT

FOR i = 1 TO UBOUND(scores)
    PRINT scores(i);
NEXT
PRINT
SYSTEM
