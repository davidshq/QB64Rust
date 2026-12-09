$EXTENSIONS:MODULES
MODULE Words
EXPORT Tidy, Used, Counted, Pad
DIM SHARED calls AS LONG
DIM SHARED spaces AS STRING
DIM count AS LONG
count = 4
spaces = SPACE$(3)
FUNCTION Tidy$ (s AS STRING)
    calls = calls + 1
    Tidy$ = s
END FUNCTION
FUNCTION Used&
    Used& = calls
END FUNCTION
FUNCTION Counted&
    SHARED count AS LONG
    Counted& = count
END FUNCTION
FUNCTION Pad$ (s AS STRING)
    Pad$ = "[" + spaces + s + "]"
END FUNCTION
