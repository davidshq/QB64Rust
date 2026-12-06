' _SELECTFOLDERDIALOG$, each dialog answered by tools/sandbox/answer.ps1 from
' selectfolderdialog_answers.answers.txt (tests/sandbox/README.md): OK on the default folder, the program's own, and
' Cancel. The dialog's title is Windows' "Browse For Folder"; the title given is the text above the tree. The
' program's folder is printed as <dir>.
OPEN "out.txt" FOR OUTPUT AS #1
ON ERROR GOTO failed
dir$ = _STARTDIR$
IF RIGHT$(dir$, 1) = "\" THEN dir$ = LEFT$(dir$, LEN(dir$) - 1)

f$ = _SELECTFOLDERDIALOG$("Folder 1", dir$)
PRINT #1, "OK on the default: ["; shown$(f$, dir$); "]"
f$ = _SELECTFOLDERDIALOG$("Folder 2", dir$)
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
