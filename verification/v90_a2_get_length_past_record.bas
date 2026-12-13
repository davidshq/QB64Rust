$CONSOLE:ONLY
' GET of a variable-length string from a RANDOM record whose length word says more than the record holds
' (DIVERGENCES-QB64PE.md D-099). A record of 10 bytes holds a length of 2 bytes and up to 8 of text. QB64pe checks
' the room left with a variable it never sets, so a length of 9 reads one byte past the record: no error, and
' LEN gives 9. QB64Rust raises error 59, "Bad record length", as PUT of 9 bytes does, and leaves the string as it
' was. Only the length and the first 8 bytes are printed, since QB64pe's 9th byte is whatever follows the record.
ON ERROR GOTO handler
DIM SHARED e AS INTEGER
DIM s AS STRING, f AS STRING, b AS STRING
f = "v90_a2.dat"
OPEN f FOR OUTPUT AS #1: CLOSE #1
OPEN f FOR BINARY AS #1
b = CHR$(8) + CHR$(0) + "abcdefgh" + CHR$(9) + CHR$(0) + "ABCDEFGH"
PUT #1, 1, b
CLOSE #1

OPEN f FOR RANDOM AS #1 LEN = 10
s = "before"
e = 0: GET #1, 1, s
PRINT "length 8: error"; e; "length"; LEN(s); LEFT$(s, 8)
s = "before"
e = 0: GET #1, 2, s
PRINT "length 9: error"; e; "length"; LEN(s); LEFT$(s, 8)
PRINT "position after it:"; LOC(1)
CLOSE #1
KILL f
SYSTEM

handler:
e = ERR
RESUME NEXT
