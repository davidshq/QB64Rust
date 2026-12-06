' _MESSAGEBOX as a statement and as a function, each box answered by tools/sandbox/answer.ps1 from
' messagebox_answers.answers.txt (tests/sandbox/README.md). Each box has a title of its own, so each step finds it.
OPEN "out.txt" FOR OUTPUT AS #1
ON ERROR GOTO failed

_MESSAGEBOX "Box 1", "A statement, answered OK", "info"
PRINT #1, "statement, OK: went on"
r& = _MESSAGEBOX("Box 2", "yesno, answered Yes", "yesno", "question")
PRINT #1, "yesno, Yes:"; r&
r& = _MESSAGEBOX("Box 3", "yesno, answered No", "yesno", "question")
PRINT #1, "yesno, No:"; r&
r& = _MESSAGEBOX("Box 4", "okcancel, answered Cancel", "okcancel", "warning")
PRINT #1, "okcancel, Cancel:"; r&
r& = _MESSAGEBOX("Box 5", "yesnocancel, answered No", "yesnocancel", "error")
PRINT #1, "yesnocancel, No:"; r&
PRINT #1, "ERR:"; e
CLOSE #1
SYSTEM

failed:
e = ERR
RESUME NEXT
