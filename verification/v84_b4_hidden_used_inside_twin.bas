$CONSOLE:ONLY
' Verification (2026-12-06): the twin in plain QB64 of v84_b3, a hidden FUNCTION used inside its module
' (OpenSpec change modules, task 3.2): the module's FUNCTIONs written with dotted names. v84_b3 prints what this
' prints.
PRINT Words.Tidy$("  a  ")
SYSTEM
FUNCTION Words.Strip$ (s AS STRING)
    Words.Strip$ = LTRIM$(RTRIM$(s))
END FUNCTION
FUNCTION Words.Tidy$ (s AS STRING)
    Words.Tidy$ = "[" + Words.Strip$(s) + "]"
END FUNCTION
