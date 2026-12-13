$STRINGS:UTF8
' The standard module Text, which no folder holds (OpenSpec change utf8-strings, design D6), in a UTF-8 program:
' each of its eleven functions (spec library/text). cp437_test.bas tests it in a code page 437 program.
$EXTENSIONS:MODULES, COLLECTIONS
IMPORT Text

SUB TestCount
    AssertEqualInt 2, Text.Count("ab"), "ASCII"
    AssertEqualInt 5, Text.Count("café!"), "an é is one character"
    AssertEqualInt 0, Text.Count(""), "empty"
END SUB

SUB TestLeftRightMid
    AssertEqualStr "caf", Text.Left$("café", 3), "Left$"
    AssertEqualStr "café", Text.Left$("café", 9), "Left$ past the end"
    AssertEqualStr "fé", Text.Right$("café", 2), "Right$"
    AssertEqualStr "é€", Text.Mid$("aé€b", 2, 2), "Mid$"
    AssertEqualStr "", Text.Mid$("ab", 5, 1), "Mid$ past the end"
END SUB

SUB TestCharCode
    AssertEqualStr "€", Text.Char$(8364), "Char$"
    AssertEqualInt 3, LEN(Text.Char$(8364)), "three bytes"
    AssertEqualInt 8364, Text.Code("€uro"), "Code"
END SUB

SUB TestCodes
    DIM points AS LIST OF LONG
    points = Text.Codes("aé")
    AssertEqualInt 2, points.Count, "two characters"
    AssertEqualInt 97, points[0], "a"
    AssertEqualInt 233, points[1], "é"
    AssertEqualStr "aé", Text.FromCodes$(points), "FromCodes$"
END SUB

SUB TestValid
    AssertTrue Text.Valid("café"), "UTF-8"
    AssertFalse Text.Valid("caf" + CHR$(233)), "a lone byte above 127"
    AssertEqualInt 65533, Text.Code(CHR$(255)), "a byte that is no character"
END SUB

SUB TestConversions
    AssertEqualStr "é", Text.Cp437ToUtf8$(CHR$(130)), "byte 130 is é in code page 437"
    AssertEqualStr CHR$(130) + "?", Text.Utf8ToCp437$("é€"), "€ is not in code page 437"
END SUB
