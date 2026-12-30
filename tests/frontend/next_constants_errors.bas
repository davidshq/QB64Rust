' TEST: check-fail-next
' The values of constants in the edition `next` (design D8 of `next-numbers`).
$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
DIM n AS LONG
CONST a = 9223372036854775807 + 1
CONST b AS INTEGER = 2.5
CONST c% = 2.5
CONST d%% = 200
CONST e = 1 / 0
CONST f = 1 \ 0
CONST g = 7 MOD 0
CONST h = 1D+308 * 10
CONST i! = 1D+300
CONST j = 5~&& - 6
CONST k = "a" < "b"
CONST l = 7 / 2 AND 1
CONST m = 7.5 \ 2
CONST o = (-8) ^ .5
CONST p = 0 ^ -1
CONST q = INT(1D+300)
CONST r& = _RGB32(255, 0, 0)
CONST t = "a" + +"b"
CONST u = -"a"
CONST v% = "a"
CONST w$ = 5
CONST x = SQR(-1)
CONST y = n + 1
CONST z = CLNG(2.5)
CONST aa = 5 + (0 - 9223372036854775807 - 2)
' A fraction where a function needs a whole number, and values out of range.
CONST ab = _RGB32(1.5, 0, 0)
CONST ac = CHR$(65.5)
CONST ad = ASC("AB", 1.5)
CONST ae = EXP(1000)
CONST af = LOG(0)
CONST ag = ASC("AB", 5)
CONST ah = _RGB32(5000000000, 0, 0)
CONST ai = CHR$(5000000000)
' A use with another suffix.
CONST half = 2.5, big = 70000
n = half%
n = big%
TYPE Row
    v(half) AS LONG
END TYPE
Test
SUB Test
    STATIC s1 AS INTEGER = 2.5
    STATIC s2 AS _BYTE = 200
    STATIC s3 AS LONG = "a"
END SUB
