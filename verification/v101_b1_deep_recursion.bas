$CONSOLE:ONLY
' A recursion of 4,000 levels, which a stack of 512 KB does not hold (macOS's default for a thread).
' After QB64pe's test deep_recursion.bas (its commit 0d1573c81, after the reference), 2026-12-23.
DIM SHARED total AS LONG
Recurse 4000
PRINT "levels:"; total
SYSTEM

SUB Recurse (n AS LONG)
    DIM label AS STRING
    label = "level" + STR$(n)
    IF n > 1 THEN Recurse n - 1
    ' Work after the call keeps the recursion from becoming a loop.
    IF LEN(label) > 0 THEN total = total + 1
END SUB
