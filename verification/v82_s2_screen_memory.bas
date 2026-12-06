$CONSOLE
$SCREENHIDE
' Where the screen is in conventional memory (studies/58, section 3.2, "Screen Memory"): the text of SCREEN 0 at
' segment &HB800, a character byte and a color byte per cell, row by row; its pages at 4096 bytes apart in 80 by 25
' and 2048 in 40 by 25, and the page size after WIDTH 80, 50; the pixels of SCREEN 13 at &HA000, one byte each;
' and what PEEK at &HA000 gives in SCREEN 12. Each runs on the hidden screen; the output goes to the console.

SCREEN 0: WIDTH 80, 25: COLOR 14, 1: CLS
LOCATE 1, 1: PRINT "AB";
LOCATE 2, 3: PRINT "C";
DEF SEG = &HB800
Say "80x25, row 1: " + Bytes$(0, 4)
Say "80x25, row 2 column 3: " + Bytes$(160 + 4, 2)
Say "80x25, last cell: " + Bytes$(3998, 2) + ", the byte after the screen: " + Bytes$(4000, 2)
POKE 6, ASC("Z"): POKE 7, &H4E
Say "after POKE 6 and 7, SCREEN(1, 4) =" + STR$(SCREEN(1, 4)) + ", its color =" + STR$(SCREEN(1, 4, 1))
SCREEN , , 1, 0: COLOR 2, 0: CLS: LOCATE 1, 1: PRINT "P";
Say "80x25, page 1 at 4096: " + Bytes$(4096, 2) + ", page 0 still: " + Bytes$(0, 2)
SCREEN , , 7, 0: CLS: LOCATE 1, 1: PRINT "Q";
Say "80x25, page 7 at 28672: " + Bytes$(28672, 2)
SCREEN , , 0, 0
WIDTH 40, 25: COLOR 7, 0: CLS: LOCATE 1, 2: PRINT "D";
Say "40x25, row 1: " + Bytes$(0, 4)
SCREEN , , 1, 0: CLS: LOCATE 1, 1: PRINT "E";
Say "40x25, page 1 at 2048: " + Bytes$(2048, 2)
SCREEN , , 0, 0
WIDTH 80, 50: CLS: LOCATE 50, 80: PRINT "F";
Say "80x50, last cell at 7998: " + Bytes$(7998, 2)
SCREEN , , 1, 0: CLS: LOCATE 1, 1: PRINT "G";
Say "80x50, page 1 at 8000: " + Bytes$(8000, 2)
SCREEN , , 0, 0
WIDTH 80, 25

SCREEN 13
DEF SEG = &HA000
PSET (3, 0), 5: PSET (0, 1), 77
Say "SCREEN 13, PEEK(3) =" + STR$(PEEK(3)) + ", PEEK(320) =" + STR$(PEEK(320))
POKE 2 * 320 + 1, 9
Say "after POKE 641, 9: POINT(1, 2) =" + STR$(POINT(1, 2))

SCREEN 12
CLS
PSET (5, 0), 15
DEF SEG = &HA000
Say "SCREEN 12, PSET (5, 0), 15, then PEEK(0) to PEEK(5) at &HA000: " + Bytes$(0, 6)
DEF SEG
SYSTEM

FUNCTION Bytes$ (from AS LONG, count AS LONG)
    r$ = ""
    FOR i& = from TO from + count - 1
        r$ = r$ + HEX$(PEEK(i&)) + " "
    NEXT
    Bytes$ = RTRIM$(r$)
END FUNCTION

SUB Say (t$)
    d& = _DEST
    _DEST _CONSOLE
    PRINT t$
    _DEST d&
END SUB
