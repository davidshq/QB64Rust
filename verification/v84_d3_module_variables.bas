$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-06): a module's own variables (OpenSpec change modules, spec language/modules "A module's
' own variables": "Kept between calls", "A SHARED statement"; "A module's statements run before the main
' program", "Setup of a variable"). The module is v84_mod\words_vars.bas. QB64pe rejects the $EXTENSIONS line,
' so this program is judged by tests\verification\diverged.
IMPORT Words FROM "v84_mod/words_vars.bas"
PRINT Words.Pad$("a")
x$ = Words.Tidy$("b"): x$ = Words.Tidy$("c")
PRINT Words.Used&
PRINT Words.Counted&
SYSTEM
