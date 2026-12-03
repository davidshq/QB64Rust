$CONSOLE
$SCREENHIDE
' The words of the 80 pairs of studies/58 section 4.5, read on 2026-12-03: KILL with a pattern, a folder and a
' missing folder; LOF of a number not open; MKI$ and MKL$ of a value out of range; a SUB argument in its own
' parentheses; _LIMIT's errors; VIEW SCREEN and VIEW's fill and border; VIEW PRINT's errors; PCOPY's pages; GET
' from _SOURCE; _PRINTMODE with an image; _DEVICEINPUT with no event; PRINT USING's _, comma, trailing minus, $$,
' ** and five carets; last, _MEMPUT outside its block. Each runs on the hidden screen; the output goes to the
' console.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler

' KILL
MKDIR "v82s9tmp"
FOR k = 1 TO 3
    READ f$
    OPEN "v82s9tmp/" + f$ FOR OUTPUT AS #1: CLOSE #1
NEXT
DATA a.tmp,b.tmp,c.txt
e = 0: KILL "v82s9tmp/*.tmp"
Say "KILL *.tmp: error" + STR$(e) + ", a.tmp" + STR$(_FILEEXISTS("v82s9tmp/a.tmp")) + ", b.tmp" + STR$(_FILEEXISTS("v82s9tmp/b.tmp")) + ", c.txt" + STR$(_FILEEXISTS("v82s9tmp/c.txt"))
e = 0: KILL "v82s9tmp/?.txt": Say "KILL ?.txt: error" + STR$(e) + ", c.txt" + STR$(_FILEEXISTS("v82s9tmp/c.txt"))
e = 0: KILL "v82s9tmp/*.zzz": Say "KILL of a pattern that names nothing: error" + STR$(e)
MKDIR "v82s9tmp/sub"
e = 0: KILL "v82s9tmp/sub": Say "KILL of a folder: error" + STR$(e) + ", folder still there" + STR$(_DIREXISTS("v82s9tmp/sub"))
RMDIR "v82s9tmp/sub"
e = 0: KILL "v82s9none/x.tmp": Say "KILL in a folder that is not there: error" + STR$(e)
RMDIR "v82s9tmp"

' LOF
e = 0: v& = LOF(7): Say "LOF of a number not open: error" + STR$(e)

' MKI$ and MKL$ out of range
e = 0: s$ = MKI$(40000): Say "MKI$(40000): error" + STR$(e) + ", length" + STR$(LEN(s$)) + ", CVI" + STR$(CVI(s$))
e = 0: s$ = MKI$(-32769): Say "MKI$(-32769): error" + STR$(e) + ", CVI" + STR$(CVI(s$))
e = 0: s$ = MKI$(32767.5): Say "MKI$(32767.5): error" + STR$(e) + ", CVI" + STR$(CVI(s$))
e = 0: s$ = MKL$(3E9): Say "MKL$(3E9): error" + STR$(e) + ", CVL" + STR$(CVL(s$))

' an argument in its own parentheses
n = 1: CALL Bump((n)): Say "CALL Bump((n)): n =" + STR$(n)
n = 1: Bump (n): Say "Bump (n): n =" + STR$(n)
n = 1: Bump n: Say "Bump n: n =" + STR$(n)

' _LIMIT
e = 0: _LIMIT 0: Say "_LIMIT 0: error" + STR$(e)
e = 0: _LIMIT -5: Say "_LIMIT -5: error" + STR$(e)
e = 0: _LIMIT 0.01: Say "_LIMIT 0.01: error" + STR$(e)

' VIEW SCREEN, and VIEW with a fill color and a border
SCREEN 13
VIEW SCREEN (10, 10)-(29, 19)
PSET (0, 0), 4
PSET (12, 12), 4
VIEW
Say "VIEW SCREEN, PSET (0, 0) and (12, 12): pixel (0, 0)" + STR$(POINT(0, 0)) + ", (10, 10)" + STR$(POINT(10, 10)) + ", (12, 12)" + STR$(POINT(12, 12))
VIEW (40, 10)-(59, 19), 2, 3
VIEW
Say "VIEW (40, 10)-(59, 19), 2, 3, row 9 from x 38 to 41: " + Row$(9, 38, 41) + "; row 10: " + Row$(10, 38, 41) + "; row 20: " + Row$(20, 38, 41)
Say "  column 60 at rows 9 to 11: " + STR$(POINT(60, 9)) + STR$(POINT(60, 10)) + STR$(POINT(60, 11))

