# CHDIR

`CHDIR` makes a folder the current one, `MKDIR` makes a new folder and `RMDIR` removes an empty one.

## Syntax

```text
CHDIR path$
MKDIR path$
RMDIR path$
```

## Behavior

`MKDIR` makes the folder, `CHDIR` makes it the folder that relative file names start from, and `RMDIR` removes it.
`CHDIR ".."` goes up one folder.
<!-- src: language/file-io "File-system statements"; tests\reference\examples\chdir_1 -->

Each raises QB64pe's errors, as for a folder that does not exist or is not empty.
<!-- src: language/file-io "File-system statements" -->

## Errors

- Error 76, "Path not found": `CHDIR` or `RMDIR` of a folder that does not exist, of a file, or of an empty
  string; `MKDIR` inside a folder that does not exist, or of an empty string.
  <!-- src: verification\v82_s1_argument_errors; read: libqb\internal\c\libqb\src\filesystem.cpp:494-503 -->
- Error 75, "Path/File access error": `MKDIR` of a name that a folder or a file already has, and `RMDIR` of a
  folder that is not empty.
  <!-- src: verification\v82_s1_argument_errors; read: libqb\internal\c\libqb\src\filesystem.cpp:975-1047 -->

## Availability

<!-- begin generated: availability -->
Supported. All 10 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:chdir_1 -->
```qb64
MKDIR "chdir_1_dir"
PRINT "Made:"; _DIREXISTS("chdir_1_dir")
CHDIR "chdir_1_dir"
OPEN "inside.tmp" FOR OUTPUT AS #1: CLOSE #1
KILL "inside.tmp"
CHDIR ".."
RMDIR "chdir_1_dir"
PRINT "Removed:"; _DIREXISTS("chdir_1_dir")
END
```

Output:

```text
Made:-1 
Removed: 0 

Press any key to continue
```
<!-- end generated -->

## See also

[`_CWD$`](_cwd-str.md), [`_DIREXISTS`](_fileexists.md), [`FILES`](files.md).
