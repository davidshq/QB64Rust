# $VERSIONINFO

`$VERSIONINFO:key=value` sets one field of the executable's version resource, such as `CompanyName` or `FileVersion#`.

## Syntax

```text
$VERSIONINFO:key=value
```

## Behavior

The key stands between the line's first `:` and the first `=` after it, blanks trimmed, in any letter case. The value
is the rest of the line, trimmed, each `"` read as `'`, and one pair of enclosing `'` removed.
<!-- src: language/console-and-window "$VERSIONINFO"; verification\v40_d_forms -->

The last line of a key counts. A line in a `$IF` branch not taken does not count.
<!-- src: language/console-and-window "$VERSIONINFO"; verification\v40_e_repeat -->

The text keys are `CompanyName`, `FileDescription`, `FileVersion`, `InternalName`, `LegalCopyright`,
`LegalTrademarks`, `OriginalFilename`, `ProductName`, `ProductVersion`, `Comments` and `Web`. The number keys are
`FILEVERSION#` and `PRODUCTVERSION#`, each four numbers from 0 to 65535 separated by commas, as
`FILEVERSION#=1,2,0,7`: major, minor, revision and build. While `FileVersion` or `ProductVersion` is not set, it
takes the numbers of its number key as text.
<!-- src: read: crates\sema\src\lib.rs:2541-2571; crates\sema\src\check\mod.rs:658-694; crates\sema\src\check\mod.rs:2331-2369; verification\v40_b_numeric_only; verification\v40_c_order -->

`CompanyName`, `ProductName` and `FileDescription` also go into the executable's manifest, which asks Windows for
version 6 of its common controls.
<!-- src: read: crates\driver\src\build.rs:337-369 -->

## Errors

These are compile errors:

- A line with no `key=value`, as `$VERSIONINFO:CompanyName`: "expected `$VERSIONINFO:key=value`".
  <!-- src: tests\frontend\versioninfo_errors -->
- A key not in the lists above, as `Author`: "invalid `$VERSIONINFO` key; use FILEVERSION#, …".
  <!-- src: tests\frontend\versioninfo_errors -->
- A number key that is not four numbers separated by commas, with no blanks: "expected
  `$VERSIONINFO:FILEVERSION#=#,#,#,#` (four comma-separated numbers: major, minor, revision and build)". So is a
  part that is empty, above 65535, or `08` and `09`, which the resource compiler reads as octal.
  <!-- src: tests\frontend\versioninfo_errors -->
- A `<` or `&` in one of the three fields of the manifest, as `CompanyName='A & B'`: Windows would not start the
  program.
  <!-- src: tests\frontend\versioninfo_errors -->

## Differences

On Linux the program compiles and runs, but the executable carries no version information. libqb's `Makefile`
links it into the executable only on Windows. QB64pe's Linux build does the same.
<!-- src: read: libqb\Makefile:384-388 -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

<!-- probe: $VERSIONINFO:Comments=reference -->

## See also

[`$EXEICON`](meta-exeicon.md).
