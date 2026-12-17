' TEST: ir
$CONSOLE:ONLY
' Spec language/string-interpolation, "What is not an interpolated string", scenario "A DATA line": the twin
' of interpolation_data_ir.bas with the extension off. Its data items are the same.
DATA $"a{b}", "c{d}", e
READ s$, t$, u$ ' $"x"
REM $"x"
PRINT s$; t$; u$
