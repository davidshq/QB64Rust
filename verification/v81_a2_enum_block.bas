$CONSOLE:ONLY
' Verification (2026-11-30): an ENUM block with no $EXTENSIONS line (OpenSpec change extensions-switch-enum).
' QB64pe has no ENUM; this records where and how it rejects the block.
ENUM Hue
    Red
    Green
END ENUM
PRINT "after the block"
SYSTEM
