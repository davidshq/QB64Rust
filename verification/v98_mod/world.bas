$EXTENSIONS:QB64RUST
MODULE World
EXPORT City, Side, Army, Order, best, Capital, Show, Roads
REF TYPE Side
    title AS STRING
END TYPE
REF TYPE City
    cname AS STRING
    owner AS Side
    army AS Army OR NOTHING
    near AS LIST OF City
END TYPE
REF TYPE Army
    supply AS LONG
END TYPE
TYPE Order
    dest AS City OR NOTHING
END TYPE
DIM SHARED best AS City OR NOTHING
FUNCTION Capital (n AS STRING) RETURNS City
    DIM c AS City = NEW City(cname = n, owner = NEW Side(title = "S"), army = NEW Army(supply = 3))
    best = c
    RETURN c
END FUNCTION
SUB Show (c AS City)
    PRINT c.cname; " of "; c.owner.title
END SUB
FUNCTION Roads (c AS City) RETURNS LIST OF City
    RETURN c.near
END FUNCTION
