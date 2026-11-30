$CONSOLE:ONLY
' Verification (2026-11-30): a TYPE block on one line, its parts separated by colons. An ENUM block follows the
' TYPE block's rule for what separates its members (OpenSpec change extensions-switch-enum, design D5).
TYPE a: x AS LONG: END TYPE
DIM v AS a
v.x = 5
PRINT v.x
SYSTEM
