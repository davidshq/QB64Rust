# List the files in a folder

The program lists the level files, those ending in `.lvl`, in its own folder, sorted by name.

<!-- begin generated: recipe:list-files -->
```qb64
DIM names(1 TO 100) AS STRING, found AS STRING
DIM count AS INTEGER, i AS INTEGER, j AS INTEGER

' Collect the names of the level files in the program's folder.
found = _FILES$("*.lvl")
DO WHILE found <> ""
    count = count + 1
    names(count) = found
    found = _FILES$
LOOP

' The file system gives no fixed order, so sort the names.
FOR i = 2 TO count
    found = names(i)
    j = i - 1
    DO WHILE j >= 1 _ANDALSO names(j) > found
        names(j + 1) = names(j)
        j = j - 1
    LOOP
    names(j + 1) = found
NEXT

PRINT count; "levels:"
FOR i = 1 TO count
    PRINT "  "; names(i)
NEXT
SYSTEM
```

Output:

```text
 3 levels:
  level1.lvl
  level2.lvl
  level3.lvl
```
<!-- end generated -->

The test puts `level1.lvl`, `level2.lvl`, `level3.lvl` and `notes.txt` beside the program.

## How it works

[`_FILES$`](../../reference/entries/_files-str.md)`("*.lvl")` starts a listing of the files that match the
pattern and gives the first name. Each `_FILES$` with no argument after it gives the next name, and an empty
string once there are none left. The loop keeps the names in the array `names`.

The names are then sorted with the insertion sort of [Sort an array](sort-an-array.md): strings compare by their
character codes, so `level1.lvl` comes before `level2.lvl`.

## Tips

The order in which `_FILES$` gives the names is the file system's. It is by name on Windows but not on Linux, so
a program that shows or uses the names in order sorts them itself.
<!-- src: verification\v49_b_files; read: libqb\internal\c\libqb\src\filesystem.cpp:28-34 -->

A listing of a whole folder, `_FILES$("")`, also gives `.` and `..`, the folder itself and the one above it. A
program skips those two names.
<!-- src: language/file-io "Listing a folder with _FILES$" -->
