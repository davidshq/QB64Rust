$CONSOLE:ONLY
' Verification (studies\03 section 10): the QuickBASIC device names KYBD:, CONS: and LPT1: opened as files.
' libqb's gfs_open knows only SCRN: and COMn:, so these names reach the file system. Each is opened FOR OUTPUT,
' FOR INPUT and FOR BINARY, with the error each OPEN raises. Nothing is written to LPT1:, so a real printer
' port could not print. Then _FILEEXISTS of each name is printed, and the files whose names start with it
' are listed and removed (on Linux libqb's other file backend, std::fstream, may make files of those names).
DIM SHARED e AS INTEGER
ON ERROR GOTO handler

DIM devs(1 TO 3) AS STRING
devs(1) = "KYBD:": devs(2) = "CONS:": devs(3) = "LPT1:"

FOR d = 1 TO 3
    n$ = devs(d)
    e = 0
    OPEN n$ FOR OUTPUT AS #1
    PRINT n$; " OUTPUT: error"; e
    IF e = 0 THEN
        IF n$ <> "LPT1:" THEN
            PRINT #1, "written"
            PRINT n$; " PRINT #: error"; e
        END IF
        CLOSE #1
    END IF

    e = 0
    OPEN n$ FOR INPUT AS #1
    PRINT n$; " INPUT: error"; e
    IF e = 0 THEN
        PRINT n$; " EOF:"; EOF(1); " LOF:"; LOF(1)
        IF NOT EOF(1) THEN
            LINE INPUT #1, l$
            PRINT n$; " read: "; l$; " error"; e
        END IF
        CLOSE #1
    END IF

    e = 0
    OPEN n$ FOR BINARY AS #1
    PRINT n$; " BINARY: error"; e
    IF e = 0 THEN
        PRINT n$; " LOF:"; LOF(1)
        CLOSE #1
    END IF
NEXT

DIM found(1 TO 20) AS STRING
FOR d = 1 TO 3
    p$ = LEFT$(devs(d), 4)
    PRINT p$; " _FILEEXISTS:"; _FILEEXISTS(p$); " with the colon:"; _FILEEXISTS(devs(d))
    nf = 0
    f$ = _FILES$(p$ + "*")
    DO WHILE LEN(f$) AND nf < 20
        nf = nf + 1: found(nf) = f$
        f$ = _FILES$
    LOOP
    FOR i = 1 TO nf
        e = 0
        KILL found(i)
        PRINT "file: "; found(i); " KILL: error"; e
    NEXT
NEXT
SYSTEM

handler:
e = ERR
RESUME NEXT
