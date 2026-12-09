$CONSOLE:ONLY
' Verification (2026-12-07): the array twin of "A list's items" (OpenSpec change lists-and-maps, task 5.1; spec
' language/collections "FOR EACH over a list or a map"): a FOR over an array's elements, each stored into a
' variable, prints the lines that v85_e8_for_each prints for FOR EACH n IN names, and the variable holds the last
' element after the loop.
DIM names(1) AS STRING
DIM n AS STRING
names(0) = "Ann": names(1) = "Bob"
FOR i = 0 TO UBOUND(names): n = names(i): PRINT n: NEXT
PRINT "after "; n
SYSTEM
