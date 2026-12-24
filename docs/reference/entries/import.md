# IMPORT

`IMPORT name` lets a file use the names a module exports, written with the module's name and a dot:
`Words.Tidy$`. It is a language extension of QB64Rust: a file uses it after the line `$EXTENSIONS:MODULES`.

## Syntax

```text
IMPORT name
IMPORT name AS alias
IMPORT name FROM "path"
IMPORT name, ... FROM module
```

## Behavior

`IMPORT Words` makes the names module `Words` exports usable in the file as `Words.` and the name. A procedure is
called this way, a `CONST` read, a `TYPE` or an `ENUM` named after `AS`, and a variable used in any place a
variable may stand. A `CONST` may also give a member's length in a `TYPE`, as in `s AS STRING * Words.N`. What follows the name is read as it is inside the module: `Shapes.Hue.Red` is a member of an
enum, `Display.size.w` a field of a record.
<!-- src: language/modules "The IMPORT statement"; language/modules "A module's names from another file"; verification\v84_c1_names_from_another_file -->

`IMPORT Words AS W` makes them usable as `W.` and the name only.
<!-- src: language/modules "The IMPORT statement"; verification\v84_c6_alias -->

`IMPORT Tidy, Pad FROM Words` makes each listed name usable without `Words.`, as well as with it. It fails when a
name is not exported, when the file defines the same name, or when another import brings in the same name.
<!-- src: language/modules "Names imported bare"; verification\v84_c2_bare_name -->

`IMPORT Words` with no file looks for `words.bas`, letter case ignored: first in the importing file's folder,
then in the folder of the project's settings file, then at the top of each folder of the project's
`[dependencies]`, then among the standard modules. Two dependencies that both hold it are an error.
`IMPORT Words FROM "lib/words.bas"` names the file, read from the importing file's folder; when no file is there and
`lib` is a dependency's name, from that dependency's folder. The file found starts with `MODULE Words`. A line has
at most one `FROM`.
<!-- src: language/modules "Finding the module's file"; language/modules "The IMPORT statement"; crates\driver\tests\it\dependencies.rs -->

`IMPORT` lines stand in the main file or in a module file, before every statement other than `MODULE`, `EXPORT`,
`IMPORT`, a comment or a metacommand. An import covers the file that writes it, and for the main file the files
it includes too. A test file of `qb64rust test` is a main file here.
<!-- src: language/modules "Where IMPORT stands" -->

In a file that imports `Words`, no name starts with `Words.`, and no `ENUM` and no variable or array of a `TYPE`
is named `Words`, since an enum's members and a record's fields follow a dot; with `AS W` the same holds for `W`. A plain variable such as
`words$`, a `CONST`, a procedure, a label and a `TYPE` may have the module's name.
<!-- src: language/modules "A module's name clashes only with a name that can stand before a dot" -->

## Errors

These are compile errors:

- No file found: "no file `words.bas` for the module `Words`: looked in `.`", with each folder searched.
  <!-- src: language/modules "Finding the module's file" -->
- A file that is no module: "`words.bas` is not a module: its first statement is not `MODULE Words`".
  <!-- src: language/modules "Finding the module's file" -->
- A module's name without its import: "`Words` is not imported in this file: add `IMPORT Words` at its top".
  <!-- src: language/modules "A module's names from another file" -->
- The module's name where the file imports it under an alias: "this file imports `Words` as `W`".
  <!-- src: language/modules "The IMPORT statement" -->
- The same module twice: "`words` is imported already, at line 2".
  <!-- src: language/modules "The IMPORT statement" -->
- Two `FROM`s on a line: "a line has one `FROM`: name the module's file on a line of its own, `IMPORT Words FROM
  "words.bas"`".
  <!-- src: language/modules "The IMPORT statement" -->
- A bare name another import brought in: "`Count` is imported from `Words` already".
  <!-- src: language/modules "Names imported bare" -->
- An import below another statement: "`IMPORT` lines stand at the top of the file, before its other statements".
  In an included file: "an included file cannot `IMPORT`: the main file can, and its imports cover the files it
  includes".
  <!-- src: language/modules "Where IMPORT stands" -->
- Modules that import each other: "`Player` imports `Enemy`, which imports `Player`: two modules cannot import each
  other", and the message says to move what they share into a module of its own.
  <!-- src: language/modules "No import cycle" -->
- A name that clashes with an import: "`Words` has the name of the module `Words`, which line 6 imports; rename
  this name".
  <!-- src: language/modules "A module's name clashes only with a name that can stand before a dot" -->
- A string after the name, `IMPORT PYTHON "pandas" AS pd`: "importing a library of another language is not
  supported".
  <!-- src: language/modules "An import of another kind is refused" -->

## Differences

From QB64pe: QB64pe has no modules, and rejects an `IMPORT` line (`DIVERGENCES-QB64PE.md` D-085). A file without
`$EXTENSIONS:MODULES` may still use `import` as a name, as in QB64pe.
<!-- src: D-085; verification\v84_a4_import_line; verification\v84_a5_variable_named_import -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:import_1 -->
```qb64
$EXTENSIONS:MODULES
IMPORT Words AS W
IMPORT Shout FROM Words

PRINT W.Tidy$("  hello  ")
PRINT Shout$("hello")
END
```

The file `words.bas`:

```qb64
$EXTENSIONS:MODULES
MODULE Words
EXPORT Tidy, Shout

FUNCTION Tidy$ (s AS STRING)
    Tidy$ = "[" + LTRIM$(RTRIM$(s)) + "]"
END FUNCTION

FUNCTION Shout$ (s AS STRING)
    Shout$ = UCASE$(s) + "!"
END FUNCTION
```

Not run: QB64pe rejects a file with a `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. What it shows is run in verification\v84_c2_bare_name and v84_c6_alias.
<!-- end generated -->

## See also

[`MODULE`](module.md), [`EXPORT`](export.md), [`$EXTENSIONS`](meta-extensions.md)
