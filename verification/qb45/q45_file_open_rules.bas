' QB 4.5: FIELD strings after CLOSE ("set to null", its manual says), and
' KILL, NAME and a second OPEN FOR OUTPUT of a file that is open (error 55,
' "File already open").
ON ERROR GOTO h
OPEN "OUT.TXT" FOR OUTPUT AS #1
OPEN "Q45A.DAT" FOR RANDOM AS #2 LEN = 8
FIELD #2, 8 AS f$
LSET f$ = "abcdefgh"
CLOSE #2
PRINT #1, "1. after CLOSE ["; f$; "]"
OPEN "Q45B.DAT" FOR OUTPUT AS #3
PRINT #1, "2. KILL open";: KILL "Q45B.DAT": PRINT #1, " no error"
PRINT #1, "3. NAME open";: NAME "Q45B.DAT" AS "Q45C.DAT": PRINT #1, " no error"
PRINT #1, "4. OPEN again";: OPEN "Q45B.DAT" FOR OUTPUT AS #4: PRINT #1, " no error"
PRINT #1, "5. OPEN again INPUT";: OPEN "Q45B.DAT" FOR INPUT AS #5: PRINT #1, " no error"
CLOSE #3, #4, #5
KILL "Q45A.DAT"
KILL "Q45B.DAT"
PRINT #1, "end"
CLOSE #1
SYSTEM
h:
PRINT #1, "[error"; ERR; "]"
RESUME NEXT
