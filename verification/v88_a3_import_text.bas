$CONSOLE:ONLY
' Verification (2026-12-09): `IMPORT Text`, the standard module, with no $EXTENSIONS line and no text.bas
' anywhere (OpenSpec change utf8-strings). What QB64pe gives is recorded here; `v84_a4` imports a module of
' the program's own.
IMPORT Text
PRINT "after the line"
SYSTEM