' VIEW PRINT's errors
SCREEN 0
DATA 0,5, 10,5, 1,26, 5,5, 1,25
FOR k = 1 TO 5
    READ t, b
    e = 0: VIEW PRINT t TO b
    Say "VIEW PRINT" + STR$(t) + " TO" + STR$(b) + ": error" + STR$(e)
NEXT
VIEW PRINT

' PCOPY's pages
DATA 0,7, 0,8, 13,1, 7,7, 7,8, 9,1, 9,2, 12,1
FOR k = 1 TO 8
    READ md, p
    SCREEN md
    e = 0: PCOPY 0, p
    Say "SCREEN" + STR$(md) + ", PCOPY 0," + STR$(p) + ": error" + STR$(e)
NEXT

' GET reads _SOURCE
SCREEN 13
PSET (1, 0), 4
img& = _NEWIMAGE(10, 10, 256)
DIM g(10) AS INTEGER
_SOURCE img&
GET (0, 0)-(1, 0), g()
Say "GET with _SOURCE an image: pixel bytes &H" + HEX$(g(2) AND &HFFFF&)
_SOURCE 0
GET (0, 0)-(1, 0), g()
Say "GET after _SOURCE 0: pixel bytes &H" + HEX$(g(2) AND &HFFFF&) + ", _SOURCE = _DEST: " + STR$(_SOURCE = _DEST)

' _PRINTMODE with an image
t& = _NEWIMAGE(20, 20, 32)
_PRINTMODE _ONLYBACKGROUND, t&
Say "_PRINTMODE _ONLYBACKGROUND, image: the image's mode" + STR$(_PRINTMODE(t&)) + ", the screen's" + STR$(_PRINTMODE)

' _DEVICEINPUT with no event
d& = _DEVICES
Say "_DEVICEINPUT with no event:" + STR$(_DEVICEINPUT)
e = 0: v& = _BUTTON(1): Say "_BUTTON(1) after it: error" + STR$(e)
Say "_DEVICEINPUT(1):" + STR$(_DEVICEINPUT(1))
e = 0: v& = _LASTBUTTON: Say "_LASTBUTTON after it:" + STR$(v&) + ", error" + STR$(e)

' PRINT USING's other symbols
d& = _DEST
_DEST _CONSOLE
PRINT USING "_#_&##_!"; 5
PRINT USING "#,###.##"; 1234.5
PRINT USING "##.##-"; -1.5
PRINT USING "##.##-"; 1.5
PRINT USING "$$##.##"; 5.25
PRINT USING "**##"; 5
PRINT USING "**$##.##"; -5.25
PRINT USING "##.##^^^^"; 1234.5
PRINT USING "##.##^^^^^"; 1234.5
PRINT USING "+##.##"; -1.5
_DEST d&

' _MEMPUT outside its block, last: it ends the program even under ON ERROR
DIM l AS LONG
DIM m AS _MEM
m = _MEM(l)
e = 0: _MEMPUT m, m.OFFSET + 2, 7 AS LONG: Say "_MEMPUT of a LONG 2 bytes into a LONG's block: error" + STR$(e)
SYSTEM

handler:
e = ERR
RESUME NEXT

SUB Bump (x)
    x = x + 1
END SUB

FUNCTION Row$ (y AS LONG, x1 AS LONG, x2 AS LONG)
    r$ = ""
    FOR x& = x1 TO x2
        r$ = r$ + LTRIM$(STR$(POINT(x&, y))) + " "
    NEXT
    Row$ = RTRIM$(r$)
END FUNCTION

SUB Say (t$)
    d& = _DEST
    _DEST _CONSOLE
    PRINT t$
    _DEST d&
END SUB
