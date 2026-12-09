' The module the tests import: Strip$ is its own, not exported.
MODULE Words
EXPORT Tidy, Twice

FUNCTION Tidy$ (s AS STRING)
    Tidy$ = "[" + Strip$(s) + "]"
END FUNCTION

FUNCTION Twice& (n AS LONG)
    Twice& = n * 2
END FUNCTION

FUNCTION Strip$ (s AS STRING)
    Strip$ = LTRIM$(RTRIM$(s))
END FUNCTION
