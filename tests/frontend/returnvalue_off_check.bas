' TEST: check-ok
' Spec language/procedures, "GOSUB is off where RETURNVALUE is on", scenario "With the extension off": with no
' $EXTENSIONS line, GOSUB and RETURN in a SUB work as before, and RETURN in the main module returns from GOSUB.
Show
GOSUB main
END
main:
PRINT "main"
RETURN

SUB Show
    GOSUB lab
    PRINT "done"
    EXIT SUB
    lab:
    PRINT "lab"
    RETURN
END SUB
