$CONSOLE:ONLY
' Verification (modules, design B): a whole module as design B writes it, with an exported and a private function.
'$MODULE: Words
'$EXPORT: Words.Tidy, Words.Pad

PRINT "["; Words.Tidy$("  a  "); "]"
PRINT "["; Words.Pad$("a", 3); "]"
SYSTEM

FUNCTION Words.Tidy$ (s$)
    Words.Tidy$ = Words.priv.Strip$(s$)
END FUNCTION

FUNCTION Words.Pad$ (s$, n)
    Words.Pad$ = LEFT$(s$ + SPACE$(n), n)
END FUNCTION

FUNCTION Words.priv.Strip$ (s$)
    Words.priv.Strip$ = LTRIM$(RTRIM$(s$))
END FUNCTION
