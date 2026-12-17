$CONSOLE:ONLY
' Verification (2026-12-14): the twin of v94_a1_opassign_numbers in plain QB64 (OpenSpec change
' compound-assign): each compound assignment written in the long form, t = t + (v). QB64pe records it;
' v94_a1 must print the same.
DIM b AS _BYTE, ub AS _UNSIGNED _BYTE, i AS INTEGER, l AS LONG, q AS _INTEGER64, ul AS _UNSIGNED LONG
DIM s AS SINGLE, d AS DOUBLE, f AS _FLOAT, bt AS _BIT * 3
' Each operator, and the value as one operand.
l = 5: l = l + (2): l = l - (1): l = l * (3): PRINT l
l = 2: l = l * (3 + 4): PRINT l
l = 10: l = l - (3 - 1): PRINT l
' The sum wraps where the long form's store wraps.
b = 100: b = b + (27): PRINT b: b = b + (1): PRINT b
ub = 250: ub = ub + (10): PRINT ub
i = 32767: i = i + (1): PRINT i
i = 7: i = i - (10): PRINT i: i = i * (-3): PRINT i
ul = 4294967295: ul = ul + (1): PRINT ul
bt = 2: bt = bt + (1): PRINT bt: bt = bt + (1): PRINT bt
' The conversion to the target's type: rounded half to even.
i = 3: i = i * (1.5): PRINT i
i = 5: i = i * (1.5): PRINT i
l = 7: l = l - (0.5): PRINT l
q = 9007199254740993: q = q + (1): PRINT q
q = 3: q = q * (2.5): PRINT q
' Floating point.
s = 1: s = s + (0.1): PRINT s
s = 1.5: s = s * (s): PRINT s
d = 1 / 3: d = d * (3): PRINT d
d = 0.1: d = d + (0.2): PRINT d
f = 2: f = f * (1.25): PRINT f
' Strings: + joins text; a fixed-length string is cut to its length.
t$ = "ab": t$ = t$ + ("cd"): t$ = t$ + (t$): PRINT t$
DIM fs AS STRING * 4
fs = "ab": fs = fs + ("cdef"): PRINT "["; fs; "]"
fs = "": fs = fs + ("xy"): PRINT "["; fs; "]"
' With LET, after a colon and in a single-line IF.
LET l = l + (1): PRINT l
IF l > 0 THEN l = l + (100) ELSE l = l - (100)
PRINT l
SYSTEM
