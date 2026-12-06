' _PRINTIMAGE of an 8 x 6 image of four colored quarters, stretched over the page by libqb, printed by the test VM's
' PDF printer and judged by the summary of the page (tests/sandbox/README.md).
OPEN "out.txt" FOR OUTPUT AS #1
ON ERROR GOTO failed

i& = _NEWIMAGE(8, 6, 32)
_DEST i&
LINE (0, 0)-(3, 2), _RGB32(255, 0, 0), BF
LINE (4, 0)-(7, 2), _RGB32(0, 255, 0), BF
LINE (0, 3)-(3, 5), _RGB32(0, 0, 255), BF
LINE (4, 3)-(7, 5), _RGB32(255, 255, 255), BF
_DEST 0
_PRINTIMAGE i&
PRINT #1, "ERR after _PRINTIMAGE:"; e
_FREEIMAGE i&
PRINT #1, "went on"
CLOSE #1
SYSTEM

failed:
e = ERR
RESUME NEXT
