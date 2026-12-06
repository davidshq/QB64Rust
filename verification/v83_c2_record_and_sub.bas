$CONSOLE:ONLY
' Verification (modules, design B, measurement 3): a record variable Words, and a SUB Words.Pad where the record has no field Pad.
TYPE T
    Tidy AS INTEGER
END TYPE
DIM Words AS T
Words.Tidy = 5
Words.Pad
PRINT Words.Tidy
SYSTEM

SUB Words.Pad
    PRINT "sub"
END SUB
