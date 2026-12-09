'$INCLUDE:'v88_inc/box.bi'
$STRINGS:UTF8
$CONSOLE:ONLY
' Verification (2026-12-09): a code page 437 include file in a UTF-8 program (OpenSpec change utf8-strings, spec
' language/unicode-strings, "Text of a code page 437 file in a UTF-8 program" and "Below an include line").
' v88_inc\box.bi declares code page 437 and holds CONST BAR$ as the single byte 0xC4 and CTRL$ as the byte 0x03;
' its include line stands above the $STRINGS line, which still covers it. QB64pe rejects the $STRINGS line; this
' program is judged by its output in tests\verification\diverged\.
PRINT LEN(BAR$); BAR$ = "─"
PRINT LEN(CTRL$); ASC(CTRL$)
PRINT ASC(BAR$); ASC(BAR$, 2); ASC(BAR$, 3)
SYSTEM
