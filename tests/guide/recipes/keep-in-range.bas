$CONSOLE:ONLY
DIM health AS INTEGER, i AS INTEGER
DIM changes(1 TO 5) AS INTEGER
changes(1) = -30: changes(2) = -50: changes(3) = 45: changes(4) = 80: changes(5) = -120

' Health stays from 0 to 100, whatever happens to it.
health = 100
FOR i = 1 TO 5
    health = _CLAMP(health + changes(i), 0, 100)
    PRINT USING "Change #### makes health ###"; changes(i); health
NEXT

' _MIN and _MAX hold a value on one side only.
PRINT "At most 10:"; _MIN(25, 10)
PRINT "At least 0:"; _MAX(-4, 0)
SYSTEM
