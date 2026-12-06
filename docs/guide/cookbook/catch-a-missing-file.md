# Carry on when a file is missing

The program tries to read a settings file that is not there, catches the error, and goes on with its default
settings.

<!-- begin generated: recipe:catch-a-missing-file -->
```qb64
DIM problem AS INTEGER, volume AS INTEGER

volume = 50 ' the setting used when there is no settings file

' From here on, a run-time error jumps to the label Trouble instead of ending the program.
ON ERROR GOTO Trouble

problem = 0
OPEN "settings.txt" FOR INPUT AS #1
IF problem = 0 THEN
    INPUT #1, volume
    CLOSE #1
ELSE
    PRINT "Could not read settings.txt: error"; problem; "("; _ERRORMESSAGE$(problem); ")"
    PRINT "Using the defaults."
END IF
PRINT "Volume:"; volume
SYSTEM

Trouble:
problem = ERR ' remember which error it was
RESUME NEXT ' and go on with the line after the one that failed
```

Output:

```text
Could not read settings.txt: error 53 (File not found)
Using the defaults.
Volume: 50 
```
<!-- end generated -->

## How it works

Without help, opening a file that does not exist stops the program with error 53, "File not found".
[`ON ERROR GOTO`](../../reference/entries/on-error.md) `Trouble` sends any run-time error to the label `Trouble`
instead.

There, [`ERR`](../../reference/entries/err.md) gives the number of the error, and the program keeps it in
`problem`. [`RESUME NEXT`](../../reference/entries/resume.md) then goes back to the line after the one that
failed, the `IF`, which sees that `problem` is no longer 0.
[`_ERRORMESSAGE$`](../../reference/entries/_errormessage-str.md) gives the error's message.

The label and its lines go after `SYSTEM`, so that the program never runs into them by itself.

## Tips

For a missing file alone, checking first with [`_FILEEXISTS`](../../reference/entries/_fileexists.md), as in
[Save a high score](save-high-score.md), is simpler. `ON ERROR` also catches errors no check foresees, such as a
file that exists but cannot be read.
<!-- src: language/file-io "File functions"; language/error-handling "Error handler" -->
