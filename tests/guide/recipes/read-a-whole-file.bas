$CONSOLE:ONLY
DIM text AS STRING, lineText AS STRING, count AS INTEGER

' All at once: the whole file in one string.
text = _READFILE$("poem.txt")
PRINT "The file holds"; LEN(text); "bytes."

' Line by line, numbering each line.
OPEN "poem.txt" FOR INPUT AS #1
DO UNTIL EOF(1)
    LINE INPUT #1, lineText
    count = count + 1
    PRINT count; lineText
LOOP
CLOSE #1
SYSTEM
