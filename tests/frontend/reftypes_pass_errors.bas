' TEST: check-fail
' A shared record as an argument with PARAMS on (spec `language/shared-records`, "Passing a shared record").
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
REF TYPE Army
    title AS STRING
    supply AS LONG
END TYPE
REF TYPE City
    cname AS STRING
    owner AS Army
    army AS Army OR NOTHING
    roads AS LIST OF LONG
END TYPE
DIM lee AS Army = NEW Army, r AS City = NEW City(owner = lee), maybe AS City OR NOTHING = r
DIM l AS LIST OF Army
Hold(lee)
Hold(NOTHING)
Hold(5)
Hold("r")
Hold(l)
Count(r)
Text(r)
Many(r)
Replace(r)
Replace(BYREF NEW City(owner = lee))
Replace(BYREF maybe)
Perhaps(BYREF r)
Hold(r)
Hold(NEW City(owner = lee))
Perhaps(r)
Perhaps(NOTHING)
Replace(BYREF r)
Perhaps(BYREF maybe)

SUB Hold (c AS City)
    c.cname = "Held"
END SUB
SUB Count (n AS LONG)
    PRINT n
END SUB
SUB Text (s AS STRING)
    PRINT s
END SUB
SUB Many (l AS LIST OF City)
    PRINT l.Count
END SUB
SUB Replace (BYREF c AS City)
    c = NEW City(owner = c.owner)
END SUB
SUB Perhaps (BYREF c AS City OR NOTHING)
    c = NOTHING
END SUB
