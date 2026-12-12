' Times _PUTIMAGE of a 32 x 32 sprite with blending on and off, for the tip on _DONTBLEND in the guide's
' "Pictures and sprites" (tools/guide/README.md). The sprite has opaque, half-transparent and transparent pixels.
$CONSOLE:ONLY
CONST COUNT = 200000
DIM sprite AS LONG
DIM target AS LONG
DIM n AS LONG
DIM start AS DOUBLE
DIM blended AS DOUBLE
DIM copied AS DOUBLE
sprite = _NEWIMAGE(32, 32, 32)
_DONTBLEND sprite
_DEST sprite
CLS , _RGBA32(255, 255, 255, 128)
LINE (0, 0)-(31, 3), _RGBA32(0, 0, 0, 0), BF
CIRCLE (16, 16), 10, _RGB32(220, 40, 40)
PAINT (16, 16), _RGB32(220, 40, 40)
target = _NEWIMAGE(640, 480, 32)
_DEST target
CLS , _RGB32(0, 0, 255)
_BLEND sprite
start = TIMER(0.001)
FOR n = 1 TO COUNT
    _PUTIMAGE (n MOD 600, n MOD 440), sprite, target
NEXT
blended = TIMER(0.001) - start
_DONTBLEND target
start = TIMER(0.001)
FOR n = 1 TO COUNT
    _PUTIMAGE (n MOD 600, n MOD 440), sprite, target
NEXT
copied = TIMER(0.001) - start
_DEST _CONSOLE
PRINT USING "blending on: #.### s, off: #.### s, on / off: ##.##"; blended; copied; blended / copied
SYSTEM
