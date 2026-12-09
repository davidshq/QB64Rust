$EXTENSIONS:MODULES
MODULE Words
EXPORT Tidy, Used

DIM SHARED calls AS LONG

FUNCTION Tidy$ (s AS STRING)
    calls = calls + 1
    Tidy$ = "[" + Strip$(s) + "]"
END FUNCTION

FUNCTION Used&
    Used& = calls
END FUNCTION

' Not exported: only the module's own procedures call it.
FUNCTION Strip$ (s AS STRING)
    Strip$ = LTRIM$(RTRIM$(s))
END FUNCTION
