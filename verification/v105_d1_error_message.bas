$EXTENSIONS:QB64RUST
$CONSOLE:ONLY
OPTION _EXPLICIT
' `ERROR n, message$`: the message in a CATCH part and in a handler, until the next error; a long one cut; one that
' fails; one passed on; and the program's own report of one that nothing takes.
DIM level AS STRING * 6
level = "seven"
TRY
    ERROR 100, "The save file is from a newer version"
CATCH
    PRINT ERR; _ERRORMESSAGE$; " / "; _ERRORMESSAGE$(100)
    Inner
    PRINT ERR; _ERRORMESSAGE$
END TRY
PRINT ERR; _ERRORMESSAGE$
TRY
    OPEN "v105none.txt" FOR INPUT AS #1
CATCH
    PRINT ERR; _ERRORMESSAGE$
END TRY
TRY
    ERROR 100, STRING$(2000, "x")
CATCH
    PRINT ERR; LEN(_ERRORMESSAGE$)
END TRY
TRY
    ERROR 100, ReadAll("v105none.txt")
CATCH
    PRINT ERR; _ERRORMESSAGE$
END TRY
TRY
    TRY
        ERROR 101, "Level " + level + "is missing"
    CATCH
        ERROR ERR, _ERRORMESSAGE$ + " (passed on)"
    END TRY
CATCH
    PRINT ERR; _ERRORMESSAGE$
END TRY
TRY
    ERROR 102, ""
CATCH
    PRINT ERR; "["; _ERRORMESSAGE$; "]"
END TRY
ON ERROR GOTO handler
ERROR 103, "To the handler"
ERROR 0, "Error 5 with a message of its own"
ERROR 9
ON ERROR GOTO 0
ERROR 104, "No level file"
PRINT "not reached"
END

handler:
PRINT "handler"; ERR; _ERRORMESSAGE$
RESUME NEXT

SUB Inner
    TRY
        ERROR 60
    CATCH
        PRINT ERR; _ERRORMESSAGE$
    END TRY
END SUB

FUNCTION ReadAll$ (f AS STRING)
    OPEN f FOR INPUT AS #1
    ReadAll$ = "never"
END FUNCTION
