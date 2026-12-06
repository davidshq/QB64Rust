' _COLORCHOOSERDIALOG, each dialog answered by tools/sandbox/answer.ps1 from colorchooserdialog_answers.answers.txt
' (tests/sandbox/README.md): OK on the default color, red, green and blue typed, Cancel, and OK with no arguments.
' The dialog's title is Windows' "Color", whatever title is given.
OPEN "out.txt" FOR OUTPUT AS #1
ON ERROR GOTO failed

c& = _COLORCHOOSERDIALOG("Color 1", &HFF0000)
PRINT #1, "OK on the default &HFF0000: "; HEX$(c&); c&
c& = _COLORCHOOSERDIALOG("Color 2", &HFF0000)
PRINT #1, "10, 20, 30 typed: "; HEX$(c&); c&
c& = _COLORCHOOSERDIALOG("Color 3", &HFF0000)
PRINT #1, "cancelled: "; HEX$(c&); c&
c& = _COLORCHOOSERDIALOG
PRINT #1, "OK with no arguments: "; HEX$(c&); c&
PRINT #1, "ERR:"; e
CLOSE #1
SYSTEM

failed:
e = ERR
RESUME NEXT
