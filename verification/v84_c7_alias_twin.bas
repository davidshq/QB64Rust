$CONSOLE:ONLY
' Verification (2026-12-06): the twin in plain QB64 of v84_c6, a module imported under an alias (OpenSpec change
' modules, task 3.3): the module's FUNCTIONs written with the alias as a dotted name. v84_c6 prints what this
' prints.
PRINT W.Tidy$("  a  ")
SYSTEM
FUNCTION W.Strip$ (s AS STRING)
    W.Strip$ = LTRIM$(RTRIM$(s))
END FUNCTION
FUNCTION W.Tidy$ (s AS STRING)
    W.Tidy$ = "[" + W.Strip$(s) + "]"
END FUNCTION
