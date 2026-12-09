' TEST: check-fail
' Spec language/modules, "An import of another kind is refused", "A Python library".
$EXTENSIONS:MODULES
IMPORT PYTHON "pandas" AS pd
