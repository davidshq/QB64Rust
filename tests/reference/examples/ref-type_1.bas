$EXTENSIONS:REFTYPES, DIMINIT, COLLECTIONS

REF TYPE City
    cname AS STRING
    army AS Army OR NOTHING
END TYPE
REF TYPE Army
    aname AS STRING
    supply AS LONG
    location AS City
END TYPE

DIM cairo AS City = NEW City(cname = "Cairo")
DIM grant AS Army = NEW Army(aname = "Grant", supply = 9, location = cairo)
cairo.army = grant

DIM attacker AS Army = grant
attacker.supply = 3
PRINT grant.supply; attacker = grant
PRINT grant.location.cname
IF cairo.army <> NOTHING THEN PRINT cairo.army.aname
END
