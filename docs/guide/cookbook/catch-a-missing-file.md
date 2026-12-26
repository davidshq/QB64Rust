# Carry on when a file is missing

The program tries to read a settings file that is not there, catches the error, and goes on with its default
settings.

<!-- begin generated: recipe:catch-a-missing-file -->
```qb64
$EXTENSIONS:TRYCATCH
DIM volume AS INTEGER

volume = 50 ' the setting used when there is no settings file

TRY
    OPEN "settings.txt" FOR INPUT AS #1
    INPUT #1, volume
CATCH
    PRINT "Could not read settings.txt: "; _ERRORMESSAGE$
    PRINT "Using the defaults."
END TRY
CLOSE
PRINT "Volume:"; volume
SYSTEM
```

Output:

```text
Could not read settings.txt: File not found
Using the defaults.
Volume: 50 
```
<!-- end generated -->

## How it works

Without help, opening a file that does not exist stops the program with error 53, "File not found". Between
[`TRY`](../../reference/entries/try.md) and [`CATCH`](../../reference/entries/catch.md) stand the lines that may fail.
When one does, the rest of them is skipped, and the lines between `CATCH` and `END TRY` run. When none fails, those
lines are skipped. Either way the program goes on after `END TRY`.

The `OPEN` failed, so `INPUT` never ran, and `volume` still holds 50.
[`_ERRORMESSAGE$`](../../reference/entries/_errormessage-str.md) gives the error's message, and
[`ERR`](../../reference/entries/err.md) its number.

[`CLOSE`](../../reference/entries/close.md) stands after `END TRY`. The file is then closed also when the `OPEN` works and
the `INPUT` fails.

`TRY` is an extension of QB64Rust. A project in the edition `next`, as a new one is, does not need the first line.

## Tips

For a missing file alone, checking first with [`_FILEEXISTS`](../../reference/entries/_fileexists.md), as in
[Save a high score](save-high-score.md), is simpler. `TRY` also takes errors no check foresees, such as a
file that exists but cannot be read.
<!-- src: language/file-io "File functions"; crates\driver\tests\it\tries.rs -->

A mistake in the program, such as an index outside an array, still stops it: `CATCH` takes the errors of files and
devices, and the ones you raise yourself.
<!-- src: crates\driver\tests\it\tries.rs -->

## An error, or a returned value?

A FUNCTION of your own can tell its caller about trouble in two ways: with [`ERROR`](../../reference/entries/error.md),
or with a value it returns.

- **Return a value** when the caller expects both answers and has something to do for each. Give the FUNCTION two
  results, the first of which says whether it worked:

  ```text
  ok, text = ReadAll("notes.txt")
  IF ok THEN PRINT text ELSE PRINT "No notes yet."

  FUNCTION ReadAll (f AS STRING) RETURNS (ok AS LONG, text AS STRING)
      TRY
          text = _READFILE$(f)
          ok = -1
      CATCH
      END TRY
  END FUNCTION
  ```

- **Raise an error** when most callers could only stop or pass it on: `ERROR 100, "The level has no door"`. A caller that
  can go on puts the call in a `TRY` block. The others need no line for it, and the program stops with your message.

A returned value is easy to forget: nothing makes the caller look at `ok`. An error is not, since it stops the program
until something takes it.
<!-- src: crates\driver\tests\it\tries.rs; verification\v105_d1_error_message -->
