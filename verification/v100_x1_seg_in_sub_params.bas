$CONSOLE:ONLY
' SEG in a SUB's own parameter list is an error in QB64pe, unlike in a DECLARE line, which QB64pe skips
' (v100_a2_declare_unchecked).
Show 1
SUB Show (SEG n)
    PRINT n
END SUB
