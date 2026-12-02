$CONSOLE
$SCREENHIDE
' _LOADFONT's options and index, and the built-in fonts of _FONT (studies/58, R3). The fonts are Windows' own,
' found in its font folder: cour.ttf (fixed width), arial.ttf, cambria.ttc (a collection of two fonts) and
' coure.fon (a bitmap font). Each value is taken on the hidden screen and printed to the console.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler
SCREEN _NEWIMAGE(200, 100, 32)
_DEST _CONSOLE

PRINT "MONOSPACE and AUTOMONO: _FONTWIDTH, 0 for a font of varying width"
PRINT " arial:"; FW(_LOADFONT("arial.ttf", 20)); " arial MONOSPACE:"; FW(_LOADFONT("arial.ttf", 20, "MONOSPACE"));
PRINT " arial AUTOMONO:"; FW(_LOADFONT("arial.ttf", 20, "AUTOMONO"))
PRINT " cour:"; FW(_LOADFONT("cour.ttf", 20)); " cour AUTOMONO:"; FW(_LOADFONT("cour.ttf", 20, "automono"))

PRINT "BOLD, ITALIC and UNDERLINE change nothing: _UPRINTWIDTH of Wil"
PRINT " arial:"; UW(_LOADFONT("arial.ttf", 20)); " BOLD:"; UW(_LOADFONT("arial.ttf", 20, "BOLD"));
PRINT " ITALIC:"; UW(_LOADFONT("arial.ttf", 20, "ITALIC")); " UNDERLINE:"; UW(_LOADFONT("arial.ttf", 20, "UNDERLINE"))

PRINT "DONTBLEND: pixels of the text that are neither the background nor the text's color"
PRINT " arial:"; Edges(_LOADFONT("arial.ttf", 20)); " arial DONTBLEND:"; Edges(_LOADFONT("arial.ttf", 20, "DONTBLEND"))

PRINT "the index of a font in a collection: _UFONTHEIGHT, which differs between Cambria and Cambria Math"
PRINT " cambria.ttc:"; LS(_LOADFONT("cambria.ttc", 20)); " 0:"; LS(_LOADFONT("cambria.ttc", 20, , 0));
PRINT " 1:"; LS(_LOADFONT("cambria.ttc", 20, , 1)); " -1:"; LS(_LOADFONT("cambria.ttc", 20, , -1));
PRINT " 2, no such font:"; _LOADFONT("cambria.ttc", 20, , 2)

PRINT "other files"
f& = _LOADFONT("coure.fon", 13)
PRINT " coure.fon:"; f& > 0; " height"; _FONTHEIGHT(f&)
PRINT " no such file:"; _LOADFONT("v82_no_such_font.ttf", 20)
OPEN "v82_f1.txt" FOR OUTPUT AS #1: PRINT #1, "not a font": CLOSE #1
PRINT " a text file:"; _LOADFONT("v82_f1.txt", 20)
KILL "v82_f1.txt"
e = 0: f& = _LOADFONT("arial.ttf", 0)
PRINT " size 0:"; f&; " error"; e

PRINT "MEMORY: the first argument holds the font file's bytes"
OPEN ENVIRON$("SystemRoot") + "\Fonts\cour.ttf" FOR BINARY AS #1
d$ = SPACE$(LOF(1)): GET #1, , d$: CLOSE #1
f& = _LOADFONT(d$, 20, "MEMORY, MONOSPACE")
PRINT " cour from memory:"; f& > 0; FW(f&)

PRINT "the built-in fonts"
t& = _NEWIMAGE(40, 10, 0)
FOR f = 8 TO 17
    e = 0
    _FONT f, t&
    te = e
    e = 0
    _FONT f, 0
    PRINT " _FONT"; f; ": text image error"; te; " graphics error"; e;
    e = 0: w = _FONTWIDTH(f): PRINT " _FONTWIDTH"; w; " error"; e
NEXT
_FONT 16, 0
e = 0: _FONT _LOADFONT("arial.ttf", 16), t&
PRINT " arial on a text image: error"; e
e = 0: _FONT _LOADFONT("cour.ttf", 16, "MONOSPACE"), t&
PRINT " cour MONOSPACE on a text image: error"; e; " _FONT of it"; _FONT(t&) >= 32

PRINT "_FREEFONT"
e = 0: _FREEFONT 16
PRINT " a built-in font: error"; e
f& = _LOADFONT("arial.ttf", 20)
_FONT f&, 0
e = 0: _FREEFONT f&
PRINT " the font in use: error"; e
_FONT 16, 0
e = 0: _FREEFONT f&
PRINT " after _FONT 16: error"; e
SYSTEM

handler:
e = ERR
RESUME NEXT

FUNCTION FW (f&)
    FW = _FONTWIDTH(f&)
END FUNCTION

FUNCTION LS (f&)
    LS = _UFONTHEIGHT(f&)
END FUNCTION

FUNCTION UW (f&)
    UW = _UPRINTWIDTH("Wil", 0, f&)
END FUNCTION

FUNCTION Edges (f&)
    i& = _NEWIMAGE(100, 40, 32)
    _DEST i&
    CLS , _RGB32(0, 0, 0)
    _FONT f&
    COLOR _RGB32(255, 255, 255), _RGB32(0, 0, 0)
    _PRINTMODE _KEEPBACKGROUND
    _PRINTSTRING (2, 2), "Wil"
    _SOURCE i&
    n = 0
    FOR y = 0 TO 39
        FOR x = 0 TO 99
            p~& = POINT(x, y)
            IF p~& <> _RGB32(0, 0, 0) AND p~& <> _RGB32(255, 255, 255) THEN n = n + 1
        NEXT
    NEXT
    _DEST _CONSOLE: _SOURCE 0
    _FREEIMAGE i&
    Edges = n
END FUNCTION
