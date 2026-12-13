$CONSOLE:ONLY
$STRINGS:UTF8
' A UTF-8 program sets its console's output code page to UTF-8, 65001, before its first statement (OpenSpec change
' utf8-input; spec language/unicode-strings, "A Windows console shows and reads UTF-8"). Its code page 437 twin
' is console_cp. QB64pe rejects $STRINGS (D-094): the recording is a reviewed output.
DECLARE DYNAMIC LIBRARY "kernel32"
    FUNCTION GetConsoleOutputCP~&
END DECLARE
OPEN "out.txt" FOR OUTPUT AS #1
PRINT #1, "output code page:"; GetConsoleOutputCP
CLOSE #1
SYSTEM
