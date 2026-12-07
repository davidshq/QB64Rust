' TEST: check-ok
' Spec language/modules, "A module's name clashes only with a name that can stand before a dot": "A plain variable
' named like the module". No dot follows a plain variable, a CONST, a label, a TYPE or a procedure, so each may
' have the module's name or alias: `words$` and the label `Words` beside `Words.Tidy$`, the CONST `W`, the TYPE
' `Words` and the SUB `Show` with its parameter `w&` beside the alias `W`. The modules are mod\words_alias.bas and
' mod\lists_uses.bas.
$EXTENSIONS:MODULES
IMPORT Words FROM "mod/words_alias.bas"
IMPORT Lists AS W FROM "mod/lists_uses.bas"
CONST W = 2
TYPE Words
    n AS LONG
END TYPE
DIM r AS Words
words$ = "  a  "
r.n = W
Words:
PRINT Words.Tidy$(words$); W.Join$(words$); r.n
Show 3
SUB Show (w&)
    PRINT w&
END SUB
