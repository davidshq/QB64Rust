' `FOR` in the edition `next`: the limit is compared by value, and a loop ends where its counter does.
$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
DIM b AS _BYTE, ub AS _UNSIGNED _BYTE, i AS INTEGER, ui AS _UNSIGNED INTEGER, n AS LONG, u AS _UNSIGNED LONG
DIM q AS _INTEGER64, v AS _UNSIGNED _INTEGER64, o AS _OFFSET, uo AS _UNSIGNED _OFFSET
DIM d AS DOUBLE, s AS SINGLE, f AS _FLOAT, z AS LONG, runs AS LONG, m AS LONG
' A limit with a fraction, up and down.
FOR n = 1 TO 7 / 2: PRINT n;: NEXT: PRINT n
FOR n = 3 TO .5 STEP -1: PRINT n;: NEXT: PRINT n
FOR n = -3 TO -1.5: PRINT n;: NEXT: PRINT n
FOR n = -1 TO -3.5 STEP -1: PRINT n;: NEXT: PRINT n
FOR n = 1 TO 3#: PRINT n;: NEXT: PRINT n
d = 3: FOR n = 1 TO d: PRINT n;: NEXT: PRINT n
' A limit on the far side: no pass.
FOR v = 0 TO -1: PRINT v;: NEXT: PRINT "none"; v
z = -1: FOR v = 0 TO z: PRINT v;: NEXT: PRINT "none"; v
d = -.5: FOR v = 0 TO d: PRINT v;: NEXT: PRINT "none"; v
FOR ub = 5 TO 300 STEP -1: PRINT ub;: NEXT: PRINT "none"; ub
' Each integer type up to its last value, and down to its first.
FOR b = 125 TO 127: PRINT b;: NEXT: PRINT b
FOR b = -126 TO -128 STEP -1: PRINT b;: NEXT: PRINT b
FOR ub = 250 TO 255: PRINT ub;: NEXT: PRINT ub
FOR ub = 2 TO 0 STEP -1: PRINT ub;: NEXT: PRINT ub
FOR i = 32766 TO 32767: PRINT i;: NEXT: PRINT i
FOR i = -32767 TO -32768 STEP -1: PRINT i;: NEXT: PRINT i
FOR ui = 65534 TO 65535: PRINT ui;: NEXT: PRINT ui
FOR ui = 2 TO 0 STEP -1: PRINT ui;: NEXT: PRINT ui
FOR n = 2147483646 TO 2147483647: PRINT n;: NEXT: PRINT n
FOR n = -2147483647 TO -2147483648 STEP -1: PRINT n;: NEXT: PRINT n
FOR u = 4294967294 TO 4294967295: PRINT u;: NEXT: PRINT u
FOR u = 1 TO 0 STEP -1: PRINT u;: NEXT: PRINT u
FOR q = 9223372036854775806 TO 9223372036854775807: PRINT q;: NEXT: PRINT q
FOR q = -9223372036854775807 TO -9223372036854775808 STEP -1: PRINT q;: NEXT: PRINT q
FOR v = 18446744073709551613 TO 18446744073709551615: PRINT v;: NEXT: PRINT v
FOR v = 1 TO 0 STEP -1: PRINT v;: NEXT: PRINT v
FOR o = 9223372036854775806 TO 9223372036854775807: PRINT o;: NEXT: PRINT o
FOR uo = 18446744073709551614 TO 18446744073709551615: PRINT uo;: NEXT: PRINT uo
FOR uo = 1 TO 0 STEP -1: PRINT uo;: NEXT: PRINT uo
' A limit beyond each end: written, in a variable and a fraction.
FOR b = 126 TO 1000: PRINT b;: NEXT: PRINT b
FOR b = -127 TO -1000 STEP -1: PRINT b;: NEXT: PRINT b
z = 300: FOR ub = 254 TO z: PRINT ub;: NEXT: PRINT ub
z = -5: FOR ub = 1 TO z STEP -1: PRINT ub;: NEXT: PRINT ub
FOR i = 32766 TO 70000: PRINT i;: NEXT: PRINT i
FOR i = -32767 TO -70000 STEP -1: PRINT i;: NEXT: PRINT i
FOR ui = 65534 TO 70000: PRINT ui;: NEXT: PRINT ui
FOR ui = 1 TO -9 STEP -1: PRINT ui;: NEXT: PRINT ui
FOR n = 2147483646 TO 3000000000: PRINT n;: NEXT: PRINT n
FOR n = -2147483647 TO -3000000000 STEP -1: PRINT n;: NEXT: PRINT n
FOR u = 4294967294 TO 5000000000: PRINT u;: NEXT: PRINT u
FOR u = 1 TO -9 STEP -1: PRINT u;: NEXT: PRINT u
v = 18446744073709551615: FOR q = 9223372036854775806 TO v: PRINT q;: NEXT: PRINT q
FOR q = 9223372036854775806 TO 1D+30: PRINT q;: NEXT: PRINT q
FOR q = -9223372036854775807 TO -1D+30 STEP -1: PRINT q;: NEXT: PRINT q
FOR v = 18446744073709551614 TO 1D+30: PRINT v;: NEXT: PRINT v
FOR v = 1 TO -1 STEP -1: PRINT v;: NEXT: PRINT v
' A 64-bit counter beside a limit that a DOUBLE rounds.
d = 9007199254740992: runs = 0
FOR q = 9007199254740991 TO d: runs = runs + 1: NEXT: PRINT runs; q
' Steps that jump over the end.
runs = 0: FOR q = 9223372036854775800 TO 9223372036854775807 STEP 5: runs = runs + 1: NEXT: PRINT runs; q
FOR ub = 0 TO 255 STEP 100: PRINT ub;: NEXT: PRINT ub
FOR ub = 200 TO 0 STEP -150: PRINT ub;: NEXT: PRINT ub
FOR ub = 1 TO 200 STEP 1000: PRINT ub;: NEXT: PRINT ub
z = 3: FOR n = 1 TO 10 STEP z: PRINT n;: NEXT: PRINT n
z = -3: FOR n = 10 TO 1 STEP z: PRINT n;: NEXT: PRINT n
' Any other loop goes one step beyond its limit.
FOR i = 1 TO 3: NEXT: PRINT i
' The limit and the step are read once; the body may change the counter.
z = 3: m = 1: FOR n = 1 TO z STEP m: z = 100: m = 5: PRINT n;: NEXT: PRINT n
FOR n = 1 TO 10: PRINT n;: n = n + 3: NEXT: PRINT n
FOR n = n TO n + 2: PRINT n;: NEXT: PRINT n
FOR n = 1 TO 5: IF n = 2 THEN _CONTINUE
IF n = 4 THEN EXIT FOR
PRINT n;: NEXT: PRINT n
' A counter with a fraction.
FOR d = 0 TO 1 STEP .25: PRINT d;: NEXT: PRINT d
FOR s = 0 TO 1 STEP .25: PRINT s;: NEXT: PRINT s
FOR f = 1 TO 0 STEP -.5: PRINT f;: NEXT: PRINT f
' One that reaches the end of its type keeps its last value; a first value beyond it is an error.
FOR s = 3E+38 TO 3.4E+38 STEP 1E+38: NEXT: PRINT s
FOR s = -3E+38 TO -3.4E+38 STEP -1E+38: NEXT: PRINT s
FOR d = 1D+308 TO 1.7D+308 STEP 1D+308: NEXT: PRINT d
s = 5: d = 1D+300
TRY
    FOR s = d TO 1D+301 STEP d
        PRINT "no"
    NEXT
