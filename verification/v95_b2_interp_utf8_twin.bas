$CONSOLE:ONLY
' Verification (2026-12-14): the twin of v95_b1_interp_utf8 in plain QB64 (OpenSpec change
' string-interpolation): each interpolated string written as its text joined with + and _TOSTR$, each
' character beyond ASCII with CHR$ as the UTF-8 bytes v95_b1 stores. QB64pe records it; v95_b1 must print the
' same. The file is ASCII.
DIM n AS LONG, w AS STRING
n = 3: w = "caf" + CHR$(195) + CHR$(169)
PRINT _TOSTR$(n) + " " + CHR$(195) + CHR$(151) + " " + w + " " + CHR$(226) + CHR$(128) + CHR$(148) + " " + CHR$(194) + CHR$(161) + "ol" + CHR$(195) + CHR$(169) + "!"
PRINT LEN(w); _TOSTR$(LEN(w)); CHR$(194) + CHR$(171) + UCASE$(w) + CHR$(194) + CHR$(187)
SYSTEM
