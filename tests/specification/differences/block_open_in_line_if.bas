' The grammar lets a block that a single-line IF opens go on to later lines;
' the parser wants it closed on the IF's line (grammar-differences.list).
IF 1 THEN FOR i = 1 TO 2: PRINT i
NEXT
