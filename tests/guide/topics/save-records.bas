$CONSOLE:ONLY
' Keeps the best scores in a RANDOM file of records of one size: record n is read or written by its number, and
' changed in place. Then every record is read into a list.
CONST SCORES_FILE = "scores.dat"

TYPE Score
    player AS STRING * 8
    moves AS INTEGER
END TYPE

DIM entry AS Score
DIM scores AS LIST OF Score
DIM h AS LONG
DIM n AS LONG

' Write four records.
h = FREEFILE
OPEN SCORES_FILE FOR RANDOM AS #h LEN = LEN(entry)
AddScore(h, 1, "Ann", 88)
AddScore(h, 2, "Bob", 95)
AddScore(h, 3, "Cy", 120)
AddScore(h, 4, "Dee", 101)
PRINT "The file holds"; LOF(h) \ LEN(entry); "records of"; LEN(entry); "bytes."

' Cy plays again and does better: read record 3, change it, write it back in the same place.
GET #h, 3, entry
PRINT "Record 3 was: "; RTRIM$(entry.player); entry.moves
entry.moves = 79
PUT #h, 3, entry

' Read every record into a list.
FOR n = 1 TO LOF(h) \ LEN(entry)
    GET #h, n, entry
    scores.Add(entry)
NEXT
CLOSE #h
PRINT "The list holds"; scores.Count; "scores:"
FOR n = 0 TO scores.Count - 1
    PRINT "  "; scores[n].player; scores[n].moves
NEXT
SYSTEM

' Writes record n of the open file h: who and in how many moves.
SUB AddScore (h AS LONG, n AS LONG, who AS STRING, moves AS INTEGER)
    DIM entry AS Score
    entry.player = who
    entry.moves = moves
    PUT #h, n, entry
END SUB
