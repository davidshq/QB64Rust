# CHAIN

`CHAIN name$` ends the program and runs another one in its place.

## Syntax

<!-- begin generated: syntax -->
```text
CHAIN moduleName$
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Behavior

The name is that of the other program's executable, with or without `.exe`. Text after a space is its command line.
The executable is looked for in the folder the name gives, or in the current folder without one, and then in the
folder of the running program. The program chained to starts in the current folder, or in the one the name gives.
<!-- src: language/builtin-statements "CHAIN"; verification\v106_a1_chain_common; read: libqb\internal\c\qbx.cpp:571-876 -->

The variables and arrays listed in [`COMMON`](common.md) pass to the program chained to.
<!-- src: language/builtin-statements "CHAIN"; verification\v106_a1_chain_common -->

The program must be compiled already. When there is no executable, only QB64pe itself, as `qb64pe.exe` in the folder of
the running program, would compile the `.bas`. Without it, `CHAIN` raises error 53, "File not found".
<!-- src: tests\corpus\runtime_comparison\238_chain; read: libqb\internal\c\qbx.cpp:571-876 -->

## Errors

- `CHAIN` with no name, a number or two arguments is a compile error.
  <!-- src: language/builtin-statements "CHAIN"; verification\v30_x95_chain_alone; verification\v30_x96_chain_number; verification\v30_x97_chain_two_arguments -->

## Differences

On Linux `CHAIN` does nothing: the program goes on at the next statement, with no error, even when the file is
not there. QB64pe's Linux build does the same.
<!-- src: verification\v82_a1_windows_words_console; read: libqb\internal\c\qbx.cpp:571-876 -->

## Availability

<!-- begin generated: availability -->
Supported. All 7 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

<!-- probe: IF 0 THEN CHAIN "other.exe" -->

## See also

[`RUN`](run.md), [`COMMON`](common.md), [`SHELL`](shell.md).
