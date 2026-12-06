$CONSOLE:ONLY
' Verification (modules, design B, measurement 2): names of three parts, for a FUNCTION, a SUB, a CONST and a shared variable.
CONST Words.priv.MAX = 10
DIM SHARED Words.priv.count AS LONG
Words.priv.Bump
PRINT Words.priv.Strip$("  a  "); Words.priv.count; Words.priv.MAX
SYSTEM

FUNCTION Words.priv.Strip$ (s$)
    Words.priv.Strip$ = LTRIM$(RTRIM$(s$))
END FUNCTION

SUB Words.priv.Bump
    Words.priv.count = Words.priv.count + 1
END SUB
