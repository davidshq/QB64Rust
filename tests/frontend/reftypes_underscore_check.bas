' TEST: check-ok
' The underscore spelling leaves the plain words to the program (spec `compiler/extensions`, "The underscore spelling
' of REFTYPES").
$CONSOLE:ONLY
$EXTENSIONS:_REFTYPES, DIMINIT
_REF TYPE City
    cname AS STRING
    near AS City OR _NOTHING
END TYPE
DIM c AS City = _NEW City(cname = "a"), nothing AS LONG, new AS LONG
nothing = 3: new = nothing + 1: ref = new
IF c.near <> _NOTHING THEN PRINT c.near.cname
c.near = _NOTHING
PRINT nothing; new; ref
