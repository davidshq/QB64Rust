' TEST: check-fail
' The block without the extension: the error names it (spec `language/try-blocks`, "The block with the extension off").
TRY
    OPEN "nofile.txt" FOR INPUT AS #1
CATCH
    PRINT ERR
END TRY
