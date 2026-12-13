# EXPORT

`EXPORT name, ...` names the names of a module that other files may use; every other name of the module stays
hidden. It is a language extension of QB64Rust: a module file uses it after the line `$EXTENSIONS:MODULES`.

## Syntax

```text
EXPORT name, ...
```

## Behavior

`EXPORT` lines stand below the `MODULE` line and before every statement other than `EXPORT`, `IMPORT`, a comment
or a metacommand. A module may have several, and each names one or more names, separated by commas.
<!-- src: language/modules "The EXPORT list" -->

A name is a SUB, a FUNCTION, a `CONST`, a `TYPE`, an `ENUM` or a `DIM SHARED` variable of the module's top level,
or a procedure of the module's `DECLARE LIBRARY` block. It is written without its type suffix: `EXPORT Tidy` for
`FUNCTION Tidy$`.
<!-- src: language/modules "The EXPORT list"; verification\v84_c1_names_from_another_file; verification\v84_e1_exported_c_function -->

A name the list does not name cannot be reached from another file, qualified or imported bare. Inside the module
it is used as any name is.
<!-- src: language/modules "What a module hides"; verification\v84_b3_hidden_used_inside -->

An exported variable is one variable for the whole program: another file reads it, sets it and passes it to a
SUB, which changes it. It does so from its top level and from its procedures. A member of an exported record
follows the variable's name, as in `Game.player.moves`.
<!-- src: language/modules "An exported variable"; verification\v84_c4_exported_variable -->

The types an export names are exported too: an exported procedure or variable names no `TYPE` or `ENUM` of the
module that is hidden, as a parameter's, a result's or its own type, and an exported `TYPE` has no member of such
a type.
<!-- src: language/modules "An export's types are exported too" -->

## Errors

These are compile errors:

- A name the module does not define: "the module `Words` defines no `Trim` to export". A variable of a procedure
  is not one of the module's names.
  <!-- src: language/modules "The EXPORT list" -->
- A name named twice: "`Tidy` is exported already".
  <!-- src: language/modules "The EXPORT list" -->
- A list below another statement: "the `EXPORT` list stands at the top of the module, below its `MODULE` line and
  before its other statements".
  <!-- src: language/modules "The EXPORT list" -->
- A variable declared without `SHARED`: "an exported variable is declared `DIM SHARED` at the module's top level,
  and `total` is not".
  <!-- src: language/modules "The EXPORT list" -->
- A hidden type in an export: "`Rec` must be exported because `Show` is".
  <!-- src: language/modules "An export's types are exported too" -->
- A hidden name used from another file: "`Words` does not export `Strip`".
  <!-- src: language/modules "What a module hides" -->

## Differences

From QB64pe: QB64pe has no modules, and rejects an `EXPORT` line (`DIVERGENCES-QB64PE.md` D-085).
<!-- src: D-085; verification\v84_a3_export_line -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:export_1 -->
```qb64
$EXTENSIONS:MODULES
IMPORT Shapes

DIM p AS Shapes.Pt
p.x = Shapes.Sides
Shapes.origin.x = 7
PRINT p.x; Shapes.origin.x
END
```

The file `shapes.bas`:

```qb64
$EXTENSIONS:MODULES
MODULE Shapes
EXPORT Sides, Pt
EXPORT origin

CONST Sides = 4

TYPE Pt
    x AS LONG
    y AS LONG
END TYPE

DIM SHARED origin AS Pt
```

Not run: QB64pe rejects a file with a `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. What it shows is run in verification\v84_c1_names_from_another_file and v84_c4_exported_variable.
<!-- end generated -->

## See also

[`MODULE`](module.md), [`IMPORT`](import.md), [`$EXTENSIONS`](meta-extensions.md), [`DIM`](dim.md), [`TYPE`](type.md), [`ENUM`](enum.md)
