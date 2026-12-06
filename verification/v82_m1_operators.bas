$CONSOLE:ONLY
' Operators and literals (studies/58, R6): which operator binds tighter, what a comparison gives, how a literal
' with &H, &O or &B is read, and the exponent letters. Each line prints the value and, where it helps, what it
' would be with the other grouping.
DIM n AS INTEGER, s AS SINGLE
n = 3: s = 2.5

PRINT "precedence"
PRINT "-2 ^ 2:"; -2 ^ 2; "(-(2 ^ 2))"
PRINT "2 ^ -1:"; 2 ^ -1
PRINT "2 * 3 ^ 2:"; 2 * 3 ^ 2; "(2 * 9)"
PRINT "2 ^ 3 ^ 2:"; 2 ^ 3 ^ 2; "((2 ^ 3) ^ 2)"
PRINT "-n ^ 2:"; -n ^ 2
PRINT "7 \ 2 * 2:"; 7 \ 2 * 2; "(7 \ 4)"
PRINT "8 / 2 * 2:"; 8 / 2 * 2; "((8 / 2) * 2)"
PRINT "10 MOD 4 \ 2:"; 10 MOD 4 \ 2; "(10 MOD 2)"
PRINT "1 + 7 MOD 4:"; 1 + 7 MOD 4; "(1 + 3)"
PRINT "10 - 4 - 3:"; 10 - 4 - 3; "((10 - 4) - 3)"
PRINT "1 + 2 = 3:"; 1 + 2 = 3
PRINT "NOT 1 = 2:"; NOT 1 = 2; "(NOT (1 = 2))"
PRINT "NOT 0 AND 0:"; NOT 0 AND 0; "((NOT 0) AND 0)"
PRINT "1 OR 2 AND 0:"; 1 OR 2 AND 0; "(1 OR (2 AND 0))"
PRINT "1 XOR 1 OR 1:"; 1 XOR 1 OR 1; "(1 XOR (1 OR 1))"
' EQV and XOR give the same value in either order, since a EQV b is NOT (a XOR b), so this line cannot show which
' comes first; only the parser (crates\syntax\src\parser\expr.rs) says it.
PRINT "5 EQV 3 XOR 1:"; 5 EQV 3 XOR 1; "(5 EQV (3 XOR 1))"
PRINT "0 IMP 0 EQV 1:"; 0 IMP 0 EQV 1; "(0 IMP (0 EQV 1))"
PRINT "_NEGATE 0 AND 0:"; _NEGATE 0 AND 0; "((_NEGATE 0) AND 0)"
PRINT "1 AND 2 _ANDALSO 2:"; 1 AND 2 _ANDALSO 2; "((1 AND 2) _ANDALSO 2)"
PRINT "1 _ORELSE 0 _ANDALSO 0:"; 1 _ORELSE 0 _ANDALSO 0; "(1 _ORELSE (0 _ANDALSO 0))"

PRINT "comparisons"
PRINT "3 > 2; 2 > 3; 2 <> 2; 2 <= 2; 3 >= 4:"; 3 > 2; 2 > 3; 2 <> 2; 2 <= 2; 3 >= 4
PRINT "1 < 2 < 3:"; 1 < 2 < 3; "  3 > 2 > 1:"; 3 > 2 > 1
PRINT "(2 > 1) * 5:"; (2 > 1) * 5
PRINT "s = 2.5:"; s = 2.5
PRINT "strings"
PRINT "a < b:"; "a" < "b"; "  B < a:"; "B" < "a"; "  a = A:"; "a" = "A"
PRINT "ab < abc:"; "ab" < "abc"; "  empty < a:"; "" < "a"; "  abc > abd:"; "abc" > "abd"
PRINT "a < a + space:"; "a" < "a "; "  CHR$(200) > z:"; CHR$(200) > "z"

PRINT "radix literals"
PRINT "&HFF:"; &HFF; " &hff:"; &hff; " &H7FFF:"; &H7FFF; " &H8000:"; &H8000; " &HFFFF:"; &HFFFF
PRINT "&HFFFF + 0:"; &HFFFF + 0; " &HFFFF&:"; &HFFFF&; " &HFFFF%:"; &HFFFF%
PRINT "&H10000:"; &H10000; " &H7FFFFFFF:"; &H7FFFFFFF; " &H80000000:"; &H80000000; " &HFFFFFFFF:"; &HFFFFFFFF
PRINT "&HFFFFFFFF&&:"; &HFFFFFFFF&&; " &HFFFFFFFF~&:"; &HFFFFFFFF~&
PRINT "&H100000000:"; &H100000000; " &HFFFFFFFFFFFFFFFF:"; &HFFFFFFFFFFFFFFFF
PRINT "&HFFFFFFFFFFFFFFFF~&&:"; &HFFFFFFFFFFFFFFFF~&&
PRINT "&O777:"; &O777; " &O177777:"; &O177777; " &O37777777777:"; &O37777777777
PRINT "&B1010:"; &B1010; " &B11111111:"; &B11111111; " &B11111111%%:"; &B11111111%%; " &B1111111111111111:"; &B1111111111111111
PRINT "&HFF~%%:"; &HFF~%%; " &HFF%%:"; &HFF%%

PRINT "exponents"
PRINT "1E3:"; 1E3; " 1e3:"; 1e3; " 1D3:"; 1D3; " 1F3:"; 1F3; " 1E+3:"; 1E+3; " 1E-3:"; 1E-3
PRINT "1.23456789E3:"; 1.23456789E3; " 1.23456789D3:"; 1.23456789D3; " 1.23456789F3:"; 1.23456789F3
PRINT "1E3 / 3:"; 1E3 / 3; " 1D3 / 3:"; 1D3 / 3; " 1F3 / 3:"; 1F3 / 3
PRINT "1E20:"; 1E20; " 1D20:"; 1D20; " 1D300:"; 1D300; " 1.5E-10:"; 1.5E-10
PRINT "1234567:"; 1234567; " 12345678.5:"; 12345678.5; " 0.1:"; 0.1
SYSTEM
