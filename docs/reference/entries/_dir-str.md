# _DIR$

`_DIR$("desktop")` gives the path of one of the user's folders: the desktop, documents and others the system knows.

## Syntax

<!-- begin generated: syntax -->
```text
_DIR$(folderspecification)
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Arguments

- The folder's name, such as `"desktop"` or `"documents"`.

## Result

A STRING, the folder's path.

## Behavior

`_DIR$` gives the path QB64pe's runtime gives for the name, ending with the folder separator.
<!-- src: language/builtin-functions "The system's folders, commands and build"; verification\v53_c_system; verification\v82_s5_folders -->

The names, in any letter case, and the other names each one takes:

| Folder | Names |
|---|---|
| Documents | `documents`, `document`, `text`, `my documents` |
| Music | `music`, `audio`, `sound`, `sounds`, `my music` |
| Pictures | `pictures`, `picture`, `image`, `images`, `photo`, `photos`, `dcim`, `camera`, `camera roll`, `my pictures` |
| Videos | `videos`, `video`, `movie`, `movies`, `my videos` |
| Downloads | `downloads`, `download` |
| Desktop | `desktop` |
| The user's application data | `appdata`, `application data`, `program data`, `data` |
| The local application data | `localappdata`, `local application data`, `local program data`, `local data` |
| The programs | `program files`, `programfiles` |
| The 32-bit programs | `program files (x86)`, `programfiles (x86)`, `program files(x86)`, `programfiles(x86)`, `programfilesx86`, `programfiles x86`, `program files x86`, `program files 86` |
| Temporary files | `temp`, `tmp`, `temp files` |
| The user's home | `home`, `user`, `profile`, `userprofile`, `user profile` |
| The system's fonts | `fonts`, `font` |
| The user's fonts | `user fonts`, `user font`, `userfonts`, `userfont` |
| Data shared by all users | `common program data`, `programdata` |
<!-- src: verification\v82_s5_folders; read: libqb\internal\c\libqb\src\filesystem.cpp:385-439 -->

Any other name gives the desktop's path, as does an empty string. A name with a blank at its start is another name.
<!-- src: verification\v82_s5_folders; read: libqb\internal\c\libqb\src\filesystem.cpp:385-439 -->

On Linux a folder that is not there gives the home folder (`HOME`), or `./` when `HOME` is not set.
<!-- src: read: libqb\internal\c\libqb\src\filesystem.cpp:220-380 -->

## Availability

<!-- begin generated: availability -->
Supported. All 3 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

<!-- probe: d$ = _DIR$("desktop") -->

## See also

[`_CWD$`](_cwd-str.md), [`_STARTDIR$`](_cwd-str.md).
