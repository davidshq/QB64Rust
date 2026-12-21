$EXTENSIONS:REFTYPES, DIMINIT

REF TYPE Side
    title AS STRING
    cash AS LONG
END TYPE

DIM s AS Side = NEW Side(cash = 500, title = "Rebels")
DIM t AS Side = NEW Side(title = "Rebels")
PRINT s.title; s.cash
PRINT t.title; t.cash
t.cash = 500
PRINT s = t
END
