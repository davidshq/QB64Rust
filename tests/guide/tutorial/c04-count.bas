OPTION _EXPLICIT
DIM n AS INTEGER
DIM gems AS INTEGER

FOR n = 1 TO 5
    PRINT "Step"; n
NEXT

gems = 3
DO WHILE gems > 0
    PRINT "Gems left:"; gems
    gems = gems - 1
LOOP
PRINT "All gems found."
END
