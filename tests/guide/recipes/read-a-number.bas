$CONSOLE:ONLY
DIM answer AS STRING, age AS LONG

' Ask until the answer is a whole number from 1 to 120.
DO
    LINE INPUT "How old are you? "; answer
    PRINT
    IF IsWholeNumber(answer) THEN
        age = VAL(answer, LONG)
        IF age >= 1 AND age <= 120 THEN EXIT DO
    END IF
    PRINT "Please type a whole number from 1 to 120."
LOOP
PRINT "Next year you will be"; age + 1
SYSTEM

' True when s is one or more digits and nothing else, spaces around them aside.
FUNCTION IsWholeNumber% (s AS STRING)
    DIM t AS STRING, i AS INTEGER
    t = _TRIM$(s)
    IF LEN(t) = 0 OR LEN(t) > 9 THEN EXIT FUNCTION
    FOR i = 1 TO LEN(t)
        IF ASC(t, i) < 48 OR ASC(t, i) > 57 THEN EXIT FUNCTION
    NEXT
    IsWholeNumber% = -1
END FUNCTION
