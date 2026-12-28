' TEST: check-fail
' With DIMINIT off, a FOR EACH line cannot declare its variable (OpenSpec change next-declarations).
$EXTENSIONS:COLLECTIONS
DIM items AS LIST OF LONG
FOR EACH n AS LONG IN items
NEXT
