' LPRINT, WIDTH LPRINT and LPOS, printed by the test VM's PDF printer and judged by the summary of the pages
' (tests/sandbox/README.md). The form feed sends the first page as a print job; the second goes at the program's end.
OPEN "out.txt" FOR OUTPUT AS #1
ON ERROR GOTO failed

LPRINT "items"; 1; -2.5; "end"
LPRINT "a", "b", "c"
LPRINT TAB(10); "tab 10"; SPC(3); "spc"
LPRINT USING "##.## ###"; 3.14159; 42
LPRINT "pending";
PRINT #1, "LPOS after "; CHR$(34); "pending"; CHR$(34); ";"; LPOS(0)
LPRINT
PRINT #1, "LPOS after a line:"; LPOS(0)
LPRINT CHR$(12);

WIDTH LPRINT 20
LPRINT "a line longer than twenty characters wraps"
LPRINT "twenty", "zones"
PRINT #1, "LPOS on page two:"; LPOS(0)
PRINT #1, "ERR:"; e
PRINT #1, "went on"
CLOSE #1
SYSTEM

failed:
e = ERR
RESUME NEXT
