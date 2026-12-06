$CONSOLE:ONLY
' The folder names _DIR$ takes, and the separator at the end of _DIR$, _CWD$ and _STARTDIR$ (studies/58, section
' 4.5). No path is printed, since paths hold the user's name: each name of a folder is compared with the first name
' of its group, any other name with "desktop", and each path is checked for a separator at its end.
s$ = "\": IF INSTR(_OS$, "[WINDOWS]") = 0 THEN s$ = "/"
PRINT "_CWD$ ends with the separator: "; Yes$(RIGHT$(_CWD$, 1) = s$)
PRINT "_STARTDIR$ ends with the separator: "; Yes$(RIGHT$(_STARTDIR$, 1) = s$)
CHDIR ".."
PRINT "after CHDIR .., _CWD$ ends with the separator: "; Yes$(RIGHT$(_CWD$, 1) = s$)
CHDIR _STARTDIR$
DO
    READ g$
    IF g$ = "end" THEN EXIT DO
    started = 0
    DO
        READ n$
        IF n$ = "." THEN EXIT DO
        IF started = 0 THEN
            started = -1
            first$ = n$
            d$ = _DIR$(n$)
            PRINT g$; ": "; n$; ", ends with the separator "; Yes$(RIGHT$(d$, 1) = s$); ", the desktop's "; Yes$(d$ = _DIR$("desktop"))
        ELSEIF _DIR$(n$) <> d$ THEN
            PRINT g$; ": "; n$; " differs from "; first$
        END IF
    LOOP
    PRINT g$; ": the others agree"
LOOP
SYSTEM

DATA documents,documents,DOCUMENTS,Document,TEXT,MY DOCUMENTS,.
DATA music,music,AUDIO,SOUND,sounds,MY MUSIC,.
DATA pictures,pictures,picture,image,images,my pictures,dcim,camera,camera roll,photo,photos,.
DATA videos,videos,video,movie,movies,my videos,.
DATA downloads,downloads,download,.
DATA desktop,desktop,DESKTOP,.
DATA appdata,appdata,application data,program data,data,.
DATA local data,local data,localappdata,local application data,local program data,.
DATA program files,program files,programfiles,.
DATA program files (x86),program files (x86),programfilesx86,programfiles x86,program files x86,program files 86,programfiles (x86),program files(x86),programfiles(x86),.
DATA temp,temp,tmp,temp files,.
DATA home,home,user,profile,userprofile,user profile,.
DATA fonts,fonts,font,.
DATA user fonts,user fonts,userfont,user font,userfonts,.
DATA common program data,common program data,programdata,.
DATA other names,"",nothing,my desktop," desktop",.
DATA end

FUNCTION Yes$ (b AS LONG)
    IF b THEN Yes$ = "yes" ELSE Yes$ = "no"
END FUNCTION
