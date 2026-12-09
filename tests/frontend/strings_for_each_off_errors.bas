' TEST: check-fail
' Spec language/unicode-strings, "FOR EACH over a string where the feature is off": "Only ENUM on" (design D4 of
' utf8-strings). A name that is no string keeps the message of spec language/enums.
$EXTENSIONS:ENUM
DIM c AS LONG, t AS STRING
FOR EACH c IN s$
NEXT
FOR EACH c IN t
NEXT
FOR EACH c IN total
NEXT
