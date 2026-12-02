$CONSOLE:ONLY
' The options string of OPEN "COMn:" (studies/58, R3). libqb checks the string before it opens the port: a
' string it rejects is error 64, "Bad file name". A string it takes goes on to the port, and COM200, which no
' machine has, is then error 68, "Device unavailable". So 64 or 68 shows how each string was read.
DIM SHARED e AS INTEGER
ON ERROR GOTO handler

Try "COM200:"
Try "COM200:9600"
Try "COM200:9600,N,8,1"
Try "COM200:9600,E,7,2"
Try "COM200:9600,O,8,1.5"
Try "COM200:9600,S,8,1"
Try "COM200:9600,M,5,1"
Try "COM200:9600,PE,8,1"
Try "COM200:,N,8,1"
Try "COM200:9600,,,"
Try "com200:9600,n,8,1,bin"
Try "COM200:9600,N,8,1,ASC"
Try "COM200:9600,N,8,1,ASC,LF"
Try "COM200:9600,N,8,1,RS"
Try "COM200:9600,N,8,1,CD0,CS0,DS0,OP0"
Try "COM200:9600,N,8,1,CD65535"
Try "COM200:9600,N,8,1,OP"
Try "COM200:9600,N,8,1,TB2048,RB2048"
Try "COM200:9600,N,8,1,BIN,RS,LF,CD,CS,DS,OP,TB,RB"
PRINT "rejected:"
Try "COM200:0,N,8,1"
Try "COM200:09600,N,8,1"
Try "COM200:9600,X,8,1"
Try "COM200:9600,N,4,1"
Try "COM200:9600,N,9,1"
Try "COM200:9600,N,8,3"
Try "COM200:9600,N,8,1,XX"
Try "COM200:9600,N,8,1,BIN,ASC"
Try "COM200:9600,N,8,1,RS,RS"
Try "COM200:9600,N,8,1,CD65536"
Try "COM200:9600,N,8,1,1000"
Try "COM200:9600 ,N,8,1"
Try "COM200:9600,N,8,1,ABCD"
Try "COM256:9600,N,8,1"
SYSTEM

handler:
e = ERR
RESUME NEXT

SUB Try (f$)
    e = 0
    OPEN f$ FOR RANDOM AS #1
    PRINT "["; f$; "]: error"; e
    IF e = 0 THEN CLOSE #1
END SUB
