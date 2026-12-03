$CONSOLE:ONLY
' QuickBASIC words that QB64pe does not know (studies/58, section 3.2, "Keywords currently not supported"):
' ERDEV, ERDEV$ and SIGNAL are ordinary names here, a variable and an array used without DIM.
PRINT ERDEV; LEN(ERDEV$)
ON SIGNAL(1) + 1 GOSUB one
PRINT "after ON SIGNAL"
SYSTEM

one:
PRINT "SIGNAL(1) is"; SIGNAL(1)
RETURN
