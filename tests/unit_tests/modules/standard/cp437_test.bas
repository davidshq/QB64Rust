' The standard module Text in a code page 437 program (the default; OpenSpec change utf8-strings, spec
' library/text): each character is one byte, and Char$ gives the byte of a code point code page 437 has.
$EXTENSIONS:MODULES, COLLECTIONS
IMPORT Text

SUB TestBytes
    AssertEqualInt 4, Text.Count("caf" + CHR$(130)), "one byte, one character"
    AssertEqualStr CHR$(130), Text.Right$("caf" + CHR$(130), 1), "Right$"
    AssertEqualStr "af", Text.Mid$("caf", 2, 5), "Mid$"
END SUB

SUB TestCodePoints
    AssertEqualInt 233, Text.Code(CHR$(130)), "byte 130 is the code point of é"
    AssertEqualStr CHR$(130), Text.Char$(233), "Char$ gives the byte"
    AssertEqualInt 9472, Text.Code(CHR$(196)), "byte 196 is a box line"
    AssertTrue Text.Valid(CHR$(255)), "every byte is a character"
END SUB
