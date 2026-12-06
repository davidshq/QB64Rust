' _INPUTBOX$, each box answered by tools/sandbox/answer.ps1 from inputbox_answers.answers.txt (tests/sandbox/README.md):
' a value typed, the default kept, Cancel, and an empty default, which makes the box a password box.
OPEN "out.txt" FOR OUTPUT AS #1
ON ERROR GOTO failed

a$ = _INPUTBOX$("Input 1", "Type a value", "default")
PRINT #1, "typed: ["; a$; "]"; LEN(a$)
a$ = _INPUTBOX$("Input 2", "Keep the default", "kept")
PRINT #1, "default kept: ["; a$; "]"; LEN(a$)
a$ = _INPUTBOX$("Input 3", "Cancel", "not returned")
PRINT #1, "cancelled: ["; a$; "]"; LEN(a$)
a$ = _INPUTBOX$("Input 4", "A password", "")
PRINT #1, "password: ["; a$; "]"; LEN(a$)
PRINT #1, "ERR:"; e
CLOSE #1
SYSTEM

failed:
e = ERR
RESUME NEXT
