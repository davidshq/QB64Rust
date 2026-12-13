$EXTENSIONS:MODULES
$CONSOLE:ONLY
' Verification (2026-12-09): a module's procedure with a built-in's name (OpenSpec change utf8-strings; spec
' language/modules, "A module's procedure with a built-in's name", "Called with the module's name"; user,
' 2026-12-09). Words.Left$ is the module's; LEFT$ alone, here and in the module, is the built-in. QB64pe rejects
' the first line; this program is judged by its output in tests\verification\diverged\.
IMPORT Words FROM "v88_inc/words.bas"
PRINT Words.Left$("abc", 2); LEFT$("abc", 1)
SYSTEM
