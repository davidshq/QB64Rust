$CONSOLE:ONLY
' _SNDOPEN's capability words (studies/58, R3). The program builds a WAV of half a second (8-bit, mono,
' 8000 Hz) in a string, writes it to files, and opens it with each word. It prints whether a handle came back and
' the sound's length. Nothing is played.
w$ = Wav$(4000)
OPEN "v82_e1.wav" FOR BINARY AS #1: PUT #1, , w$: CLOSE #1
OPEN "v82_e1.dat" FOR BINARY AS #1: PUT #1, , w$: CLOSE #1
OPEN "v82_e1.txt" FOR OUTPUT AS #1: PRINT #1, "not a sound": CLOSE #1

Try "v82_e1.wav", ""
Try "v82_e1.wav", "stream"
Try "v82_e1.wav", "nodecode"
Try "v82_e1.wav", "noasync"
Try "v82_e1.wav", "STREAM, NOASYNC"
Try "v82_e1.wav", "something else"
Try "v82_e1.dat", ""
Try "v82_e1.dat", "stream"
Try "v82_e1.txt", ""
Try "v82_e1_none.wav", ""
Try "", ""
h& = _SNDOPEN(w$, "memory")
PRINT "the bytes, memory: handle"; h& > 0; " length"; _SNDLEN(h&)
_SNDCLOSE h&
h& = _SNDOPEN(w$, "Memory, Stream")
PRINT "the bytes, Memory, Stream: handle"; h& > 0; " length"; _SNDLEN(h&)
_SNDCLOSE h&
h& = _SNDOPEN(w$)
PRINT "the bytes, no word: handle"; h&

' A streamed file stays open until libqb's sound loop frees it, so KILL is tried for up to 5 seconds.
ON ERROR GOTO again
FOR i = 1 TO 50
    failed = 0
    KILL "v82_e1.wav"
    IF failed = 0 THEN EXIT FOR
    _DELAY 0.1
NEXT
ON ERROR GOTO 0
KILL "v82_e1.dat": KILL "v82_e1.txt"
SYSTEM

again:
failed = -1
RESUME NEXT

SUB Try (f$, words$)
    IF words$ = "" THEN h& = _SNDOPEN(f$) ELSE h& = _SNDOPEN(f$, words$)
    PRINT "["; f$; "] ["; words$; "]: handle"; h& > 0;
    IF h& > 0 THEN PRINT " length"; _SNDLEN(h&): _SNDCLOSE h& ELSE PRINT
END SUB

FUNCTION Wav$ (n&)
    d$ = SPACE$(n&)
    FOR i& = 1 TO n&
        MID$(d$, i&, 1) = CHR$(128 + INT(60 * SIN(i& / 4)))
    NEXT
    Wav$ = "RIFF" + MKL$(36 + n&) + "WAVE" + "fmt " + MKL$(16) + MKI$(1) + MKI$(1) + MKL$(8000) + MKL$(8000) + MKI$(1) + MKI$(8) + "data" + MKL$(n&) + d$
END FUNCTION
