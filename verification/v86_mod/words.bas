$EXTENSIONS:MODULES
' The module of verification program v86_b5. It has CALLPARENS off: its own call keeps the old form.
MODULE Words
EXPORT Show

SUB Show (a AS LONG, b AS LONG)
    Twice a + b
END SUB

SUB Twice (n AS LONG)
    PRINT 2 * n
END SUB
