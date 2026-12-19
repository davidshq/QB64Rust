OPTION _EXPLICIT
SayHello "Sam"
SayHello "Ada"
PRINT "Twice 21 is"; Twice(21)
END

' Greets one person by name.
SUB SayHello (who AS STRING)
    PRINT "Hello, " + who + "!"
END SUB

' Gives a number doubled.
FUNCTION Twice% (n AS INTEGER)
    Twice = n * 2
END FUNCTION
