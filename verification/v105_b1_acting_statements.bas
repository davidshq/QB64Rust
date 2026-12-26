$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
OPTION _EXPLICIT
' A part of a statement that does something fails. The statement must not do it with the empty value of that
' part: of a FUNCTION whose error a TRY part takes (first half), and of a built-in under a handler (second half).
TYPE Rec
    n AS LONG
    s AS STRING * 4
END TYPE
DECLARE LIBRARY
    SUB Seed ALIAS "srand" (BYVAL n AS LONG)
    FUNCTION Absolute& ALIAS "abs" (BYVAL n AS LONG)
END DECLARE
DIM a(3) AS LONG, b(3) AS LONG, s AS STRING, t AS STRING, f AS STRING * 6, n AS LONG, m AS _MEM, r AS Rec, r2 AS Rec
DIM l AS LIST OF LONG, k AS MAP OF STRING TO LONG, i AS LONG, d(1 TO 3) AS LONG, way AS LONG

OPEN "v105b1.dat" FOR BINARY AS #1
FOR way = 1 TO 2
    IF way = 2 THEN ON ERROR GOTO handler
    PRINT "way"; way
    a(0) = 10: a(1) = 11: b(0) = 20: b(1) = 21
    IF way = 1 THEN
        TRY: SWAP a(1), b(Bad): CATCH: PRINT ERR;: END TRY
    ELSE
        SWAP a(1), b(ASC(""))
    END IF
    PRINT "SWAP"; a(1); b(0)
    s = "abcdef"
    IF way = 1 THEN
        TRY: LSET s = Fail$: CATCH: PRINT ERR;: END TRY
        TRY: RSET s = Fail$: CATCH: PRINT ERR;: END TRY
        TRY: MID$(s, 2, 2) = "xy" + Fail$: CATCH: PRINT ERR;: END TRY
        TRY: ASC(s, 1) = Bad: CATCH: PRINT ERR;: END TRY
    ELSE
        LSET s = CHR$(-1)
        RSET s = CHR$(-1)
        MID$(s, 2, 2) = "xy" + CHR$(-1)
        ASC(s, 1) = ASC("")
    END IF
    PRINT "LSET, RSET, MID$, ASC "; s
    n = 77
    IF way = 1 THEN
        TRY: PUT #1, Bad + 1, n: CATCH: PRINT ERR;: END TRY
        TRY: PUT #Bad, 1, n: CATCH: PRINT ERR;: END TRY
    ELSE
        PUT #1, ASC("") + 1, n
        PUT #ASC(""), 1, n
    END IF
    PRINT "PUT"; LOF(1)
    PUT #1, 1, n: n = 5
    IF way = 1 THEN
        TRY: GET #1, Bad + 1, n: CATCH: PRINT ERR;: END TRY
        TRY: GET #1, 1, a(Bad): CATCH: PRINT ERR;: END TRY
        TRY: SEEK #1, Bad + 3: CATCH: PRINT ERR;: END TRY
        TRY: CLOSE Bad, 1: CATCH: PRINT ERR;: END TRY
        TRY: OPEN "v105b1" + Fail$ FOR OUTPUT AS #2: CATCH: PRINT ERR;: END TRY
        TRY: NAME "v105b1.dat" AS "v105b1x" + Fail$: CATCH: PRINT ERR;: END TRY
        TRY: MKDIR "v105b1d" + Fail$: CATCH: PRINT ERR;: END TRY
    ELSE
        GET #1, ASC("") + 1, n
        GET #1, 1, a(ASC(""))
        SEEK #1, ASC("") + 3
        CLOSE ASC(""), 1
        OPEN "v105b1" + CHR$(-1) FOR OUTPUT AS #2
        NAME "v105b1.dat" AS "v105b1x" + CHR$(-1)
        MKDIR "v105b1d" + CHR$(-1)
    END IF
    PRINT "GET, SEEK, CLOSE"; n; a(0); SEEK(1); LOF(1)
    PRINT "files"; _FILEEXISTS("v105b1"); _FILEEXISTS("v105b1x"); _DIREXISTS("v105b1d")
    CLOSE
    OPEN "v105b1.dat" FOR BINARY AS #1
    m = _MEM(a())
    IF way = 1 THEN
        TRY: _MEMPUT m, m.OFFSET + Bad, 5 AS LONG: CATCH: PRINT ERR;: END TRY
        TRY: _MEMPUT m, m.OFFSET, Bad AS LONG: CATCH: PRINT ERR;: END TRY
        TRY: _MEMPUT m, m.OFFSET, b(Bad): CATCH: PRINT ERR;: END TRY
        TRY: _MEMPUT m, m.OFFSET, "wxyz" + Fail$: CATCH: PRINT ERR;: END TRY
        TRY: _MEMGET m, m.OFFSET + Bad, n: CATCH: PRINT ERR;: END TRY
        TRY: _MEMGET m, m.OFFSET, b(Bad): CATCH: PRINT ERR;: END TRY
        TRY: _MEMFILL m, m.OFFSET, 4, Bad AS LONG: CATCH: PRINT ERR;: END TRY
        TRY: _MEMFILL m, m.OFFSET, Bad + 4, 0 AS LONG: CATCH: PRINT ERR;: END TRY
        TRY: _MEMFILL m, m.OFFSET, 4, "q" + Fail$: CATCH: PRINT ERR;: END TRY
        TRY: _MEMFILL m, m.OFFSET, 4, b(Bad): CATCH: PRINT ERR;: END TRY
    ELSE
        _MEMPUT m, m.OFFSET + ASC(""), 5 AS LONG
        _MEMPUT m, m.OFFSET, ASC("") AS LONG
        _MEMPUT m, m.OFFSET, b(ASC(""))
        _MEMPUT m, m.OFFSET, "wxyz" + CHR$(-1)
        _MEMGET m, m.OFFSET + ASC(""), n
        _MEMGET m, m.OFFSET, b(ASC(""))
        _MEMFILL m, m.OFFSET, 4, ASC("") AS LONG
        _MEMFILL m, m.OFFSET, ASC("") + 4, 0 AS LONG
        _MEMFILL m, m.OFFSET, 4, "q" + CHR$(-1)
        _MEMFILL m, m.OFFSET, 4, b(ASC(""))
    END IF
    PRINT "_MEM"; a(0); b(0); n
    _MEMFREE m
    l = [1, 2, 3]: k.Clear: k["one"] = 1
    IF way = 1 THEN
        TRY: l.Add(Bad): CATCH: PRINT ERR;: END TRY
        TRY: l.Remove(Bad): CATCH: PRINT ERR;: END TRY
        TRY: l.Insert(Bad, 9): CATCH: PRINT ERR;: END TRY
        TRY: k.Remove("on" + Fail$ + "e"): CATCH: PRINT ERR;: END TRY
    ELSE
        l.Add(ASC(""))
        l.Remove(ASC(""))
        l.Insert(ASC(""), 9)
        k.Remove("on" + CHR$(-1) + "e")
    END IF
    PRINT "lists"; l.Count; l[0]; k.Count
    d(1) = 4: d(2) = 5
    IF way = 1 THEN
        TRY: _ECHO "echoed" + Fail$: CATCH: PRINT ERR;: END TRY
        TRY: Seed(Bad): CATCH: PRINT ERR;: END TRY
        TRY: n = Absolute&(Bad - 3): CATCH: PRINT ERR;: END TRY
        TRY: ERROR Bad + 60: CATCH: PRINT ERR;: END TRY
        TRY: WRITE "written", Bad: CATCH: PRINT ERR;: END TRY
        TRY: PRINT USING "###"; Bad; 5: CATCH: PRINT ERR;: END TRY
        TRY: PRINT #1, "to the file"; Bad: CATCH: PRINT ERR;: END TRY
        TRY: READ a(Bad): CATCH: PRINT ERR;: END TRY
    ELSE
        _ECHO "echoed" + CHR$(-1)
        Seed(ASC(""))
        n = Absolute&(ASC("") - 3)
        ERROR ASC("") + 60
        WRITE "written", ASC("")
        PRINT USING "###"; ASC(""); 5
        PRINT #1, "to the file"; ASC("")
        READ a(ASC(""))
    END IF
    PRINT "others"; n; a(0); d(1)
NEXT
CLOSE
KILL "v105b1.dat"
READ i: PRINT "the DATA is"; i
SYSTEM

handler:
PRINT ERR;
RESUME NEXT

DATA 1,2,3

FUNCTION Bad&
    ERROR 100
END FUNCTION

FUNCTION Fail$
    ERROR 101
    Fail$ = "never"
END FUNCTION
