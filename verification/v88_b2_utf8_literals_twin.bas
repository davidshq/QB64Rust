$CONSOLE:ONLY
' Verification (2026-12-09): the twin of v88_b1_utf8_literals in plain QB64 (OpenSpec change utf8-strings, design
' D9). Each literal is written with CHR$ as the UTF-8 bytes v88_b1 stores, so QB64pe records what v88_b1 must
' print. The file is ASCII.
DIM a AS STRING, b AS STRING, s AS STRING
PRINT LEN(CHR$(230) + CHR$(151) + CHR$(165) + CHR$(230) + CHR$(156) + CHR$(172))
PRINT LEN(CHR$(226) + CHR$(148) + CHR$(128)); ASC(CHR$(226) + CHR$(148) + CHR$(128))
PRINT LEN(CHR$(230) + CHR$(151) + CHR$(165))
PRINT LEN(CHR$(226) + CHR$(153) + CHR$(165))
a = "caf" + CHR$(195) + CHR$(169): b = "na" + CHR$(195) + CHR$(175) + "ve"
PRINT LEN(a); LEN(b)
s = CHR$(195) + CHR$(169)
PRINT LEN(LEFT$(s, 1)); ASC(s)
PRINT UCASE$("a" + CHR$(195) + CHR$(169)) = "A" + CHR$(195) + CHR$(169)
PRINT LEN(CHR$(196))
PRINT INSTR("Z" + CHR$(195) + CHR$(188) + "rich", "r"); MID$("Z" + CHR$(195) + CHR$(188) + "rich", 4, 1)
SYSTEM
