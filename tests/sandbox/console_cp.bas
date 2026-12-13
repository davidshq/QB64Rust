$CONSOLE:ONLY
' A code page 437 program leaves its console's output code page as it found it (OpenSpec change utf8-input; spec
' language/unicode-strings, "A Windows console shows and reads UTF-8"). The twin of utf8_console_cp; QB64pe
' records it.
DECLARE DYNAMIC LIBRARY "kernel32"
    FUNCTION GetConsoleOutputCP~&
END DECLARE
OPEN "out.txt" FOR OUTPUT AS #1
PRINT #1, "output code page:"; GetConsoleOutputCP
CLOSE #1
SYSTEM
