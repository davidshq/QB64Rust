$CONSOLE:ONLY
' DRAW's commands, each from the point (50, 50) of a 256-color image (studies/58, R3). For each string the
' program prints where the graphics cursor ends (POINT(0), POINT(1)), how many pixels are not 0 and the box
' around them. The image is cleared with _PUTIMAGE and the start is set with "BM50,50", so that the color, the
' angle and the scale carry from one DRAW to the next. Then: what resets them, X and = with VARPTR$, the errors.
DIM SHARED img AS LONG, blank AS LONG, e AS INTEGER
img = _NEWIMAGE(100, 100, 256)
blank = _NEWIMAGE(100, 100, 256)
ON ERROR GOTO handler

Try "C3 E10"
Try "F10"
Try "G10"
Try "H10"
Try "U R D L"
Try "M70,60"
Try "M+10,-5"
Try "M-10,+5"
Try "B R10"
Try "BM10,10"
Try "N R10"
Try "NU10 ND10"
Try "c4 r10 d5"
Try "R5;D5"
Try "C3 R2.5"
Try "R-10"

' The angle and the scale carry from one DRAW to the next.
Try "A1 R10"
Try "R10"
Try "A2 R10"
Try "A3 R10"
Try "A0 R10"
Try "TA45 R10"
Try "TA-90 R10"
Try "TA0 S8 R10"
Try "R10"
Try "S2 R10"
Try "S4 R10"

' So does the color, until a graphics statement with a color sets it.
Try "C7 R10"
Try "R10"
Wipe
_DEST img
PSET (99, 99), 9
DRAW "BM50,50 R10"
Report "PSET (99, 99), 9 then R10"

' CLS sets the angle and the scale back.
Try "TA90 S8"
_DEST img
CLS
DRAW "BM50,50 R10"
Report "TA90 S8, CLS, then R10"

Try "BM40,40 C3 R20 D20 L20 U20 BM50,50 P4,3"

' X runs the commands of another string; = takes a number from a variable.
sub$ = "C5 R10"
Try "X" + VARPTR$(sub$)
n% = 7
Try "C3 R=" + VARPTR$(n%)
d# = 4
Try "D=" + VARPTR$(d#)

' Errors: a command stops at the error, after what came before it.
Try "R5 Q R5"
Try "A4"
Try "M10"
Try "C1.5"
Try "S-1"
Try "TB"
Try "M"
t& = _NEWIMAGE(40, 10, 0)
_DEST t&
e = 0
DRAW "R10"
_DEST _CONSOLE
PRINT "DRAW on a text image: error"; e
SYSTEM

handler:
e = ERR
RESUME NEXT

SUB Wipe
    _PUTIMAGE , blank, img
    e = 0
END SUB

SUB Try (cmd$)
    Wipe
    _DEST img
    DRAW "BM50,50"
    DRAW cmd$
    ' The bytes of VARPTR$ are an offset, not shown.
    show$ = cmd$
    p = INSTR(cmd$, "=")
    IF p = 0 AND LEFT$(cmd$, 1) = "X" THEN p = 1
    IF p THEN show$ = LEFT$(cmd$, p) + "<VARPTR$>"
    Report show$
END SUB

SUB Report (label$)
    _SOURCE img
    x = POINT(0): y = POINT(1)
    n = 0: x1 = 999: y1 = 999: x2 = -1: y2 = -1: c = 0
    FOR j = 0 TO 99
        FOR i = 0 TO 99
            IF POINT(i, j) <> 0 THEN
                n = n + 1
                IF c = 0 THEN c = POINT(i, j)
                IF i < x1 THEN x1 = i
                IF i > x2 THEN x2 = i
                IF j < y1 THEN y1 = j
                IF j > y2 THEN y2 = j
            END IF
        NEXT
    NEXT
    c2 = POINT(51, 51)
    _DEST _CONSOLE
    PRINT label$; " -> end"; x; y; " pixels"; n;
    IF n THEN PRINT " color"; c; " box"; x1; y1; x2; y2;
    PRINT " (51,51)"; c2; " error"; e
END SUB
