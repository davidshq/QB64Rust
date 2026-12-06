$CONSOLE:ONLY
$EXTENSIONS:ENUM
ENUM Side
    None
    Union
    Rebel
END ENUM

DIM s AS Side
s = Side("rebel")
PRINT ENUMNAME$(s)
s = Side(1)
PRINT "The winner is "; s
END
