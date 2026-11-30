$CONSOLE:ONLY
' Verification (D-084, QB64pe commit 996668229): a _MEM of _MEMSOUND after _SNDCLOSE of its sound. Here the mem
' lock is freed by _SNDCLOSE itself, so _MEMEXISTS is 0 as soon as _SNDCLOSE returns. QB64pe at the reference frees
' it later on the main loop's thread, so the block may still exist right after _SNDCLOSE. A block of _MEMNEW made
' and freed meanwhile stays as it should. The sound is never played. It needs a sound device: without one
' _SNDNEW gives 0.
DIM n AS LONG, m AS _MEM, b AS _MEM, i AS LONG
n = _SNDNEW(800, 1, 16, 8000)
PRINT "a sound:"; n > 0
m = _MEMSOUND(n)
PRINT "its block exists:"; _MEMEXISTS(m)
_SNDCLOSE n
PRINT "after _SNDCLOSE:"; _MEMEXISTS(m)
FOR i = 1 TO 100
    b = _MEMNEW(16)
    IF _MEMEXISTS(b) = 0 THEN PRINT "a new block does not exist": EXIT FOR
    _MEMFREE b
NEXT
_DELAY .2
PRINT "later:"; _MEMEXISTS(m)
SYSTEM
