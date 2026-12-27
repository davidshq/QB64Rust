$CONSOLE:ONLY
' CHAIN hands the COMMON variables on. The program chains to itself: run with no argument it starts itself as
' "first" and waits; "first" sets the variables and chains to "second", which writes what it received to a file.
TYPE pt
    x AS INTEGER
    y AS DOUBLE
    n AS STRING * 3
END TYPE
COMMON i AS INTEGER, l AS LONG, q AS _INTEGER64, b AS _UNSIGNED _BYTE
COMMON s AS SINGLE, d AS DOUBLE, f AS _FLOAT
COMMON SHARED w AS STRING, e AS STRING, fx AS STRING * 5
COMMON p AS pt
COMMON a1() AS INTEGER, a2() AS DOUBLE, st() AS STRING, ps() AS pt
COMMON never() AS LONG, gone() AS LONG
COMMON last AS LONG
DIM notpassed AS LONG, role AS STRING, me AS STRING, t AS STRING, k AS LONG, j AS LONG
role = COMMAND$
me = COMMAND$(0)
k = _INSTRREV(me, "\")
IF k THEN CHDIR LEFT$(me, k - 1)
me = MID$(me, k + 1)
IF LCASE$(RIGHT$(me, 4)) = ".exe" THEN me = LEFT$(me, LEN(me) - 4)

SELECT CASE role
    CASE ""
        IF _FILEEXISTS("v106_a1.tmp") THEN KILL "v106_a1.tmp"
        IF _FILEEXISTS("v106_a1.ok.tmp") THEN KILL "v106_a1.ok.tmp"
        SHELL ".\" + me + ".exe first"
        FOR k = 1 TO 100
            IF _FILEEXISTS("v106_a1.ok.tmp") THEN EXIT FOR
            _DELAY .1
        NEXT
        IF k > 100 THEN PRINT "the chained program wrote nothing": SYSTEM
        _DELAY .3
        OPEN "v106_a1.tmp" FOR INPUT AS #1
        DO UNTIL EOF(1)
            LINE INPUT #1, t
            PRINT t
        LOOP
        CLOSE
        KILL "v106_a1.tmp"
        KILL "v106_a1.ok.tmp"
    CASE "first"
        i = -5: l = 123456789: q = 1234567890123: b = 200
        s = 1.5: d = 2.25: f = 3.125
        w = "a string" + CHR$(0) + "with a zero": fx = "abc"
        p.x = 7: p.y = 8.5: p.n = "xyz"
        REDIM a1(-2 TO 3) AS INTEGER
        FOR k = -2 TO 3: a1(k) = k * 10: NEXT
        REDIM a2(1 TO 2, 0 TO 3) AS DOUBLE
        FOR k = 1 TO 2: FOR j = 0 TO 3: a2(k, j) = k + j / 8: NEXT: NEXT
        REDIM st(1 TO 3) AS STRING
        st(1) = "one": st(3) = "three"
        REDIM ps(1 TO 2) AS pt
        ps(2).x = 9: ps(2).y = .5: ps(2).n = "PS2"
        REDIM gone(5) AS LONG
        ERASE gone
        last = 99
        notpassed = 5
        CHAIN me + " second"
    CASE "second"
        OPEN "v106_a1.tmp" FOR OUTPUT AS #1
        PRINT #1, "command: ["; COMMAND$; "]"
        PRINT #1, i; l; q; b
        PRINT #1, s; d; f
        PRINT #1, LEN(w); ASC(w, 9); "["; RIGHT$(w, 11); "]["; e; "]["; LEFT$(fx, 3); "]"; LEN(fx)
        PRINT #1, p.x; p.y; p.n
        PRINT #1, LBOUND(a1); UBOUND(a1); a1(-2); a1(3)
        PRINT #1, LBOUND(a2); UBOUND(a2); LBOUND(a2, 2); UBOUND(a2, 2); a2(1, 1); a2(2, 3)
        PRINT #1, LBOUND(st); UBOUND(st); "["; st(1); "]["; st(2); "]["; st(3); "]"
        PRINT #1, LBOUND(ps); UBOUND(ps); ps(1).x; ps(2).x; ps(2).y; ps(2).n
        PRINT #1, "last:"; last; "not in COMMON:"; notpassed
        ON ERROR GOTO handler
        PRINT #1, "bounds of an erased array:"
        k = UBOUND(gone)
        PRINT #1, "bounds of one never given any:"
        k = UBOUND(never)
        CLOSE
        OPEN "v106_a1.ok.tmp" FOR OUTPUT AS #1
        CLOSE
END SELECT
SYSTEM

handler:
PRINT #1, "error"; ERR
RESUME NEXT
