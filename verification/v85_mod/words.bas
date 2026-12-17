$EXTENSIONS:MODULES, COLLECTIONS
' The module of verification\v85_f3_module_collections (OpenSpec change lists-and-maps, task 5.3): an exported
' FUNCTION that returns a list, an exported list variable, and an exported TYPE that a list of it names.
MODULE Words
EXPORT Split, seen, Pt, Points
TYPE Pt
    x AS LONG
END TYPE
DIM SHARED seen AS LIST OF STRING
FUNCTION Split (s AS STRING, sep AS STRING) RETURNS LIST OF STRING
    DIM start AS LONG, at AS LONG
    start = 1
    DO
        at = INSTR(start, s, sep)
        IF at = 0 THEN EXIT DO
        Split.Add MID$(s, start, at - start)
        start = at + LEN(sep)
    LOOP
    Split.Add MID$(s, start)
    seen.Add s
END FUNCTION
FUNCTION Points (n AS LONG) RETURNS LIST OF Pt
    DIM p AS Pt, i AS LONG
    FOR i = 1 TO n
        p.x = i * 10
        Points.Add p
    NEXT
END FUNCTION
