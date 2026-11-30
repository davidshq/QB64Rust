$CONSOLE:ONLY
' Verification (2026-11-30): FOR EACH c IN name (OpenSpec change extensions-switch-enum). In QB64pe this is a FOR
' whose counter is named EACH, so it needs = next; this records how it rejects the line.
DIM c AS LONG
FOR EACH c IN Hue
    PRINT c
NEXT
SYSTEM
