' TEST: check-ok
' Spec language/procedures, "A SUB call with parentheses" and "Built-in statements keep their forms": where
' CALLPARENS is on, a SUB is called with its arguments in parentheses, a blank before them or none, with `CALL`
' too, and a SUB with no parameters with `()` or without. Built-in statements keep their forms. A SUB may take a
' built-in function's name (`abs`) and is called the same way.
$EXTENSIONS:CALLPARENS
DIM n AS LONG
Show(3, 4)
Show (3, 4)
CALL Show(3, 4)
Bump(n)
Bump((n))
Refresh()
Refresh
IF n = 1 THEN Show(5, 6) ELSE Bump(n)
Show(1, 1): Bump(n) ' a comment
LOCATE 1, 2
PRINT (3) + 4
_DELAY (0.01)
KILL ("none.txt")
abs(-2.5)
CALL abs(-2.5)

SUB Show (a AS LONG, b AS LONG)
    PRINT a + b
END SUB

SUB Bump (x AS LONG)
    x = x + 1
END SUB

SUB Refresh
    PRINT "refresh"
END SUB

SUB abs (x)
    PRINT x
END SUB
