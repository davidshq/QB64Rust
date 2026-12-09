$EXTENSIONS:MODULES
MODULE Lists
IMPORT Words FROM "words_alias.bas"
EXPORT Join
FUNCTION Join$ (a AS STRING)
    Join$ = Words.Tidy$(a)
END FUNCTION
