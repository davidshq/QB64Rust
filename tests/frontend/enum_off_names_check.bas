' TEST: check-ok
' Spec compiler/extensions, "A name the program already uses": with no $EXTENSIONS line the words of `ENUM` are
' ordinary names.
enum = 3: PRINT enum
enumname$ = "x": PRINT enumname$
enumvalid = 1: PRINT enumvalid
