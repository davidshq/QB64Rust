$CONSOLE:ONLY
' Code page 437 (studies/58, R4): the Unicode character _MAPUNICODE gives for each byte 0 to 255 before a program
' changes the table, in hexadecimal, 16 to a line. `reference.py render` writes the appendix of code page 437 from
' this output.
FOR r = 0 TO 15
    l$ = RIGHT$("  " + LTRIM$(STR$(r * 16)), 3) + ":"
    FOR c = 0 TO 15
        l$ = l$ + " " + RIGHT$("000" + HEX$(_MAPUNICODE(r * 16 + c)), 4)
    NEXT
    PRINT l$
NEXT
_MAPUNICODE &H263B TO 1
PRINT "after _MAPUNICODE &H263B TO 1:"; HEX$(_MAPUNICODE(1))
SYSTEM
