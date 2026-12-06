$CONSOLE:ONLY
' _LOADIMAGE's modes, requirement words and file formats (studies/58, R3). The program saves a 4 by 2 image of
' three colors in each format _SAVEIMAGE writes, loads each back, and prints the size, the pixel size and pixels.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler

src& = _NEWIMAGE(4, 2, 32)
_DEST src&
CLS , _RGB32(255, 0, 0)
PSET (1, 0), _RGB32(0, 0, 255)
PSET (2, 1), _RGB32(0, 255, 0)
_DEST _CONSOLE

PRINT "formats, loaded as 32-bit"
DATA png,bmp,tga,qoi,gif,jpg,ico,hdr,""
DO
    READ f$
    IF f$ = "" THEN EXIT DO
    _SAVEIMAGE "v82_d1." + f$, src&
    h& = _LOADIMAGE("v82_d1." + f$, 32)
    PRINT f$; ":";
    IF h& < -1 THEN
        _SOURCE h&
        PRINT _WIDTH(h&); _HEIGHT(h&); " first pixel "; HEX$(POINT(0, 0));
        IF f$ <> "jpg" THEN PRINT " blue at (1,0) "; HEX$(POINT(1, 0)) ELSE PRINT
        _FREEIMAGE h&
    ELSE
        PRINT " handle"; h&
    END IF
LOOP

PRINT "a file with another extension is read by its contents"
_SAVEIMAGE "v82_d1.png", src&
OPEN "v82_d1.png" FOR BINARY AS #1: d$ = SPACE$(LOF(1)): GET #1, , d$: CLOSE #1
OPEN "v82_d1.dat" FOR BINARY AS #1: PUT #1, , d$: CLOSE #1
h& = _LOADIMAGE("v82_d1.dat", 32)
PRINT "a PNG named .dat:"; h& < -1

PRINT "MEMORY: the first argument holds the file's bytes"
h& = _LOADIMAGE(d$, 32, "memory")
_SOURCE h&
PRINT "loaded:"; h& < -1; _WIDTH(h&); _HEIGHT(h&); HEX$(POINT(1, 0))

PRINT "modes"
h& = _LOADIMAGE("v82_d1.png", 256)
PRINT "256: pixel size"; _PIXELSIZE(h&); " indexes"; Indexes$(h&); " entry 0 "; HEX$(_PALETTECOLOR(0, h&))
h& = _LOADIMAGE("v82_d1.png", 257)
PRINT "257: pixel size"; _PIXELSIZE(h&); " indexes"; Indexes$(h&); " entries"; Entries$(h&)
h& = _LOADIMAGE("v82_d1.png", 256, "ADAPTIVE")
PRINT "256 with ADAPTIVE: indexes"; Indexes$(h&); " entries"; Entries$(h&)
h& = _LOADIMAGE("v82_d1.png", 32, "adaptive")
PRINT "32 with ADAPTIVE: pixel size"; _PIXELSIZE(h&)
e = 0
h& = _LOADIMAGE("v82_d1.png", 16)
PRINT "16: handle"; h&; " error"; e
e = 0
h& = _LOADIMAGE("v82_d1.png", 0)
PRINT "0: handle"; h&; " error"; e

PRINT "the mode left out follows _DEST"
h& = _LOADIMAGE("v82_d1.png")
PRINT "with _DEST the console: pixel size"; _PIXELSIZE(h&)
_DEST _NEWIMAGE(10, 10, 256)
h& = _LOADIMAGE("v82_d1.png")
_DEST _CONSOLE
PRINT "with _DEST a 256-color image: pixel size"; _PIXELSIZE(h&)
_DEST _NEWIMAGE(10, 10, 32)
h& = _LOADIMAGE("v82_d1.png")
_DEST _CONSOLE
PRINT "with _DEST a 32-bit image: pixel size"; _PIXELSIZE(h&)

PRINT "scalers"
DATA SXBR2,SXBR3,SXBR4,MMPX2,HQ2XA,HQ2XB,HQ3XA,HQ3XB,sxbr2,NONE,""
DO
    READ s$
    IF s$ = "" THEN EXIT DO
    h& = _LOADIMAGE("v82_d1.png", 32, s$)
    PRINT s$; ":"; _WIDTH(h&); _HEIGHT(h&)
LOOP
h& = _LOADIMAGE("v82_d1.png", 256, "HQ2XA")
PRINT "HQ2XA in mode 256:"; _WIDTH(h&); _HEIGHT(h&); _PIXELSIZE(h&)
h& = _LOADIMAGE(d$, 32, "MEMORY, SXBR2")
PRINT "MEMORY, SXBR2:"; _WIDTH(h&); _HEIGHT(h&)

PRINT "failures"
PRINT "no such file:"; _LOADIMAGE("v82_d1_none.png", 32)
PRINT "empty name:"; _LOADIMAGE("", 32)
OPEN "v82_d1.txt" FOR OUTPUT AS #1: PRINT #1, "not an image": CLOSE #1
PRINT "a text file:"; _LOADIMAGE("v82_d1.txt", 32)

DATA png,bmp,tga,qoi,gif,jpg,ico,hdr,dat,txt
FOR i = 1 TO 10
    READ f$
    KILL "v82_d1." + f$
NEXT
SYSTEM

handler:
e = ERR
RESUME NEXT

FUNCTION Indexes$ (h&)
    _SOURCE h&
    s$ = ""
    FOR y = 0 TO 1
        FOR x = 0 TO 3
            s$ = s$ + STR$(POINT(x, y))
        NEXT
    NEXT
    Indexes$ = s$
END FUNCTION

FUNCTION Entries$ (h&)
    Entries$ = " " + HEX$(_PALETTECOLOR(0, h&)) + " " + HEX$(_PALETTECOLOR(1, h&)) + " " + HEX$(_PALETTECOLOR(2, h&))
END FUNCTION
