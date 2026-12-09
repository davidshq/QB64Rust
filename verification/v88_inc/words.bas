$EXTENSIONS:MODULES
' The module of v88_d4_builtin_name: an exported FUNCTION with a built-in's name.
MODULE Words
EXPORT Left

FUNCTION Left$ (s AS STRING, n AS LONG)
    Left$ = "<" + LEFT$(s, n) + ">"
END FUNCTION
