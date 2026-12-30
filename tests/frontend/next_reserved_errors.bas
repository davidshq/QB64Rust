' TEST: check-fail-next
' The twelve words that the edition `next` reserves beside those of the edition `qb64pe`, each as a variable's name.
$EXTENSIONS:QB64RUST
DIM enum AS LONG
DIM enumname AS LONG
DIM enumvalid AS LONG
DIM module AS LONG
DIM export AS LONG
DIM import AS LONG
DIM ref AS LONG
DIM new AS LONG
DIM nothing AS LONG
DIM try AS LONG
DIM catch AS LONG
DIM finally AS LONG
' `LIST` is a name, and so is a longer word.
DIM list AS LONG, newer AS LONG
list = 1: newer = 2
PRINT list; newer
SYSTEM
