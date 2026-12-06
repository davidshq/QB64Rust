' _SAVEFILEDIALOG$, each dialog answered by tools/sandbox/answer.ps1 from savefiledialog_answers.answers.txt
' (tests/sandbox/README.md): a new name typed, and Cancel. The program's folder is printed as <dir>.
OPEN "out.txt" FOR OUTPUT AS #1
ON ERROR GOTO failed
dir$ = _STARTDIR$
IF RIGHT$(dir$, 1) = "\" THEN dir$ = LEFT$(dir$, LEN(dir$) - 1)

f$ = _SAVEFILEDIALOG$("Save 1", dir$ + "\", "*.txt", "Text files")
PRINT #1, "a new name: ["; shown$(f$, dir$); "]"
PRINT #1, "the file is not made by the dialog:"; NOT _FILEEXISTS(f$)
f$ = _SAVEFILEDIALOG$("Save 2", dir$ + "\", "*.txt", "Text files")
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
