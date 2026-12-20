$CONSOLE:ONLY
' Verification (2026-12-19): _LOADIMAGE of an ICO file whose image has 16 bits per pixel, and of one with 15, each
' with a mask. The program writes each file: 2 by 2 pixels, the lower row red and green, the upper row blue and
' white, and a mask that makes the red pixel transparent. A pixel is 5 bits of each color (555), as an
' uncompressed 16-bit bitmap always is. QB64pe reads 16 bits as 565, lacks a break after that case, so that it
' decodes the pixels again as 24-bit ones, and swaps red and blue at both depths. QB64Rust prints the four colors
' as the file has them, the red one with alpha 0. The third file says that color masks follow its header
' (BI_BITFIELDS), which QB64Rust does not read: it does not load (DIVERGENCES-QB64PE.md D-108). Judged by the
' output in tests\verification\diverged.
Show 16, 0
Show 15, 0
Show 16, 3
SYSTEM

SUB Show (bits AS INTEGER, compression AS LONG)
    DIM f AS STRING, h AS LONG, x AS LONG, y AS LONG
    ' The directory: one image of 2 by 2 pixels, 56 bytes at offset 22.
    f = MKI$(0) + MKI$(1) + MKI$(1)
    f = f + CHR$(2) + CHR$(2) + CHR$(0) + CHR$(0) + MKI$(1) + MKI$(bits) + MKL$(56) + MKL$(22)
    ' The bitmap header: its height counts the mask too.
    f = f + MKL$(40) + MKL$(2) + MKL$(4) + MKI$(1) + MKI$(bits) + MKL$(compression) + STRING$(20, 0)
    ' The pixels, the lower row first.
    f = f + MKI$(&H7C00) + MKI$(&H03E0) + MKI$(&H001F) + MKI$(&H7FFF)
    ' The mask, 4 bytes a row: the lower row's first pixel is transparent.
    f = f + CHR$(&H80) + STRING$(3, 0) + STRING$(4, 0)
    OPEN "v90_a6.ico" FOR BINARY AS #1
    PUT #1, , f
    CLOSE #1
    h = _LOADIMAGE("v90_a6.ico", 32)
    KILL "v90_a6.ico"
    IF h >= -1 THEN PRINT bits; "not loaded": EXIT SUB
    PRINT bits; _WIDTH(h); _HEIGHT(h)
    _SOURCE h
    FOR y = 0 TO 1
        FOR x = 0 TO 1
            PRINT HEX$(POINT(x, y)); " ";
        NEXT
        PRINT
    NEXT
    _SOURCE 0
    _FREEIMAGE h
END SUB
