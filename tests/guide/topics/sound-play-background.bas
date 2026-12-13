' Plays a tune with PLAY in the background, with MB, while the loop goes on: a dot moves across the screen as the
' music plays. PLAY(0) gives the seconds of music still to play.
DIM x AS LONG
SCREEN _NEWIMAGE(320, 120, 32)
' Without MB, PLAY would hold the program until the last note.
PLAY "MB T150 O3 L8 C E G E F A G4 E C D4 C2"
DO
    _LIMIT 30
    x = (x + 4) MOD 320
    CLS
    _PRINTSTRING (8, 8), "The loop goes on while the tune plays."
    _PRINTSTRING (8, 28), "Seconds of music left:" + STR$(INT(PLAY(0) * 10) / 10)
    CIRCLE (x, 80), 8, _RGB32(255, 210, 0)
    _DISPLAY
LOOP UNTIL PLAY(0) = 0
CLS
_PRINTSTRING (8, 8), "The tune has ended. Press a key."
_DISPLAY
DO: _LIMIT 30: LOOP WHILE INKEY$ = ""
SYSTEM
