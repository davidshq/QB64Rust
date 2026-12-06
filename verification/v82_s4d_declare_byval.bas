$CONSOLE:ONLY
' QuickBASIC's BYVAL before a parameter of a DECLARE line outside a library (studies/58, found beside s4c): QB64pe
' ignores a DECLARE line's contents, so the program builds and runs, and the SUB takes its argument as it is written.
DECLARE SUB s (BYVAL x AS INTEGER, y)
s 3, 4
SYSTEM

SUB s (x AS INTEGER, y)
    PRINT "s got"; x; y
END SUB
