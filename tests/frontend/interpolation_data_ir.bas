' TEST: ir
$EXTENSIONS:INTERPOLATION
$CONSOLE:ONLY
' Spec language/string-interpolation, "What is not an interpolated string", scenario "A DATA line": with the
' extension on, a DATA line's items are read as before (the twin interpolation_data_off_ir.bas has it off and
' the same items). `$"a{b}"` is one unquoted item, and the comment's `$"x"` is a comment.
DATA $"a{b}", "c{d}", e
READ s$, t$, u$ ' $"x"
REM $"x"
PRINT s$; t$; u$
