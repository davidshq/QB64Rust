' TEST: check-fail
' A shared record as an argument with PARAMS off: passed as any other argument of the file, so the argument's type is
' the parameter's (spec `language/shared-records`, "Passing a shared record").
$CONSOLE:ONLY
$EXTENSIONS:REFTYPES, DIMINIT
REF TYPE Army
    title AS STRING
END TYPE
REF TYPE City
    cname AS STRING
END TYPE
DIM lee AS Army = NEW Army, r AS City = NEW City, maybe AS City OR NOTHING
maybe = r
Hold lee
CALL Hold(lee)
Hold 5
Hold "r"
Hold NOTHING
Hold r
Hold NEW City
Hold (r)
Perhaps r
Perhaps maybe
Perhaps NOTHING

SUB Hold (c AS City)
    c.cname = "Held"
END SUB
SUB Perhaps (c AS City OR NOTHING)
    c = NOTHING
END SUB
