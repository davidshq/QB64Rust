# MODULE

`MODULE name` makes a file a module: a file that keeps its own names, offers the ones its `EXPORT` list names to
the files that `IMPORT` it, and hides the rest. It is a language extension of QB64Rust: a file uses it after the
line `$EXTENSIONS:MODULES`.

## Syntax

```text
$EXTENSIONS:MODULES
MODULE name
EXPORT name, ...
IMPORT name
```

## Behavior

`MODULE name` is the file's first statement and covers the whole file: there is no `END MODULE`, and a file holds
one. The name is a plain name, with no dot and no type suffix. With `$EXTENSIONS:_MODULES` the word is `_MODULE`.
<!-- src: language/modules "The MODULE statement"; verification\v84_b1_module_program -->

A module file is not built on its own: a program imports it, and that program is built.
<!-- src: language/modules "A module file is not a program" -->

A module's names are its own. The main program's procedures, constants, types, enums and variables, `DIM SHARED`
ones too, are not visible in it; it sees its own names, those of the modules it imports, and the built-ins.
<!-- src: language/modules "A module sees only its own names" -->

A module compiles as under `OPTION _EXPLICIT`: every variable is declared before it is used. It starts with the
default type `SINGLE` for every letter and with `OPTION BASE 0`, whatever the importing file holds, and its own
`DEFINT`-family and `OPTION BASE` statements cover the module only.
<!-- src: language/modules "Variables are declared in a module"; language/modules "A module starts with the defaults"; verification\v84_d4_module_defaults -->

A variable of the module's top level lives as long as the program. The module's procedures see it as procedures
see a variable of the main module: a `DIM SHARED` variable in every procedure, a plain `DIM` variable only in a
procedure that names it in its own `SHARED` statement.
<!-- src: language/modules "A module's own variables"; verification\v84_d3_module_variables -->

The statements of a module's top level run once, before the main program's first statement. The modules it
imports run before it, in the order of its `IMPORT` lines, and a module that several files import runs once.
<!-- src: language/modules "A module's statements run before the main program"; verification\v84_d1_run_order -->

A module may hold a `DECLARE LIBRARY` block. Its procedures are names of the module, hidden unless `EXPORT` names
them, and a path in the block is read from the module file's folder. The C function called is the one the main
program would call.
<!-- src: language/modules "A C library in a module"; verification\v84_e1_exported_c_function; verification\v84_e3_c_function_used_inside -->

A module has its own extensions, from its own `$EXTENSIONS` lines and its project's default; the importing file's
lines do not reach it.
<!-- src: language/modules "A module's switch is its own" -->

## Errors

These are compile errors:

- `MODULE` below another statement: "`MODULE` must be the file's first statement".
  <!-- src: language/modules "The MODULE statement" -->
- A second `MODULE` line: "a file is one module: it has a `MODULE` line already, at line 4".
  <!-- src: language/modules "The MODULE statement" -->
- A dotted name: "a module's name has no dot".
  <!-- src: language/modules "The MODULE statement" -->
- A module file built as the main file: "`words.bas` is a module, not a program: a program `IMPORT`s it, and
  that program is built".
  <!-- src: language/modules "A module file is not a program" -->
- A plain `DIM` variable of the top level used in a procedure without `SHARED`: "`count` is declared at the top
  of the module without `SHARED` (line 4): name it in a `SHARED` statement of this procedure, or declare it with
  `DIM SHARED`".
  <!-- src: language/modules "A module's own variables" -->
- What a module file does not hold yet: "modules do not support `GOTO` at the top level yet", and the same for
  each item of the list in the chapter [Modules](../chapters/modules.md).
  <!-- src: language/modules "What a module file does not hold yet" -->
- `MODULE` in a file with the extension off: "`MODULE` is a language extension of QB64Rust, which this file does
  not turn on: add the line `$EXTENSIONS:MODULES` before its first statement".
  <!-- src: language/modules "MODULE, EXPORT and IMPORT where they are no words" -->

## Differences

From QB64pe: QB64pe has no modules, and rejects the line `$EXTENSIONS:MODULES` (`DIVERGENCES-QB64PE.md` D-085).
<!-- src: D-085; verification\v84_a2_module_line -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:module_1 -->
```qb64
$EXTENSIONS:MODULES
IMPORT Words

PRINT Words.Tidy$("  hello  ")
PRINT Words.Used&
END
```

The file `words.bas`:

```qb64
$EXTENSIONS:MODULES
MODULE Words
EXPORT Tidy, Used

DIM SHARED calls AS LONG

FUNCTION Tidy$ (s AS STRING)
    calls = calls + 1
    Tidy$ = "[" + Strip$(s) + "]"
END FUNCTION

FUNCTION Used&
    Used& = calls
END FUNCTION

' Not exported: only the module's own procedures call it.
FUNCTION Strip$ (s AS STRING)
    Strip$ = LTRIM$(RTRIM$(s))
END FUNCTION
```

Not run: QB64pe rejects a file with a `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. What it shows is run in verification\v84_b3_hidden_used_inside and v84_c4_exported_variable.
<!-- end generated -->

## See also

[`EXPORT`](export.md), [`IMPORT`](import.md), [`$EXTENSIONS`](meta-extensions.md), `OPTION _EXPLICIT`, [`SHARED`](shared.md), [`DECLARE LIBRARY`](declare-library.md)
