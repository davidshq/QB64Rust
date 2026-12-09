# Modules

A module is a file that keeps its own names. It offers the names its `EXPORT` list names, and hides the rest, so
a library of procedures can have helpers no other file sees, and two libraries can each have a `Tidy`. A program
uses a module with `IMPORT`. Modules are a language extension: a file uses them after `$EXTENSIONS:MODULES`.

The pages of this area: [MODULE](../entries/module.md), [EXPORT](../entries/export.md),
[IMPORT](../entries/import.md), [$EXTENSIONS](../entries/meta-extensions.md).

## A module and a program

A module file starts with `MODULE` and its name, then its `EXPORT` lines. Another file imports it, and calls its
exported names with the module's name and a dot. The module below hides `Strip$`, which only its own `Tidy$` calls.
<!-- src: language/modules "The MODULE statement"; language/modules "The EXPORT list"; language/modules "What a module hides"; verification\v84_b3_hidden_used_inside -->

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

## What can be exported

A SUB, a FUNCTION, a `CONST`, a `TYPE`, an `ENUM`, a `DIM SHARED` variable of the module's top level, and a
procedure of its `DECLARE LIBRARY` block. A type that an export names is exported too. An exported variable is one
variable for the whole program, which another file reads, sets and passes to a SUB.
<!-- src: language/modules "The EXPORT list"; language/modules "An export's types are exported too"; language/modules "An exported variable"; language/modules "A C library in a module" -->

With the language extension `COLLECTIONS`, an exported FUNCTION may return a list or a map, and an exported
variable may be one: `Words.seen.Add "x"` changes it. A `TYPE` or an `ENUM` that a list's or map's type names, at
any depth, as `Rec` in `LIST OF Rec`, is exported too.
<!-- src: language/modules "An export's list or map type"; verification\v85_f3_module_collections; tests\frontend\module_coll_hidden_errors.bas -->

## Ways to import

`IMPORT Words` gives the names as `Words.Tidy$`; `IMPORT Words AS W` as `W.Tidy$` only; `IMPORT Tidy FROM Words`
also as plain `Tidy$`. Without `FROM "path"`, the file `words.bas` is looked for beside the importing file, then
beside the project's settings file. Imports stand at the top of the main file or of a module file, and the main
file's imports cover the files it includes.
<!-- src: language/modules "The IMPORT statement"; language/modules "Names imported bare"; language/modules "Finding the module's file"; language/modules "Where IMPORT stands" -->

No other name of an importing file starts with the module's name and a dot, no record or enum there has the
module's name, and modules do not import each other in a cycle.
<!-- src: language/modules "A module's name clashes only with a name that can stand before a dot"; language/modules "No import cycle" -->

## Inside a module

A module sees its own names, its imports' and the built-ins, never the main program's. It compiles as under
`OPTION _EXPLICIT`, starts with the default types and `OPTION BASE 0`, and has its own `$EXTENSIONS` lines. Its
top-level variables follow the main module's rule: a `DIM SHARED` variable is seen by every procedure of the
module, a plain `DIM` one only through `SHARED`.
<!-- src: language/modules "A module sees only its own names"; language/modules "Variables are declared in a module"; language/modules "A module starts with the defaults"; language/modules "A module's switch is its own"; language/modules "A module's own variables" -->

## What runs first

The statements of each module's top level run once, before the main program's first statement: a module's own
imports first, in the order of its `IMPORT` lines. A module's top level is the place to set up its variables.
<!-- src: language/modules "A module's statements run before the main program"; verification\v84_d1_run_order; verification\v84_d3_module_variables -->

## What a module file does not hold yet

These are errors that say "modules do not support … yet":
<!-- src: language/modules "What a module file does not hold yet" -->

- `$INCLUDE`;
  <!-- src: language/modules "What a module file does not hold yet" -->
- at the top level: a label, a line number, `GOTO`, `GOSUB`, `RETURN`, `ON … GOTO`, `ON … GOSUB`, `END`, `SYSTEM`
  and `STOP`. Inside a module's procedures, labels and jumps work as anywhere;
  <!-- src: language/modules "What a module file does not hold yet"; verification\v84_d5_label_in_procedure -->
- anywhere: `ON ERROR`, `RESUME`, `DATA`, `READ`, `RESTORE`, `COMMON` and `CHAIN`;
  <!-- src: language/modules "What a module file does not hold yet" -->
- the metacommands that set something for the whole program: `$CONSOLE`, `$SCREENHIDE`, `$SCREENSHOW`, `$RESIZE`,
  `$EXEICON`, `$VERSIONINFO`, `$COLOR`, `$CHECKING`, `$EMBED`, `$ASSERTS`, `$DEBUG`, `$UNSTABLE`,
  `$ERRORLOCATION` and `$USELIBRARY`. The main file sets these.
  <!-- src: language/modules "What a module file does not hold yet" -->
