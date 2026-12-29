' TEST: check-fail-next
' Written numbers and colors that the place they are stored in does not hold, in the edition `next`.
$EXTENSIONS:QB64RUST
$COLOR:32
CONST big = 70000
TYPE Small
    n AS _BYTE
END TYPE
DIM i AS INTEGER, n AS LONG, u AS _UNSIGNED LONG, q AS _INTEGER64, t AS _BIT, w AS _BIT * 4, b AS _UNSIGNED _BYTE
DIM r AS Small, l AS LIST OF INTEGER, c AS LONG, a(2) AS LONG
' A type of the same width that holds the number is named.
i = &HFFFF
i = 40000
n = &HFFFFFFFF
r.n = 200
' No such type.
i = 70000
i = big
i = (-40000)
b = -1
u = -1
t = 1
w = 8
l = [1, 70000]
Show(70000)
n = 3000000000 ' _UNSIGNED LONG
n = 5000000000
i = 1E5
' A suffix that is too small, and a number beyond every type.
PRINT 300~%%
PRINT &HFF%%
PRINT 40000%
CONST small = &HFF%%
ENUM Masks
    None = 0
    All = &HFFFFFFFF
    Most = &HFFFFFFFFFFFFFFFF
END ENUM
DIM long AS STRING * &HFFFFFFFF
q = 18446744073709551615
PRINT 18446744073709551616
PRINT &H10000000000000000
' Colors.
c = _RGB32(255, 0, 0)
c = _RGBA32(255, 0, 0, 5)
c = (_HSB32(1, 2, 3))
c = Red
a(1) = _HSBA32(1, 2, 3, 4)
Paint1(_RGB32(1, 2, 3))
' These are fine.
u = &HFFFFFFFF: u = Red: u = _RGB32(1, 2, 3): q = Red
i = -32768: b = 255: t = -1: w = -8: n = 1E3
i = 300 * 300
SUB Show (i AS INTEGER)
END SUB
SUB Paint1 (c AS LONG)
END SUB
