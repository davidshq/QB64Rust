$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
OPTION _EXPLICIT
' Procedures left through their FINALLY parts, by an error three calls deep, by EXIT SUB and by RETURN, while each holds
' a string, a list, a map and a shared record. Each part uses those values and makes new ones. Nothing is lost or freed
' twice, round after round. The number of rounds can be given on the command line, to watch the memory.
REF TYPE Node
    v AS LONG
    s AS STRING
    tail AS Node OR NOTHING
    l AS LIST OF LONG
END TYPE
DIM SHARED parts AS LONG, last AS STRING, kept AS Node = NEW Node
DIM i AS LONG, rounds AS LONG, caught AS LONG, one AS Node = NEW Node, l AS LIST OF LONG, s AS STRING
rounds = 20
IF _COMMANDCOUNT > 0 THEN rounds = VAL(COMMAND$(1))
FOR i = 1 TO rounds
    one = NEW Node(v = i, s = "one" + STR$(i))
    TRY
        First("text" + STR$(i), one)
        PRINT "not here"
    CATCH
        IF ERR = 100 AND _ERRORMESSAGE$ = "message" + STR$(i) THEN caught = caught + 1
    END TRY
    Down(5, "text", [i, i], one)
    s = Text$(i)
    l = Numbers(i)
    TRY
        s = s + Never$(i)
    CATCH
        IF ERR = 53 THEN caught = caught + 1
    END TRY
NEXT
PRINT caught = 2 * rounds; parts = 12 * rounds
PRINT s = "text" + STR$(rounds) + "!"; l.Count; l[2] = rounds; one.v = rounds; one.l.Count
PRINT LTRIM$(last); kept.v = rounds
Down(3, "shown", [7], NEW Node(v = 9))
SYSTEM

SUB First (s AS STRING, n AS Node)
    DIM own AS STRING, names AS LIST OF STRING, k AS MAP OF STRING TO LONG, other AS Node = NEW Node
    own = s + ", first": names = [own, s]: k[own] = 1: other = NEW Node(s = own, tail = n, l = [1, 2])
    TRY
        Second(own, names, other)
        PRINT "not here either"
    FINALLY
        own = own + names[1]: names.Add(own): k[own] = k.Count: other = NEW Node(s = own, tail = other)
        parts = parts + 1
        last = names[2]
    END TRY
    PRINT "nor here"
END SUB

SUB Second (s AS STRING, names AS LIST OF STRING, n AS Node)
    DIM own AS STRING, all AS LIST OF Node
    own = s + ", second": all = [n, NEW Node(s = own)]
    TRY
        TRY
            Third(own, all)
        FINALLY
            all.Add(NEW Node(s = own + " again", tail = all[0]))
            parts = parts + 1
        END TRY
    FINALLY
        parts = parts + all.Count - 2
        own = all[2].s + names[0]
    END TRY
    PRINT "nor here"; own
END SUB

SUB Third (s AS STRING, all AS LIST OF Node)
    DIM own AS STRING, n AS Node = NEW Node
    TRY
        own = s + ", third"
        n = all[1]
        ERROR 100, "message" + MID$(own, 5, INSTR(own, ",") - 5)
    FINALLY
        TRY
            own = own + n.s
            OPEN "v107none" FOR INPUT AS #1
        CATCH
            own = own + _ERRORMESSAGE$
        FINALLY
            kept = NEW Node(v = VAL(MID$(s, 5)), s = own)
            parts = parts + 1
        END TRY
    END TRY
    PRINT "nor here"
END SUB

SUB Down (n AS LONG, s AS STRING, l AS LIST OF LONG, node AS Node)
    DIM own AS STRING, more AS LIST OF LONG, other AS Node = NEW Node
    own = s + STR$(n): more = [n, l[0]]: other = NEW Node(v = n, s = own, tail = node)
    TRY
        IF n = 0 THEN EXIT SUB
        Down(n - 1, s, more, other)
        IF s = "shown" THEN PRINT "back in"; n
    FINALLY
        own = own + STR$(more[1]): more.Add(LEN(own))
        IF s = "shown" THEN PRINT own; more.Count; other.s ELSE parts = parts + 1
    END TRY
END SUB

FUNCTION Text$ (i AS LONG)
    DIM own AS STRING
    own = "text" + STR$(i)
    TRY
        RETURN own + "!"
    FINALLY
        own = "changed"
        parts = parts + 1
    END TRY
END FUNCTION

FUNCTION Numbers (i AS LONG) RETURNS LIST OF LONG
    DIM l AS LIST OF LONG
    TRY
        TRY
            l = [1, 2, i]
            RETURN l
        FINALLY
            l = [0]
        END TRY
    FINALLY
        parts = parts + 1
    END TRY
END FUNCTION

FUNCTION Never$ (i AS LONG)
    DIM own AS STRING
    own = "never" + STR$(i)
    TRY
        OPEN "v107none" FOR INPUT AS #1
        RETURN own
    FINALLY
        own = own + own
        CLOSE #1
    END TRY
END FUNCTION
