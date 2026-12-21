' Error 91 not handled: the message and the end of the program.
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
REF TYPE Army
    title AS STRING
END TYPE
REF TYPE City
    army AS Army OR NOTHING
END TYPE
DIM c AS City = NEW City(army = NEW Army(title = "A"))
PRINT _ERRORMESSAGE$(91)
IF c.army <> NOTHING THEN Disband(c): PRINT c.army.title
PRINT "never"
SUB Disband (c AS City)
    c.army = NOTHING
END SUB
