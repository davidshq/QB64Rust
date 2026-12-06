$CONSOLE:ONLY
url$ = "http://example.com/my page?name=Ann Lee&city=St. Paul"
PRINT _ENCODEURL$(url$)
PRINT _ENCODEURL$("50% off")
END
