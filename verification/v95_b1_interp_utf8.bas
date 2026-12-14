$STRINGS:UTF8
$EXTENSIONS:INTERPOLATION
$CONSOLE:ONLY
' Verification (2026-12-14): interpolated strings in a UTF-8 program, with text beyond ASCII around the braces
' and in a string in them (OpenSpec change string-interpolation; spec language/string-interpolation). QB64pe
' rejects the first two lines; this program is judged by its output in tests\verification\diverged\. Its twin
' v95_b2_interp_utf8_twin writes each string with CHR$ as the UTF-8 bytes this one stores, and QB64pe records
' it: the output must be the same.
DIM n AS LONG, w AS STRING
n = 3: w = "café"
PRINT $"{n} × {w} — ¡olé!"
PRINT LEN($"{w}"); $"{LEN(w)}"; $"«{UCASE$(w)}»"
SYSTEM
