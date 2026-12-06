$CONSOLE
$SCREENHIDE
' What WIDTH does in each kind of screen (studies/58, section 4.5): in SCREEN 0 the font follows the columns and
' rows; in the old graphics modes the size in pixels stays and the font changes, or error 5; on a 256-color or 32-bit
' screen the font stays and the size in pixels changes. Also an argument left out, both left out, and 0. Each runs
' on the hidden screen; the output goes to the console.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler

DATA 0,40,25, 0,80,43, 0,80,50, 0,80,60, 0,100,30, 0,20,10
DATA 12,80,60, 12,80,30, 12,40,30, 12,80,43, 12,80,25
DATA 13,40,25, 13,40,50, 13,80,25
DATA 9,80,43, 9,80,25, 1,40,25, 1,80,25, 2,80,25, 2,40,25
DATA -1,-1,-1
DO
    READ m, c, r
    IF m = -1 THEN EXIT DO
    SCREEN m
    e = 0: WIDTH c, r
    Say "SCREEN" + STR$(m) + ", WIDTH" + STR$(c) + "," + STR$(r) + ": error" + STR$(e) + Shape$
LOOP

s& = _NEWIMAGE(320, 200, 32)
SCREEN s&
e = 0: WIDTH 20, 10: Say "32-bit 320 by 200, WIDTH 20, 10: error" + STR$(e) + Shape$
e = 0: WIDTH 30: Say "then WIDTH 30: error" + STR$(e) + Shape$
e = 0: WIDTH , 5: Say "then WIDTH , 5: error" + STR$(e) + Shape$
t& = _NEWIMAGE(100, 50, 256)
SCREEN t&
e = 0: WIDTH 10, 4: Say "256-color 100 by 50, WIDTH 10, 4: error" + STR$(e) + Shape$

SCREEN 0: WIDTH 80, 25
e = 0: WIDTH 40: Say "SCREEN 0, WIDTH 40: error" + STR$(e) + Shape$
e = 0: WIDTH , 50: Say "then WIDTH , 50: error" + STR$(e) + Shape$
e = 0: WIDTH 0, 25: Say "WIDTH 0, 25: error" + STR$(e) + Shape$
e = 0: WIDTH 80, 0: Say "WIDTH 80, 0: error" + STR$(e) + Shape$
SYSTEM

handler:
e = ERR
RESUME NEXT

FUNCTION Shape$
    f& = _FONT
    Shape$ = "; screen mode" + STR$(_PIXELSIZE) + " pixel size, " + LTRIM$(STR$(_WIDTH)) + " by" + STR$(_HEIGHT) + ", font" + STR$(f&) + ", " + LTRIM$(STR$(_FONTWIDTH(f&))) + " by" + STR$(_FONTHEIGHT(f&))
END FUNCTION

SUB Say (t$)
    d& = _DEST
    _DEST _CONSOLE
    PRINT t$
    _DEST d&
END SUB
