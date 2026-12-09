$EXTENSIONS:CALLPARENS
$CONSOLE:ONLY
' Verification (2026-12-08): the line that turns CALLPARENS on (OpenSpec change call-parens, spec
' compiler/extensions "Named features and groups"). QB64pe rejects the line, "Syntax error" at line 1. QB64Rust
' reads it and runs the program, so this program is judged by tests\verification\diverged.
Show(3, 4)
SYSTEM

SUB Show (a AS LONG, b AS LONG)
    PRINT a + b
END SUB
