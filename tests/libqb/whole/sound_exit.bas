$CONSOLE:ONLY
' A program that ends while the audio engine still decodes MIDI sounds: it passes by its exit status, 37 (EXIT_STATUS in
' tools\libqb\unit_tests.py). QB64pe's code, built by QB64Rust, crashes on Linux: at exit it frees the table of instruments
' before it ends the thread that decodes with it (DIVERGENCES-QB64PE.md D-128). Without a sound device it passes.
DIM t AS STRING, i AS LONG, k AS LONG, h AS LONG
FOR k = 1 TO 4
    t = ""
    FOR i = 1 TO 20
        t = t + CHR$(0) + CHR$(&H90) + CHR$(40 + i + k) + CHR$(64)
        t = t + CHR$(&H60) + CHR$(&H80) + CHR$(40 + i + k) + CHR$(0)
    NEXT
    t = t + CHR$(0) + CHR$(&HFF) + CHR$(&H2F) + CHR$(0)
    t = "MTrk" + CHR$(0) + CHR$(0) + CHR$(0) + CHR$(LEN(t)) + t
    h = _SNDOPEN("MThd" + CHR$(0) + CHR$(0) + CHR$(0) + CHR$(6) + CHR$(0) + CHR$(0) + CHR$(0) + CHR$(1) + CHR$(0) + CHR$(96) + t, "memory")
NEXT
SYSTEM 37
