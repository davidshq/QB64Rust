' _OPENFILEDIALOG$, each dialog answered by tools/sandbox/answer.ps1 from openfiledialog_answers.answers.txt
' (tests/sandbox/README.md): a file picked by name, one with a filter, two with multiple selection, and Cancel. The
' program's folder is printed as <dir>, so that the output does not depend on where the family runs.
OPEN "out.txt" FOR OUTPUT AS #1
ON ERROR GOTO failed
dir$ = _STARTDIR$
IF RIGHT$(dir$, 1) = "\" THEN dir$ = LEFT$(dir$, LEN(dir$) - 1)
OPEN "a.txt" FOR OUTPUT AS #2: PRINT #2, "a": CLOSE #2
OPEN "b.txt" FOR OUTPUT AS #2: PRINT #2, "b": CLOSE #2
OPEN "c.dat" FOR OUTPUT AS #2: PRINT #2, "c": CLOSE #2

f$ = _OPENFILEDIALOG$("Open 1", dir$ + "\")
PRINT #1, "by name: ["; shown$(f$, dir$); "]"
f$ = _OPENFILEDIALOG$("Open 2", dir$ + "\", "*.txt", "Text files")
PRINT #1, "with a filter: ["; shown$(f$, dir$); "]"
f$ = _OPENFILEDIALOG$("Open 3", dir$ + "\", "*.txt", "Text files", -1)
PRINT #1, "two selected: ["; shown$(f$, dir$); "]"
f$ = _OPENFILEDIALOG$("Open 4", dir$ + "\")
PRINT #1, "cancelled: ["; f$; "]"; LEN(f$)
PRINT #1, "ERR:"; e
CLOSE #1
SYSTEM

failed:
e = ERR
RESUME NEXT

' f$ with each dir$ in it shown as <dir>.
FUNCTION shown$ (f$, dir$)
    s$ = f$
    i = INSTR(s$, dir$)
    DO WHILE i > 0
        s$ = LEFT$(s$, i - 1) + "<dir>" + MID$(s$, i + LEN(dir$))
        i = INSTR(i + 5, s$, dir$)
    LOOP
    shown$ = s$
END FUNCTION
