$CONSOLE:ONLY
' Verification (2026-11-29, the community programs): an included file that names its own include with a
' leading slash. QB64pe adds the including file's folder to the name as text (qb64pe.bas line 3133), so
' '/sub/b.bi' in v78_inc\a.bi is v78_inc\sub\b.bi, not a file at the root of the drive. b.bi then includes
' '\..\c.bi', a leading backslash and a step up, which is v78_inc\c.bi. QBPool of the QB64-PE Museum
' includes its files this way ('/../fzxNGN/typesAndConstants/fzxNGNTypes.bas').
'$INCLUDE:'v78_inc/a.bi'
SYSTEM
