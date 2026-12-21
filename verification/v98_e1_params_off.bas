' Shared records where PARAMS is off: an argument is the caller's variable.
$CONSOLE:ONLY
$EXTENSIONS:REFTYPES, DIMINIT
' PARAMS off: an argument is the caller's variable, as any other
DECLARE LIBRARY "v98_lib/refs"
    FUNCTION live_refs& ()
END DECLARE
REF TYPE Side
    title AS STRING
    cash AS LONG
END TYPE
DIM SHARED other AS Side OR NOTHING
other = NEW Side(title = "other")
DIM r AS Side OR NOTHING
r = NEW Side(title = "r", cash = 1)
Change r
IF r <> NOTHING THEN PRINT r.title; live_refs&
DIM m AS Side = NEW Side(title = "m")
Must m
PRINT m.title; live_refs&
Must (m)
Must NEW Side(title = "temp")
PRINT m.title; live_refs&
PRINT Get$(m); live_refs&
CALL Must(m)
PRINT m.title
SYSTEM
SUB Change (s AS Side OR NOTHING)
    s = other
END SUB
SUB Must (s AS Side)
    s.title = s.title + "!"
    s = NEW Side(title = "new" + s.title)
END SUB
FUNCTION Get$ (s AS Side)
    Get$ = s.title
END FUNCTION
