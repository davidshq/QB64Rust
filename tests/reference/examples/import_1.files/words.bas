$EXTENSIONS:MODULES
MODULE Words
EXPORT Tidy, Shout

FUNCTION Tidy$ (s AS STRING)
    Tidy$ = "[" + LTRIM$(RTRIM$(s)) + "]"
END FUNCTION

FUNCTION Shout$ (s AS STRING)
    Shout$ = UCASE$(s) + "!"
END FUNCTION
