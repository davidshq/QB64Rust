$CONSOLE:ONLY
' _SAVEIMAGE's format words and file names, and the handles and modes of _COPYIMAGE (studies/58, R3). Each file
' saved is named by the bytes it starts with, then removed.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler
h& = _NEWIMAGE(4, 2, 32)
_DEST h&: CLS , _RGB32(255, 0, 0): _DEST _CONSOLE

PRINT "_SAVEIMAGE: the format"
Try "v82_i1a", h&, "", "v82_i1a.png"
Try "v82_i1b", h&, "BMP", "v82_i1b.bmp"
Try "v82_i1c", h&, "qoi", "v82_i1c.qoi"
Try "v82_i1d", h&, "tga", "v82_i1d.tga"
Try "v82_i1e", h&, "JPG", "v82_i1e.jpg"
Try "v82_i1f", h&, "hdr", "v82_i1f.hdr"
Try "v82_i1g", h&, "gif", "v82_i1g.gif"
Try "v82_i1h", h&, "ico", "v82_i1h.ico"
Try "v82_i1i.bmp", h&, "", "v82_i1i.bmp"
Try "v82_i1j.BMP", h&, "png", "v82_i1j.BMP"
Try "v82_i1k.txt", h&, "", "v82_i1k.txt.png"
Try "v82_i1l.txt", h&, "gif", "v82_i1l.txt.gif"
Try "v82_i1m", h&, "gif png", "v82_i1m.png"
Try "v82_i1n", h&, "xyz", "v82_i1n.png"
Try "v82_i1o", h&, "jpeg", "v82_i1o.png"

PRINT "_SAVEIMAGE: the handle"
e = 0: _SAVEIMAGE "", h&: PRINT "empty name: error"; e
e = 0: _SAVEIMAGE "v82_i1p", -12345: PRINT "no such image: error"; e
_FREEIMAGE h&
e = 0: _SAVEIMAGE "v82_i1q", h&: PRINT "a freed image: error"; e
h& = _NEWIMAGE(4, 2, 32)
e = 0: _SAVEIMAGE "v82_i1r", 0: PRINT "page 0: error"; e; Size$("v82_i1r.png")
e = 0: _SAVEIMAGE "v82_i1s", 1: PRINT "page 1: error"; e; Size$("v82_i1s.png")
e = 0: _SAVEIMAGE "v82_i1t": PRINT "left out: error"; e; Size$("v82_i1t.png")
t& = _NEWIMAGE(10, 3, 0)
_SAVEIMAGE "v82_i1u", t&: PRINT "a text image of 10 by 3:"; Size$("v82_i1u.png")
_FONT 8, t&
_SAVEIMAGE "v82_i1v", t&: PRINT "the same with font 8:"; Size$("v82_i1v.png")

PRINT "_COPYIMAGE"
g& = _NEWIMAGE(4, 2, 256)
CopyMode h&, -1, "32-bit"
CopyMode h&, 32, "32-bit, 32"
CopyMode h&, 256, "32-bit, 256"
CopyMode g&, -1, "256-color"
CopyMode g&, 256, "256-color, 256"
CopyMode g&, 32, "256-color, 32"
CopyMode g&, 13, "256-color, 13"
CopyMode g&, 33, "256-color, 33"
CopyMode t&, -1, "text"
CopyMode t&, 0, "text, 0"
e = 0: c& = _COPYIMAGE(h&, 33)
PRINT "32-bit, 33: error"; e; " a handle below -1:"; c& < -1
e = 0: c& = _COPYIMAGE(0)
PRINT "page 0: error"; e; " handle"; c& < -1;
IF e = 0 THEN PRINT _WIDTH(c&); _HEIGHT(c&); _PIXELSIZE(c&) ELSE PRINT
e = 0: c& = _COPYIMAGE(1): PRINT "page 1: error"; e
e = 0: c& = _COPYIMAGE(-12345): PRINT "no such image: error"; e; " handle"; c&
SYSTEM

handler:
e = ERR
RESUME NEXT

SUB Try (n$, h&, req$, saved$)
    e = 0
    IF req$ = "" THEN _SAVEIMAGE n$, h& ELSE _SAVEIMAGE n$, h&, req$
    PRINT "_SAVEIMAGE "; CHR$(34); n$; CHR$(34);
    IF req$ <> "" THEN PRINT ", "; CHR$(34); req$; CHR$(34);
    PRINT ": error"; e; " ";
    IF _FILEEXISTS(saved$) THEN
        PRINT saved$; " starts "; Head$(saved$)
        KILL saved$
    ELSE
        PRINT saved$; " not there"
    END IF
END SUB

FUNCTION Head$ (n$)
    OPEN n$ FOR BINARY AS #9
    r$ = ""
    FOR k = 1 TO 4
        GET #9, k, b~%%
        IF b~%% >= 33 AND b~%% < 127 THEN r$ = r$ + CHR$(b~%%) ELSE r$ = r$ + "<" + LTRIM$(STR$(b~%%)) + ">"
    NEXT
    CLOSE #9
    Head$ = r$
END FUNCTION

FUNCTION Size$ (n$)
    IF NOT _FILEEXISTS(n$) THEN Size$ = " (no file)": EXIT FUNCTION
    i& = _LOADIMAGE(n$, 32)
    Size$ = STR$(_WIDTH(i&)) + " by" + STR$(_HEIGHT(i&))
    _FREEIMAGE i&
    KILL n$
END FUNCTION

SUB CopyMode (src&, m, label$)
    e = 0
    IF m < 0 THEN c& = _COPYIMAGE(src&) ELSE c& = _COPYIMAGE(src&, m)
    PRINT label$; ": error"; e; " handle"; c& < -1;
    IF c& < -1 THEN PRINT " pixel size"; _PIXELSIZE(c&) ELSE PRINT " handle"; c&
END SUB
