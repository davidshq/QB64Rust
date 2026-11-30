' QB 4.5: what BC accepts and rejects, from its manual. The record lists BC's
' messages; BC still writes an object file, so the lines it accepts run too.
' Named COMMON, a second OPTION BASE, TRON and TROFF, a name starting with FN,
' a STRING * n parameter, a DECLARE that disagrees with its SUB, POKE of 300
' as a constant and in a variable, ERDEV, CLEAR in a SUB.
DECLARE SUB s2 (a AS INTEGER)
COMMON SHARED /blk/ cb
ON ERROR GOTO h
OPEN "OUT.TXT" FOR OUTPUT AS #1
OPTION BASE 1
OPTION BASE 0
TRON
TROFF
fnx = 5
PRINT #1, "1. fnx"; fnx
DEF SEG = VARSEG(i%)
POKE VARPTR(i%), 300
PRINT #1, "2. POKE 300"; i%
k = 300: POKE VARPTR(i%), k
DEF SEG
PRINT #1, "3. POKE k"; i%
PRINT #1, "4. ERDEV"; ERDEV; "["; ERDEV$; "]"
PRINT #1, "5. CLEAR in SUB";: CALL s3: PRINT #1, " no error"
PRINT #1, "end"
CLOSE #1
SYSTEM
h:
PRINT #1, "[error"; ERR; "]"
RESUME NEXT
SUB s1 (t AS STRING * 4)
END SUB
SUB s2 (a AS LONG)
END SUB
SUB s3
CLEAR
END SUB
