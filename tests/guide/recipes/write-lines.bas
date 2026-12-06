$CONSOLE:ONLY
DIM item AS STRING

' Write three lines. FOR OUTPUT starts the file empty.
OPEN "shopping.txt" FOR OUTPUT AS #1
PRINT #1, "bread"
PRINT #1, "milk"
PRINT #1, "apples"
CLOSE #1

' Read the file back to show what it holds.
OPEN "shopping.txt" FOR INPUT AS #1
DO UNTIL EOF(1)
    LINE INPUT #1, item
    PRINT "- "; item
LOOP
CLOSE #1
SYSTEM
