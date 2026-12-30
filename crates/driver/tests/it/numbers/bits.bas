$CONSOLE:ONLY
' The operators on bits, the short-circuit operators, signs, and the functions that set a bit.
DIM u AS _UNSIGNED LONG, b AS _UNSIGNED _BYTE, w AS _UNSIGNED INTEGER, v AS _UNSIGNED _INTEGER64, k AS _UNSIGNED _BIT * 3
DIM n AS INTEGER, flags AS _UNSIGNED LONG, d AS DOUBLE, q AS _INTEGER64, l AS LONG, s AS STRING, f AS SINGLE
b = 1
u = NOT u: b = NOT b: PRINT u; b
flags = 7: flags = flags AND NOT 2: PRINT flags
n = 5: PRINT NOT n; NOT (1 = 2)
' NOT, EQV and IMP of each unsigned type.
b = 5: w = 5: u = 5: v = 5: k = 5
PRINT NOT b; NOT w; NOT u; NOT v; NOT k
PRINT b EQV 3; w EQV 3; u EQV 3; v EQV 3
PRINT b IMP 3; w IMP 3; u IMP 3; v IMP 3
PRINT n EQV 3; n IMP 3; n EQV -1
PRINT b OR w; b XOR u; n AND -2; v AND n
PRINT 1E3 AND 1000; NOT 2.0
' A fraction is true when it is not 0.
d = .4
IF d THEN PRINT "yes"
PRINT d _ANDALSO 1; _NEGATE d; 0 _ORELSE d; _NEGATE 0; d _ANDALSO 0
' Signs.
PRINT +5; 5 * +3; 2 ^ +2; +d; +-+3; - -5; 5 + +3; +(2 + 3); +n * 2; +2 ^ 2
f = +2.1: PRINT f = 2.1; f = +2.1
PRINT 5 - - -3; NOT +1
s = "a" + "b": PRINT s
' A bit of a value.
l = -16: l = _SETBIT(l, 3): PRINT l
l = _RESETBIT(l, 3): PRINT l; _TOGGLEBIT(l, 0); _SETBIT(-16, 3); _SETBIT(u, 1)
v = 0: PRINT _SETBIT(v, 63); _TOGGLEBIT(v, 63)
' An exit code that a LONG does not hold.
q = 4294967299
TRY
    SYSTEM q
CATCH
    PRINT "system"; ERR
END TRY
TRY
    END q
CATCH
    PRINT "end"; ERR
END TRY
TRY
    TRY
        SYSTEM q - 1
    FINALLY
        PRINT "finally"
    END TRY
CATCH
    PRINT "outside"; ERR
END TRY
SYSTEM
