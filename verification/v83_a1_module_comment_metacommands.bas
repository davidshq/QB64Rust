$CONSOLE:ONLY
' Verification (modules, design B, measurement 1): unknown metacommands inside comments, before and after code.
'$MODULE: Words
'$EXPORT: Words.Tidy, Words.Pad
'$IMPORT: Other
REM $MODULE: Words
PRINT "ok" '$EXPORT: Words.Tidy
'$MODULE: Again
SYSTEM
