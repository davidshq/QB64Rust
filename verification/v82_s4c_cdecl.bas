$CONSOLE:ONLY
' QuickBASIC's CDECL in a DECLARE line (studies/58, section 3.2, "Keywords currently not supported"). The wiki
' lists it as not supported, but QB64pe ignores a DECLARE line's contents, so the program builds and runs.
DECLARE SUB s CDECL (x AS INTEGER)
s 3
SYSTEM

SUB s (x AS INTEGER)
    PRINT "s got"; x
END SUB
