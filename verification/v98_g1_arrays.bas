' Arrays of references: stored, copied whole, erased, STATIC, and of two dimensions.
$CONSOLE:ONLY
$EXTENSIONS:QB64RUST
DECLARE LIBRARY "v98_lib/refs"
    FUNCTION live_refs& ()
END DECLARE
REF TYPE Side
 cash AS LONG
END TYPE
DIM a(3) AS Side OR NOTHING, b(3) AS Side OR NOTHING, i AS LONG
REDIM c(3) AS Side OR NOTHING
FOR i = 0 TO 3: a(i) = NEW Side(cash = i): b(i) = NEW Side(cash = -i): NEXT
PRINT live_refs&
PRINT live_refs&; b(2) = a(2)
b(0) = NEW Side(cash = 9)
PRINT live_refs&; a(2) = a(1); b(3) = a(3); b(2) = a(3)
c() = b()
PRINT c(2) = b(2); live_refs&
ERASE a, b
PRINT live_refs&
ERASE c
PRINT live_refs&
Opt(1)
Opt(2)
DIM x(1 TO 2, 1 TO 2) AS Side OR NOTHING
x(2, 1) = NEW Side(cash = 21)
DIM e AS Side OR NOTHING = x(2, 1)
IF e <> NOTHING THEN PRINT e.cash
DIM l AS LIST OF Side = [NEW Side(cash = 1), NEW Side(cash = 2)]
l.Reverse
PRINT l[0].cash; l.Count
SYSTEM
SUB Opt (n AS LONG)
  STATIC s(2) AS Side OR NOTHING
  DIM t(2) AS Side OR NOTHING
  s(n) = NEW Side: t(n) = NEW Side
  PRINT "static"; live_refs&
END SUB
