$CONSOLE:ONLY
' The numeric types (studies/58, R4): each type's size in bytes, and its smallest and largest value. An integer
' variable is set to its largest value and then one more, which wraps to the smallest. A float is set to its
' largest finite value. _FLOAT's is not printed: in QB64pe the literal 1.189731495357231765F+4932 is infinite,
' and PRINT shows an infinity with stray digits (D-010). `reference.py render` writes the types appendix from the lines that start with "type".
DIM b AS _BYTE, ub AS _UNSIGNED _BYTE, i AS INTEGER, ui AS _UNSIGNED INTEGER
DIM l AS LONG, ul AS _UNSIGNED LONG, q AS _INTEGER64, uq AS _UNSIGNED _INTEGER64
DIM o AS _OFFSET, uo AS _UNSIGNED _OFFSET, t AS _BIT, ut AS _UNSIGNED _BIT, t4 AS _BIT * 4, ut4 AS _UNSIGNED _BIT * 4
DIM s AS SINGLE, d AS DOUBLE, f AS _FLOAT

b = 127: PRINT "type _BYTE|%%|"; LEN(b); "|"; b; "|";: b = b + 1: PRINT b
ub = 255: PRINT "type _UNSIGNED _BYTE|~%%|"; LEN(ub); "|"; ub; "|";: ub = ub + 1: PRINT ub
i = 32767: PRINT "type INTEGER|%|"; LEN(i); "|"; i; "|";: i = i + 1: PRINT i
ui = 65535: PRINT "type _UNSIGNED INTEGER|~%|"; LEN(ui); "|"; ui; "|";: ui = ui + 1: PRINT ui
l = 2147483647: PRINT "type LONG|&|"; LEN(l); "|"; l; "|";: l = l + 1: PRINT l
ul = 4294967295: PRINT "type _UNSIGNED LONG|~&|"; LEN(ul); "|"; ul; "|";: ul = ul + 1: PRINT ul
q = 9223372036854775807: PRINT "type _INTEGER64|&&|"; LEN(q); "|"; q; "|";: q = q + 1: PRINT q
uq = 18446744073709551615: PRINT "type _UNSIGNED _INTEGER64|~&&|"; LEN(uq); "|"; uq; "|";: uq = uq + 1: PRINT uq
o = 9223372036854775807: PRINT "type _OFFSET|%&|"; LEN(o); "|"; o; "|";: o = o + 1: PRINT o
uo = 18446744073709551615: PRINT "type _UNSIGNED _OFFSET|~%&|"; LEN(uo); "|"; uo; "|";: uo = uo + 1: PRINT uo
t = 0: PRINT "type _BIT|`|-|"; t; "|";: t = t + 1: PRINT t
ut = 1: PRINT "type _UNSIGNED _BIT|~`|-|"; ut; "|";: ut = ut + 1: PRINT ut
t4 = 7: PRINT "type _BIT * 4|`4|-|"; t4; "|";: t4 = t4 + 1: PRINT t4
ut4 = 15: PRINT "type _UNSIGNED _BIT * 4|~`4|-|"; ut4; "|";: ut4 = ut4 + 1: PRINT ut4
s = 3.402823E+38: PRINT "type SINGLE|!|"; LEN(s); "|"; s; "|"; -s
d = 1.797693134862315D+308: PRINT "type DOUBLE|#|"; LEN(d); "|"; d; "|"; -d
PRINT "type _FLOAT|##|"; LEN(f); "|-|-"
SYSTEM
