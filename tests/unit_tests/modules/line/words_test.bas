' Modules turned on by the test file's own line, and a module named by its file.
$EXTENSIONS:MODULES
IMPORT Words FROM "words.bm"

SUB TestTidy
    AssertEqualStr "[b]", Words.Tidy$(" b "), "a module the test file turns on"
END SUB
