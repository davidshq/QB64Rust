' TEST: check-fail
' With the extension DIMINIT off, a DIM with a value and a FOR line that declares its counter are the errors
' they were before the change declare-with-value.
DIM n AS LONG = 5
FOR i AS INTEGER = 1 TO 3
NEXT
