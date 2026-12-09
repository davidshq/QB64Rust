' TEST: check-fail
' Spec language/collections, "FOR EACH over a list or a map": "A variable of another type" and "Something that is
' no list" (design D9 of lists-and-maps); also a record and a list variable of another type, a map's keys into a
' number, and a whole array after IN.
$EXTENSIONS:COLLECTIONS
TYPE Person
    nm AS STRING
END TYPE
DIM names AS LIST OF STRING
DIM ages AS MAP OF STRING TO LONG
DIM grid AS LIST OF LIST OF LONG
DIM row AS LIST OF INTEGER
DIM p AS Person
DIM a(3) AS LONG
FOR EACH i IN names: NEXT
FOR EACH n IN total: NEXT
FOR EACH p IN names: NEXT
FOR EACH row IN grid: NEXT
FOR EACH i IN ages: NEXT
FOR EACH i IN a(): NEXT
FOR EACH i IN 5: NEXT
