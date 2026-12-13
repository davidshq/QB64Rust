$CONSOLE:ONLY
' INPUT of &H, &O and &B numbers into an _INTEGER64 and an _UNSIGNED _INTEGER64, from standard input
' (v90_a3_input_hex_integer64.stdin; DIVERGENCES-QB64PE.md D-100). QB64pe compares such a number with a limit that
' only the branch for 32 bits and less sets, so for 64 bits the limit is whatever the stack held and digits past
' it are dropped. QB64Rust takes every digit up to 64 bits: 16 hex digits, 22 octal, 64 binary.
DIM a AS _INTEGER64, u AS _UNSIGNED _INTEGER64
INPUT a: PRINT a
INPUT a: PRINT a
INPUT a: PRINT a
INPUT a: PRINT a
INPUT u: PRINT u
INPUT u: PRINT u
INPUT u: PRINT u
SYSTEM
