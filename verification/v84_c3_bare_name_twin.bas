$CONSOLE:ONLY
' Verification (2026-12-06): the twin in plain QB64 of v84_c2, a FUNCTION imported bare (OpenSpec change modules,
' task 3.3): the module's FUNCTIONs written in the program. v84_c2 prints what this prints.
PRINT Tidy$("  a  ")
SYSTEM
FUNCTION Strip$ (s AS STRING)
    Strip$ = LTRIM$(RTRIM$(s))
END FUNCTION
FUNCTION Tidy$ (s AS STRING)
    Tidy$ = "[" + Strip$(s) + "]"
END FUNCTION
