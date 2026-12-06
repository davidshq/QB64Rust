' TEST: warnings
' `hides-shared` (spec `compiler/lints`, "Local hiding a shared variable"): reported for the `DIM` in `Local`, the
' `REDIM` in `Again`, whose `score` also gets `never-set`, the local of another type in `Other`, the plain `DIM`
' in `Plain`, and the local array of another type in `OwnArray`. Quiet for `SHARED score`, for a parameter of the
' name (`Param`), for a `DIM` of the shared array's own name and type (`SameArray`), which is that array, and for
' a plain local beside a shared array or variable declared with a suffix (`Suffixed`), which the plain name never
' meant.
$CONSOLE:ONLY
DIM SHARED score AS LONG
DIM SHARED cells(3) AS LONG
DIM SHARED marks%(3)
DIM SHARED total%
score = 1
Local
Again
UsesShared
Other
Param 3
Plain
OwnArray
SameArray
Suffixed
SUB Local
    DIM score AS LONG
    score = 2
    PRINT score
END SUB
SUB Again
    REDIM score AS LONG
    PRINT score
END SUB
SUB UsesShared
    SHARED score
    PRINT score
END SUB
SUB Other
    DIM score AS STRING
    score = "x"
    PRINT score
END SUB
SUB Param (score AS LONG)
    PRINT score
END SUB
SUB Plain
    DIM score
    score = 1.5
    PRINT score
END SUB
SUB OwnArray
    DIM cells(2) AS STRING
    cells(1) = "a"
    PRINT cells(1)
END SUB
SUB SameArray
    DIM cells(3) AS LONG
    PRINT cells(1)
END SUB
SUB Suffixed
    DIM marks(2) AS STRING
    DIM total AS STRING
    marks(1) = "a"
    total = "b"
    PRINT marks(1), marks%(1), total, total%
END SUB
