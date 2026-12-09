'$ENCODING:UTF8
$EXTENSIONS:MODULES, COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-09): the standard module Text in a code page 437 program whose file is UTF-8 (OpenSpec
' change utf8-strings, spec library/text: "The same answer in a code page 437 program", "In a code page 437
' program", "No code page 437 byte", and each scenario that names no encoding, as in v88_d1_text_utf8). Each byte
' is one character. QB64pe rejects it, at the first `[`; this program is judged by its output in
' tests\verification\diverged\.
IMPORT Text
ON ERROR GOTO handler
PRINT "same"; Text.Count("é─"); LEN("é─")
PRINT "count"; Text.Count("")
PRINT Text.Left$("ab", 5); Text.Mid$("ab", 3, 1); "."
PRINT Text.Left$("ab", -1)
PRINT "char"; ASC(Text.Char$(233)); ASC(Text.Char$(9472))
PRINT Text.Char$(26085)
PRINT Text.Code("")
PRINT "code"; Text.Code("é")
DIM c AS LIST OF LONG
c = Text.Codes("é─")
PRINT "codes"; c.Count; c[0]; c[1]; Text.FromCodes$(c) = "é─"
PRINT "valid"; Text.Valid(CHR$(195)); Text.Valid("")
FOR i = 128 TO 255: t$ = t$ + CHR$(i): NEXT
PRINT "round"; Text.Utf8ToCp437$(Text.Cp437ToUtf8$(t$)) = t$
SYSTEM
handler:
PRINT "error"; ERR; "at"; _ERRORLINE
RESUME NEXT
