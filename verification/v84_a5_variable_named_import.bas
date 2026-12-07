$CONSOLE:ONLY
' Verification (2026-12-06): variables named import, module and export, with no $EXTENSIONS line (OpenSpec change
' modules, spec language/modules "A variable named import").
import = 2: PRINT import
module = 3: export = 4: PRINT module + export
SYSTEM
