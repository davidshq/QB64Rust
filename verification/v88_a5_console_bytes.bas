$CONSOLE:ONLY
' Verification (2026-12-09): a console program prints the two bytes of the UTF-8 text of "é", 0xC3 0xA9,
' with standard output redirected (OpenSpec change utf8-strings, task 1.3). The recording holds the bytes
' the program wrote; what a console window shows for them is written in verification\README.md.
PRINT CHR$(195) + CHR$(169)
PRINT LEN(CHR$(195) + CHR$(169))
SYSTEM
