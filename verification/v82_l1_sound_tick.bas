$CONSOLE:ONLY
' SOUND's frequency limits and the length of its clock tick (studies/58, R7). In the background at volume 0, each
' SOUND adds its length to PLAY(0), the seconds left to play: 1820 ticks are 100 s at 18.2 ticks a second and
' 101.1 s at 18. Each length is printed in tenths of a second. Nothing is heard, and SYSTEM ends the program
' without waiting for the queue.
DIM SHARED e AS INTEGER
DIM b AS DOUBLE, a AS DOUBLE
ON ERROR GOTO handler
PLAY "MB V0"
b = PLAY(0): SOUND 440, 1820, 0: a = PLAY(0)
PRINT "SOUND 440, 1820:"; CLNG((a - b) * 10); "tenths"
b = PLAY(0): SOUND 440, 182, 0: a = PLAY(0)
PRINT "SOUND 440, 182:"; CLNG((a - b) * 10); "tenths"
PRINT "frequencies, each for 18.2 ticks"
Try 19
Try 20
Try 36
Try 37
Try 19999
Try 20000
Try 32767
Try 32768
SYSTEM

handler:
e = ERR
RESUME NEXT

SUB Try (f AS SINGLE)
    DIM b AS DOUBLE, a AS DOUBLE
    e = 0
    b = PLAY(0): SOUND f, 18.2, 0: a = PLAY(0)
    PRINT f; "error"; e; "queued"; CLNG((a - b) * 10); "tenths"
END SUB