CATCH
    PRINT "first"; ERR; s; "line"; _ERRORLINE
END TRY
' A limit written as a SINGLE is the value that a SINGLE has.
FOR n = 16777216 TO 16777217!: PRINT n;: NEXT: PRINT n
' A step of 0.
runs = 0: z = 0: d = 0
TRY
    FOR n = 1 TO 3 STEP z: runs = runs + 1: NEXT
CATCH
    PRINT "step"; ERR; runs
END TRY
TRY
    FOR n = 1 TO 3 STEP 0: runs = runs + 1: NEXT
CATCH
    PRINT "step"; ERR; runs
END TRY
TRY
    FOR s = 1 TO 3 STEP d: runs = runs + 1: NEXT
CATCH
    PRINT "step"; ERR; runs
END TRY
' Values that raise an error of their own: the body does not run.
z = 70000
TRY
    FOR i = z TO 80000: runs = runs + 1: NEXT
CATCH
    PRINT "start"; ERR; runs
END TRY
z = 0
TRY
    FOR n = 1 TO 10 \ z: runs = runs + 1: NEXT
CATCH
    PRINT "limit"; ERR; runs
END TRY
TRY
    FOR n = 1 TO 10 STEP 5 \ z: runs = runs + 1: NEXT
CATCH
    PRINT "step"; ERR; runs
END TRY
SYSTEM
