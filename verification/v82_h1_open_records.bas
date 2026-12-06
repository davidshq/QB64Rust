$CONSOLE:ONLY
' OPEN's record length and the bytes a variable-length string takes in a RANDOM file (studies/58, R3). Each
' file is written, then read back FOR BINARY, and the program prints its length and first bytes.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler
f$ = "v82_h1.tmp"

PRINT "record length"
OPEN f$ FOR RANDOM AS #1: i% = 7: PUT #1, 2, i%: CLOSE #1
PRINT "left out: LOF after record 2 is"; FileLen(f$)
KILL f$: OPEN f$ FOR RANDOM AS #1 LEN = 40000: PUT #1, 2, i%: CLOSE #1
PRINT "LEN = 40000: LOF after record 2 is"; FileLen(f$)
KILL f$: OPEN f$ FOR RANDOM AS #1 LEN = -1: PUT #1, 2, i%: CLOSE #1
PRINT "LEN = -1: LOF after record 2 is"; FileLen(f$)
e = 0: OPEN f$ FOR RANDOM AS #1 LEN = 0
PRINT "LEN = 0: error"; e: CLOSE
e = 0: OPEN f$ FOR RANDOM AS #1 LEN = -2
PRINT "LEN = -2: error"; e: CLOSE
KILL f$: OPEN f$ FOR OUTPUT AS #1 LEN = 5: PRINT #1, "twenty characters..."; : CLOSE #1
PRINT "FOR OUTPUT LEN = 5: LOF after 20 characters is"; FileLen(f$)

PRINT "a variable-length string in a RANDOM file"
KILL f$
OPEN f$ FOR RANDOM AS #1 LEN = 10
s$ = "abcdefgh": e = 0: PUT #1, 1, s$
PRINT "8 characters in LEN = 10: error"; e; " bytes "; Bytes$(f$, 10)
s$ = "abcdefghi": e = 0: PUT #1, 2, s$
PRINT "9 characters in LEN = 10: error"; e; " LOF"; LOF(1)
g$ = "": GET #1, 1, g$
PRINT "GET of record 1: "; g$
CLOSE #1
KILL f$
OPEN f$ FOR RANDOM AS #1 LEN = 40000
s$ = STRING$(32767, "x"): PUT #1, 1, s$
CLOSE #1
PRINT "32767 characters: LOF"; FileLen(f$); " first bytes "; Bytes$(f$, 4)
KILL f$
OPEN f$ FOR RANDOM AS #1 LEN = 40000
s$ = STRING$(32768, "y"): PUT #1, 1, s$
g$ = "": GET #1, 1, g$
CLOSE #1
PRINT "32768 characters: LOF"; FileLen(f$); " first bytes "; Bytes$(f$, 10); " read back"; LEN(g$)
KILL f$
OPEN f$ FOR RANDOM AS #1 LEN = 7
s$ = STRING$(32768, "y"): e = 0: PUT #1, 1, s$
PRINT "32768 characters in LEN = 7: error"; e
CLOSE #1
KILL f$

PRINT "SCRN:"
OPEN "SCRN:" FOR OUTPUT AS #1
PRINT #1, "PRINT # to SCRN:"
WRITE #1, "WRITE #", 2
PRINT "SEEK"; SEEK(1)
e = 0: x = LOC(1): PRINT "LOC: error"; e
e = 0: x = LOF(1): PRINT "LOF: error"; e
e = 0: x = EOF(1): PRINT "EOF: error"; e
CLOSE #1
OPEN "scrn:" FOR APPEND AS #2
PRINT #2, "lower case, FOR APPEND"
CLOSE #2
SYSTEM

handler:
e = ERR
RESUME NEXT

FUNCTION FileLen& (n$)
    OPEN n$ FOR BINARY AS #9
    FileLen& = LOF(9)
    CLOSE #9
END FUNCTION

FUNCTION Bytes$ (n$, count)
    OPEN n$ FOR BINARY AS #9
    r$ = ""
    FOR k = 1 TO count
        GET #9, k, b~%%
        r$ = r$ + LTRIM$(STR$(b~%%)) + " "
    NEXT
    CLOSE #9
    Bytes$ = r$
END FUNCTION
