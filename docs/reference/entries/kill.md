# KILL

`KILL name$` deletes a file.

## Syntax

```text
KILL name$
```

## Behavior

`KILL` deletes the file. A file that does not exist raises error 53.
<!-- src: language/file-io "File-system statements"; tests\reference\examples\kill_1 -->

The name may hold the patterns `*` and `?`: `KILL "save/*.tmp"` deletes every `.tmp` file of the folder, and
`KILL "save/?.txt"` every `.txt` file of a one-letter name.
<!-- src: verification\v82_s9_pairs_80 -->

`KILL` deletes files only. A folder is left as it is, and `RMDIR` removes it.
<!-- src: verification\v82_s9_pairs_80 -->

## Errors

- A missing file raises run-time error 53. So does a pattern that names no file, a folder, and a file in a
  folder that is not there.
  <!-- src: language/file-io "File-system statements"; verification\v82_s9_pairs_80 -->

## Differences

From QuickBASIC 4.5: `KILL` of a file that is open raises error 55, "File already open", there. QB64Rust raises
error 75 on Windows, as QB64pe (`DIVERGENCES-QB45.md` Q-053).
<!-- src: Q-053; verification\qb45\q45_file_open_rules -->

## Availability

<!-- begin generated: availability -->
Supported. All 8 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:kill_1 -->
```qb64
OPEN "kill_1.tmp" FOR OUTPUT AS #1: CLOSE #1
PRINT "Before KILL:"; _FILEEXISTS("kill_1.tmp")
KILL "kill_1.tmp"
PRINT "After KILL:"; _FILEEXISTS("kill_1.tmp")
ON ERROR GOTO handler
KILL "kill_1.tmp"
END

handler:
PRINT "KILL of a missing file: error"; ERR
RESUME NEXT
```

Output:

```text
Before KILL:-1 
After KILL: 0 
KILL of a missing file: error 53 

Press any key to continue
```
<!-- end generated -->

## See also

[`NAME`](name.md), [`RMDIR`](chdir.md), [`_FILEEXISTS`](_fileexists.md).
