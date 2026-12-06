$CONSOLE
$SCREENHIDE
' Run-time errors of particular arguments (studies/58, section 4.2 g): _FREEIMAGE of a page of the screen, of the
' screen made from an image, and of the image that is _DEST; _LASTBUTTON, _LASTAXIS and _LASTWHEEL before _DEVICES
' and with no device selected; CHDIR, MKDIR and RMDIR of folders that are missing, already there or not empty.
' Each runs on the hidden screen; the output goes to the console.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler

e = 0: _FREEIMAGE 0: Say "_FREEIMAGE 0: error" + STR$(e)
e = 0: _FREEIMAGE 1: Say "_FREEIMAGE 1: error" + STR$(e)
e = 0: _FREEIMAGE _DISPLAY: Say "_FREEIMAGE _DISPLAY: error" + STR$(e)
s& = _NEWIMAGE(64, 48, 32)
SCREEN s&
e = 0: _FREEIMAGE s&: Say "_FREEIMAGE of the image made the screen: error" + STR$(e)
SCREEN 0
e = 0: _FREEIMAGE s&: Say "the same image after SCREEN 0: error" + STR$(e)
d& = _NEWIMAGE(10, 10, 32)
_DEST d&: _SOURCE d&
e = 0: _FREEIMAGE d&: Say "_FREEIMAGE of _DEST and _SOURCE: error" + STR$(e) + ", then _DEST is _DISPLAY " + Yes$(_DEST = _DISPLAY) + ", _SOURCE is _DISPLAY " + Yes$(_SOURCE = _DISPLAY)
e = 0: _FREEIMAGE d&: Say "freed twice: error" + STR$(e)

e = 0: x = _LASTBUTTON(1): Say "_LASTBUTTON(1) before _DEVICES:" + STR$(x) + ", error" + STR$(e)
e = 0: x = _LASTAXIS(2): Say "_LASTAXIS(2) before _DEVICES:" + STR$(x) + ", error" + STR$(e)
e = 0: x = _LASTWHEEL(2): Say "_LASTWHEEL(2) before _DEVICES:" + STR$(x) + ", error" + STR$(e)
e = 0: x = _LASTBUTTON: Say "_LASTBUTTON with no device selected: error" + STR$(e)
e = 0: x = _LASTBUTTON(3): Say "_LASTBUTTON(3): error" + STR$(e)
e = 0: x = _LASTBUTTON(0): Say "_LASTBUTTON(0): error" + STR$(e)

ON ERROR GOTO 0
f$ = "v82s1dir"
IF _FILEEXISTS(f$ + "/inner/a.txt") THEN KILL f$ + "/inner/a.txt"
IF _DIREXISTS(f$ + "/inner") THEN RMDIR f$ + "/inner"
IF _DIREXISTS(f$) THEN RMDIR f$
ON ERROR GOTO handler
e = 0: CHDIR "v82s1missing": Say "CHDIR of a missing folder: error" + STR$(e)
e = 0: RMDIR "v82s1missing": Say "RMDIR of a missing folder: error" + STR$(e)
e = 0: MKDIR "v82s1missing/inner": Say "MKDIR in a missing folder: error" + STR$(e)
e = 0: MKDIR f$: Say "MKDIR: error" + STR$(e)
e = 0: MKDIR f$: Say "MKDIR of a folder already there: error" + STR$(e)
e = 0: MKDIR f$ + "/inner": Say "MKDIR inside it: error" + STR$(e)
e = 0: RMDIR f$: Say "RMDIR of a folder not empty: error" + STR$(e)
OPEN f$ + "/inner/a.txt" FOR OUTPUT AS #1: CLOSE #1
e = 0: MKDIR f$ + "/inner/a.txt": Say "MKDIR of a name a file has: error" + STR$(e)
e = 0: RMDIR f$ + "/inner/a.txt": Say "RMDIR of a file: error" + STR$(e)
e = 0: CHDIR f$ + "/inner/a.txt": Say "CHDIR to a file: error" + STR$(e)
e = 0: CHDIR "": Say "CHDIR of an empty string: error" + STR$(e)
e = 0: MKDIR "": Say "MKDIR of an empty string: error" + STR$(e)
e = 0: RMDIR "": Say "RMDIR of an empty string: error" + STR$(e)
KILL f$ + "/inner/a.txt"
e = 0: RMDIR f$ + "/inner": Say "RMDIR of the empty folder: error" + STR$(e)
e = 0: RMDIR f$: Say "RMDIR of the outer folder: error" + STR$(e) + ", still there " + Yes$(_DIREXISTS(f$))
SYSTEM

handler:
e = ERR
RESUME NEXT

SUB Say (t$)
    d& = _DEST
    _DEST _CONSOLE
    PRINT t$
    _DEST d&
END SUB

FUNCTION Yes$ (b AS LONG)
    IF b THEN Yes$ = "yes" ELSE Yes$ = "no"
END FUNCTION
