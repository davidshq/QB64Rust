$STRINGS:UTF8
$EXTENSIONS:MODULES, COLLECTIONS
$CONSOLE:ONLY
' Verification (2026-12-09): the standard module Text in a UTF-8 program (OpenSpec change utf8-strings, spec
' library/text, every scenario; spec language/modules, "A standard module" and "An error in a standard module").
' No text.bas stands in this folder. An error the module raises is raised at the caller's line. Its twin for the
' scenarios that name no encoding is v88_d2_text_cp437. QB64pe rejects it, at the first `[`; this program is
' judged by its output in tests\verification\diverged\.
IMPORT Text
ON ERROR GOTO handler
PRINT "imported"; Text.Count("東京")
s$ = "Zürich"
PRINT "count"; LEN(s$); Text.Count(s$); Text.Count(""); Text.Count("a" + CHR$(195))
s$ = "日本語"
PRINT Text.Left$(s$, 1); "|"; Text.Mid$(s$, 2, 1); "|"; Text.Right$(s$, 1)
PRINT Text.Left$("ab", 5); Text.Mid$("ab", 3, 1); "."
PRINT Text.Left$("ab", -1)
s$ = CHR$(195) + "b"
PRINT "kept"; ASC(Text.Left$(s$, 1))
PRINT "char"; LEN(Text.Char$(233)); LEN(Text.Char$(26085)); Text.Char$(65)
PRINT Text.Char$(55296)
PRINT "code"; Text.Code("日本"); ASC("日本")
PRINT Text.Code("")
DIM c AS LIST OF LONG
c = Text.Codes("aé")
PRINT "codes"; c.Count; c[1]
PRINT Text.FromCodes$(c) = "aé"
c = Text.Codes("日本")
c.Reverse
PRINT Text.FromCodes$(c) = "本日"
PRINT "valid"; Text.Valid("日"); Text.Valid(LEFT$("日", 2)); Text.Valid("")
FOR i = 128 TO 255: t$ = t$ + CHR$(i): NEXT
PRINT "round"; Text.Utf8ToCp437$(Text.Cp437ToUtf8$(t$)) = t$
PRINT Text.Utf8ToCp437$("a日")
' The argument is not changed: n& stays 5.
n& = 5
PRINT Text.Mid$("abcdefgh", 2, n&); n&
SYSTEM
handler:
PRINT "error"; ERR; "at"; _ERRORLINE
RESUME NEXT
