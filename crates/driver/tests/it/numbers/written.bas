' Written numbers in the edition `next`, and the one type in which an operator computes and prints.
$CONSOLE:ONLY
CONST rate = .3, low = -2.1, third## = .1, white = &HFFFFFFFF, mask = &HFFFF, both = -&HFF + &B1
ENUM Masks
    None = 0
    Low = &HFFFF
    High = &H8000
END ENUM
DIM s AS SINGLE, z AS SINGLE, d AS DOUBLE, f AS _FLOAT, g AS _FLOAT, x AS DOUBLE, y AS DOUBLE
DIM n AS LONG, i AS INTEGER, price AS SINGLE, share AS SINGLE, u AS _UNSIGNED LONG, l AS LIST OF SINGLE
' A SINGLE and the number it was set to.
s = 2.1: PRINT s = 2.1; 2.1 = s; s * 3
PRINT s = (2.1); -s = -2.1; -s = low; s + 0 = 2.1
SELECT CASE s
    CASE 2.1: PRINT "same"
    CASE ELSE: PRINT "other"
END SELECT
SELECT CASE s
    CASE 2 TO 2.1: PRINT "in"
    CASE ELSE: PRINT "out"
END SELECT
s = rate: PRINT s = rate
l = [.1, 2.1]: PRINT l[0] = .1; l[1] = 2.1
Half(.3)
' A whole number that a SINGLE cannot hold.
PRINT z + 16777217; z + 16777216
' A _FLOAT.
f = 0.1: g = 1: g = g / 10: PRINT f = g; f = 0.1; f = third##
' Computed fractions, and a DOUBLE anywhere else.
x = .1: y = .2: PRINT x + y = .3; .1 + .2
d = 2.10000001: s = 2.1: PRINT s = d
PRINT 1 / 3; 2.5!; 1.5 * 2
' A whole number and a SINGLE, two whole numbers, two SINGLEs.
n = 16777217: PRINT n + z
i = 2: PRINT i ^ .5; (i + 0) ^ .5; i / 3
price = 19.99: share = 3: PRINT price * share; price / share
' Other bases.
PRINT &HFFFF; &HFFFF = 65535; -&HFF; &HFFFFFFFF; &O17; &B1010
n = -1: PRINT n AND &HFFFFFFFF
u = &HFFFFFFFF: PRINT u; u = &HFFFFFFFF
' The same in a CONST.
n = 70000: u = white: PRINT u; mask; both; n AND mask; n AND &HFFFF
' The same in an enum and as a string's length.
DIM m AS Masks, t AS STRING * &H8000
m = Masks.Low: PRINT CLNG(m); CLNG(Masks.High); LEN(t)
n = 1E3: PRINT n
SYSTEM
SUB Half (s AS SINGLE)
    PRINT s = .3
END SUB
