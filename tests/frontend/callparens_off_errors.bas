' TEST: check-fail
' Spec language/procedures, "CALLPARENS where it is off": with the extension off, `Show(3, 4)` is read as before
' this change, a parenthesis after the name starting the first argument, and is refused. So is `Refresh()`. The
' error names the extension, but not where the arguments do not stand in one pair of parentheses.
Show(3, 4)
Refresh()
Show (3), (4 5)

SUB Show (a AS LONG, b AS LONG)
    PRINT a + b
END SUB
SUB Refresh
END SUB
