$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
OPTION _EXPLICIT
' An error leaves procedures in the middle, two calls deep, while each holds values of every kind. What a procedure
' changed through BYREF or a shared variable stays; nothing is lost or freed twice, round after round. The number of
' rounds can be given on the command line, to watch the memory.
TYPE Rec
    n AS LONG
    s AS STRING
    f AS STRING * 8
END TYPE
REF TYPE Node
    v AS LONG
    s AS STRING
    tail AS Node OR NOTHING
    l AS LIST OF LONG
END TYPE
DIM SHARED count AS LONG, last AS STRING, kept AS Node = NEW Node
DIM i AS LONG, rounds AS LONG, caught AS LONG, n AS LONG, s AS STRING, r AS Rec, l AS LIST OF LONG, ls AS LIST OF STRING
DIM a(3) AS STRING, one AS Node = NEW Node, f AS STRING * 8
rounds = 20
IF _COMMANDCOUNT > 0 THEN rounds = VAL(COMMAND$(1))
kept = NEW Node(s = "kept")
FOR i = 1 TO rounds
    s = "text" + STR$(i): f = s: r.s = "rec" + STR$(i): a(2) = "a" + STR$(i): l = [i]: ls = ["x", s]
    one = NEW Node(v = i, s = s)
    TRY
        Holds(BYREF n, BYREF s, r, a(), l, ls[1], one)
        PRINT "not here"
    CATCH
        IF ERR = 53 THEN caught = caught + 1
    END TRY
    TRY
        s = Text$(i) + "never"
    CATCH
        caught = caught + 1
    END TRY
    TRY
        r = MakeRec(i)
    CATCH
        caught = caught + 1
    END TRY
    TRY
        l = MakeList(i)
    CATCH
        caught = caught + 1
    END TRY
    TRY
        one = MakeNode(i)
    CATCH
        caught = caught + 1
    END TRY
    TRY
        PRINT USING "\          \ ###"; "x" + Text$(i); LEN(Text$(i))
    CATCH
        caught = caught + 1
    END TRY
    IF s <> "changed" + STR$(i) OR one.v <> i OR l.Count <> 1 THEN PRINT "wrong"; i; s; one.v; l.Count
NEXT
PRINT caught = 6 * rounds; n = rounds; count = 2 * rounds
PRINT s = "changed" + STR$(rounds); r.s = "rec" + STR$(rounds); a(2) = "a" + STR$(rounds); LTRIM$(last)
PRINT kept.s; one.v = rounds; l[0] = rounds; ls[1] = "text" + STR$(rounds); ls.Count
Holds2(5)
PRINT "deep"; Deep(100)
SYSTEM

SUB Holds (BYREF n AS LONG, BYREF s AS STRING, r AS Rec, a() AS STRING, l AS LIST OF LONG, item AS STRING, node AS Node)
    DIM own AS STRING, fixed AS STRING * 8, own2(5) AS STRING, rs(3) AS Rec, d(1 TO 4) AS Rec, k AS MAP OF STRING TO LONG
    DIM names AS LIST OF STRING, other AS Node = NEW Node, m AS _MEM, x AS LONG
    REDIM dyn(n MOD 5 + 3) AS STRING
    own = "own" + s: fixed = own: own2(3) = own + "2": rs(1).s = own + "3": d(4).s = own: dyn(2) = own
    k["one"] = 1: k[own] = 2: names = [own, own + "4"]: other = NEW Node(s = own, tail = node, l = [1, 2, 3])
    m = _MEM(x)
    n = n + 1
    s = "changed" + MID$(s, 5)
    count = count + 1
    Fails(own, own2(3), rs(1), names, other, k)
    PRINT "not here either"; own; fixed; m.SIZE; x
END SUB

SUB Fails (own AS STRING, element AS STRING, r AS Rec, names AS LIST OF STRING, node AS Node, k AS MAP OF STRING TO LONG)
    DIM t AS STRING, o AS Node = NEW Node
    t = own + element + r.s + names[1] + node.s
    o = node
    count = count + 1
    last = "from Fails"
    FOR EACH t IN names
        IF k["one"] = 1 THEN OPEN "v105none" + t FOR INPUT AS #1
        PRINT "nor here"
    NEXT
END SUB

SUB Holds2 (n AS LONG)
    TRY
        Fails2([n, 2], "temporary" + STR$(n), NEW Node(v = n))
    CATCH
        PRINT "temporaries"; ERR; n
    END TRY
END SUB

SUB Fails2 (l AS LIST OF LONG, s AS STRING, node AS Node)
    ERROR 70 + l.Count + LEN(s) - LEN(s) + node.v - node.v
END SUB

FUNCTION Text$ (i AS LONG)
    Text$ = "half made" + STR$(i)
    ERROR 100
END FUNCTION

FUNCTION MakeRec (i AS LONG) RETURNS Rec
    MakeRec.s = "half made" + STR$(i)
    MakeRec.n = LEN(Text$(i))
END FUNCTION

FUNCTION MakeList (i AS LONG) RETURNS LIST OF LONG
    MakeList.Add(i)
    MakeList.Add(LEN(Text$(i)))
END FUNCTION

FUNCTION MakeNode (i AS LONG) RETURNS Node
    MakeNode = NEW Node(v = i, s = "half made")
    MakeNode = NEW Node(v = LEN(Text$(i)), s = "never")
END FUNCTION

FUNCTION Deep (n AS LONG) RETURNS LONG
    TRY
        IF n = 0 THEN ERROR 100
        Deep = Deep(n - 1) + 1
        IF n = 50 THEN ERROR 101
    CATCH
        Deep = ERR
    END TRY
END FUNCTION
