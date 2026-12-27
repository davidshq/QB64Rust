# language/modules Specification

## Purpose
Modules: a file that starts with `MODULE name` keeps its own names, offers the ones its `EXPORT` list names,
and hides the rest. Another file uses it with `IMPORT`. It is a language extension (spec
`compiler/extensions`), accepted only in a file that turns `MODULES` on.

## Requirements

### Requirement: The MODULE statement
In a file with the feature `MODULES` on, `MODULE name` SHALL make the file a module of that name. It SHALL be
the file's first statement, and it SHALL cover the whole file: there is no `END MODULE`. A file SHALL hold at
most one. The name SHALL be a plain name with no dot and no type suffix. With the underscore spelling (spec
`compiler/extensions`) the word SHALL be `_MODULE`.

#### Scenario: A module and a program
- **WHEN** `words.bas` holds `$EXTENSIONS:MODULES`, `MODULE Words`, `EXPORT Hello` and
  `SUB Hello: PRINT "hi": END SUB`, and `main.bas` beside it holds `$EXTENSIONS:MODULES`, `IMPORT Words` and
  `Words.Hello`
- **THEN** `main.bas` builds and prints `hi`

#### Scenario: Not the first statement
- **WHEN** a module file holds `PRINT 1` above its `MODULE` line
- **THEN** the compile fails at the `MODULE` line with an error that says it must be the file's first
  statement

#### Scenario: Two MODULE lines
- **WHEN** a file holds `MODULE Words` and later `MODULE Lists`
- **THEN** the compile fails at the second line with an error that says a file is one module

#### Scenario: A dotted name
- **WHEN** a file holds `MODULE Text.Utf8`
- **THEN** the compile fails at that line with an error that says a module's name has no dot

### Requirement: A module file is not a program
Building a module file as the main file SHALL fail with an error at its `MODULE` line that says the file is
a module and that a program imports it.

#### Scenario: Building the module
- **WHEN** `qb64rust words.bas` is run on a module file
- **THEN** the build fails with that error, and no executable is written

### Requirement: The EXPORT list
`EXPORT` SHALL name one or more of the module's names, separated by commas. Its lines SHALL stand after the
`MODULE` line and before any statement other than `EXPORT`, `IMPORT`, a comment or a metacommand. A name
SHALL be a SUB, a FUNCTION, a `CONST`, a `TYPE`, an `ENUM` or a `DIM SHARED` variable of the module's top
level, defined in the module, or a procedure of a `DECLARE LIBRARY` block of the module. A name is written
without its type suffix.

#### Scenario: Several lines
- **WHEN** a module holds `EXPORT Tidy` and `EXPORT Pad, Rec` on two lines below its `MODULE` line
- **THEN** `Tidy`, `Pad` and `Rec` are exported

#### Scenario: A name the module does not define
- **WHEN** a module holds `EXPORT Trim` and defines no `Trim`
- **THEN** the compile fails at `Trim` in the `EXPORT` line with an error that says the module defines no
  such name

#### Scenario: A name exported twice
- **WHEN** a module holds `EXPORT Tidy, Tidy`
- **THEN** the compile fails at the second `Tidy` with an error that says it is exported already

#### Scenario: Below a statement
- **WHEN** a module holds `DIM n AS LONG` and then `EXPORT n`
- **THEN** the compile fails at the `EXPORT` line with an error that says the list stands at the top of the
  module

#### Scenario: A variable that is not shared
- **WHEN** a module holds `EXPORT total` and `DIM total AS LONG` at its top level
- **THEN** the compile fails at `total` in the `EXPORT` line with an error that says an exported variable is
  declared `DIM SHARED`

#### Scenario: A variable of a procedure
- **WHEN** a module's `SUB Count` holds `DIM total AS LONG`, and the module holds `EXPORT total` with no
  `total` at its top level
- **THEN** the compile fails at `total` in the `EXPORT` line with an error that says the module defines no
  such name

### Requirement: What a module hides
A name of a module that its `EXPORT` list does not name SHALL NOT be reachable from another file. Using it
there, qualified or by a bare import, SHALL be an error that says the module does not export it. Inside the
module the name SHALL be used as any name is.

#### Scenario: A hidden FUNCTION
- **WHEN** module `Words` defines `FUNCTION Strip$` and does not export it, and a program holds
  `PRINT Words.Strip$("a")`
- **THEN** the compile fails at `Words.Strip$` with an error that says `Words` does not export `Strip`

#### Scenario: Used inside its module
- **WHEN** module `Words` exports `Tidy$`, whose body calls the hidden `Strip$`
- **THEN** a program's `PRINT Words.Tidy$("  a  ")` prints `a`

#### Scenario: A hidden variable
- **WHEN** module `Words` holds `DIM spaces AS STRING` at its top level and does not export it, and a program
  holds `Words.spaces = ""`
- **THEN** the compile fails at `Words.spaces` with an error that says `Words` does not export `spaces`

### Requirement: An export's types are exported too
An exported SUB, FUNCTION or variable SHALL NOT name, as a parameter's, a result's or its own type, a `TYPE`
or an `ENUM` of the module that is not exported. An exported `TYPE` SHALL NOT have a member of such a type.

#### Scenario: A hidden type in an exported SUB
- **WHEN** module `Words` exports `SUB Show (r AS Rec)` and does not export `Rec`
- **THEN** the compile fails at `Rec` in the SUB's header with an error that says `Rec` must be exported
  because `Show` is

### Requirement: A parameter or result of an imported module's type
A SUB or FUNCTION of a module, exported or not, SHALL be able to take a parameter, and a FUNCTION to give a
result, of a `TYPE` that a module it imports exports: named after that module (`Geom.Pt`) or brought in
bare (`Pt`). The type SHALL count as defined above the procedure, and the module SHALL NOT have to export it,
since the module it comes from does.

#### Scenario: A parameter and a result of an imported type
- **WHEN** module `Geom` exports `TYPE Pt`, module `Shapes` imports `Geom` and exports `SUB Show (p AS Geom.Pt)`
  and `FUNCTION Make (x AS LONG) RETURNS Geom.Pt`, and a program imports both and holds `DIM p AS Geom.Pt`,
  `p = Shapes.Make(5)` and `Shapes.Show p`
- **THEN** it compiles, and `Show` prints the `x` that `Make` set

#### Scenario: A type brought in bare
- **WHEN** module `Shapes` also holds `IMPORT Pt FROM Geom` and exports `SUB ShowBare (p AS Pt)`
- **THEN** it compiles, and `Shapes` does not export `Pt`

### Requirement: An export's list or map type
The rule of "An export's types are exported too" SHALL cover the item type and the key type of a list or
a map, at any depth: an exported SUB, FUNCTION, variable or `TYPE` SHALL NOT name a list or map of a `TYPE`
or an `ENUM` that the module hides. An exported FUNCTION SHALL be able to return a list or a map, and an
exported variable SHALL be able to be one.

#### Scenario: An exported FUNCTION returns a list
- **WHEN** module `Words` has `COLLECTIONS` on and exports
  `FUNCTION Split (s AS STRING, sep AS STRING) RETURNS LIST OF STRING`, and a program with `COLLECTIONS` on holds
  `parts = Words.Split("a,b", ",")` and `PRINT parts.Count`
- **THEN** the program compiles and prints ` 2`

#### Scenario: A list of a hidden type
- **WHEN** module `Words` exports `FUNCTION All AS LIST OF Rec` and does not export `Rec`
- **THEN** the compile fails at `Rec` in the FUNCTION's header with an error that says `Rec` must be
  exported because `All` is

#### Scenario: An exported list variable
- **WHEN** module `Words` exports `DIM SHARED seen AS LIST OF STRING`, and a program holds
  `Words.seen.Add "x"` and `PRINT Words.seen.Count`
- **THEN** it prints ` 1`

### Requirement: The IMPORT statement
`IMPORT name` SHALL make a module's exported names available in the file that writes it. `IMPORT name AS
alias` SHALL make them available under the alias only. `IMPORT name FROM "path"` SHALL name the module's
file. `IMPORT a, b FROM name` SHALL bring exported names in bare. A line SHALL have at most one `FROM`.

#### Scenario: An alias
- **WHEN** a program holds `IMPORT Words AS W` and `PRINT W.Tidy$("  a  ")`
- **THEN** it prints `a`

#### Scenario: The module's name beside an alias
- **WHEN** a program holds `IMPORT Words AS W` and `PRINT Words.Tidy$("a")`
- **THEN** the compile fails at `Words.Tidy$`: the file imported the module as `W`

#### Scenario: A file and bare names on one line
- **WHEN** a program holds `IMPORT Tidy FROM Words FROM "lib/words.bas"`
- **THEN** the compile fails at the second `FROM` with an error that says a line has one `FROM`, and that
  the module's file is named on a line of its own

#### Scenario: The same module twice
- **WHEN** a program holds `IMPORT Words` on two lines
- **THEN** the compile fails at the second line with an error that says `Words` is imported already

### Requirement: Where IMPORT stands
`IMPORT` lines SHALL stand in the main file or in a module file, before any statement other than `MODULE`,
`EXPORT`, `IMPORT`, a comment or a metacommand. An `IMPORT` in a file that `$INCLUDE` brings in SHALL be an
error. An `IMPORT` covers the file that writes it, and for the main file also the files it includes.

#### Scenario: Below a statement
- **WHEN** a program holds `PRINT 1` and then `IMPORT Words`
- **THEN** the compile fails at the `IMPORT` line with an error that says imports stand at the top of the
  file

#### Scenario: In an included file
- **WHEN** a program includes `lib.bi`, which holds `$EXTENSIONS:MODULES` and `IMPORT Words`
- **THEN** the compile fails at that line with an error that says an included file cannot import, and that
  the main file can

#### Scenario: Used from an included file
- **WHEN** `main.bas` holds `IMPORT Words` and includes `lib.bm`, whose `SUB Show` calls `Words.Tidy$`, and
  `lib.bm` turns `MODULES` on
- **THEN** the program builds

### Requirement: Finding the module's file
`IMPORT Words` with no file named SHALL look for a file named `words.bas`, letter case ignored, first in the
importing file's folder, then in the folder of the project's settings file, then at the top of each of the
project's dependencies' folders (spec `compiler/dependencies`), then among the standard modules. Two dependencies
that both hold the file SHALL be an error. A path after `FROM` SHALL be read from the importing file's folder;
when no file is there and its first part names a dependency, the rest SHALL be read from that dependency's folder.
The file found SHALL start with `MODULE` and the imported name, letter case ignored.

#### Scenario: Beside the importing file
- **WHEN** `main.bas` holds `IMPORT Words`, and `Words.BAS` stands beside it
- **THEN** the program imports that file

#### Scenario: In the project's folder
- **WHEN** `src\main.bas` holds `IMPORT Words`, no `words.bas` stands in `src\`, and the project's
  `qb64rust.toml` has a `words.bas` beside it
- **THEN** the program imports the project's file

#### Scenario: In a dependency
- **WHEN** `main.bas` holds `IMPORT Words`, neither its folder nor the project's holds `words.bas`, and the
  project's dependency `wordlib` holds `words.bas` at the top of its folder
- **THEN** the program imports the dependency's file

#### Scenario: Two dependencies hold the module
- **WHEN** `main.bas` holds `IMPORT Words`, and both dependencies `a` and `b` hold `words.bas` at the top of
  their folders
- **THEN** the compile fails at the `IMPORT` line with an error that names both files

#### Scenario: A named file in a dependency
- **WHEN** `main.bas` holds `IMPORT Words FROM "wordlib/src/words.bas"`, no `wordlib` folder stands beside
  `main.bas`, and the project names the dependency `wordlib`
- **THEN** the program imports `src\words.bas` of the dependency

#### Scenario: A named file
- **WHEN** `main.bas` holds `IMPORT Words FROM "lib/words.bas"`
- **THEN** the program imports `lib\words.bas` from `main.bas`'s folder

#### Scenario: Not found
- **WHEN** `main.bas` holds `IMPORT Words` and no folder searched has the file
- **THEN** the compile fails at the `IMPORT` line with an error that names `words.bas` and each folder
  searched, and says that `Words` is no standard module

#### Scenario: Another module's name
- **WHEN** `main.bas` holds `IMPORT Words FROM "text.bas"`, and `text.bas` starts with `MODULE Text`
- **THEN** the compile fails at the `IMPORT` line with an error that says the file is module `Text`

#### Scenario: Not a module
- **WHEN** `main.bas` holds `IMPORT Words`, and `words.bas` has no `MODULE` line
- **THEN** the compile fails at the `IMPORT` line with an error that says `words.bas` is not a module

#### Scenario: Two files that match
- **WHEN** on a file system that tells letter case apart, `words.bas` and `Words.bas` both stand beside
  `main.bas`, which holds `IMPORT Words`
- **THEN** the compile fails at the `IMPORT` line with an error that names both files

#### Scenario: A standard module
- **WHEN** `main.bas` holds `IMPORT Text`, and no `text.bas` stands beside it or in the project's folder
- **THEN** the program imports the standard module `Text`

#### Scenario: The project's own file wins
- **WHEN** `main.bas` holds `IMPORT Text`, and a `text.bas` that starts with `MODULE Text` stands beside it
- **THEN** the program imports that file, not the standard module

#### Scenario: A newer standard module from a dependency
- **WHEN** `main.bas` holds `IMPORT Text`, and the project's dependency `text` holds `text.bas`, which starts
  with `MODULE Text`, at the top of its folder
- **THEN** the program imports the dependency's file, not the standard module

### Requirement: A module's names from another file
In a file that imports module `Words`, `Words.` and an exported name SHALL name it: a procedure in a call, a
`CONST` in an expression, a `TYPE` or an `ENUM` after `AS`, and a variable in any place a variable may stand.
The part after the exported name SHALL be read as it would be inside the module: a member of an enum or a
field of a record.

#### Scenario: A constant, a type and an enum
- **WHEN** module `Shapes` exports `CONST Sides = 4`, `TYPE Pt` with a member `x AS LONG`, and `ENUM Hue` with
  a member `Red`, and a program holds `DIM p AS Shapes.Pt`, `p.x = Shapes.Sides`,
  `DIM c AS Shapes.Hue: c = Shapes.Hue.Red` and `PRINT p.x; ENUMNAME$(c)`, with `ENUM` on in both files
- **THEN** the program prints ` 4 Red`

#### Scenario: A constant as a member's length
- **WHEN** module `Words` exports `CONST N = 4`, and a program's `TYPE` has a member `s AS STRING * Words.N`
- **THEN** the member is 4 bytes long, as with a `CONST` of the program above the block

#### Scenario: A field of an exported record variable
- **WHEN** module `Display` exports `DIM SHARED size AS Pt`, where `Pt` is an exported `TYPE` with a member `w AS
  LONG`, and a program holds `Display.size.w = 80` and `PRINT Display.size.w`
- **THEN** the program prints ` 80`

#### Scenario: Not imported
- **WHEN** a program holds `PRINT Words.Tidy$("a")` with no `IMPORT Words`, in a file with `MODULES` on
- **THEN** the compile fails at `Words.Tidy$` with an error that says `Words` is not imported

#### Scenario: Name length
- **WHEN** module `Words` exports a FUNCTION whose name has 40 characters, and a program calls it as
  `Words.` and that name
- **THEN** the program builds: the limit of 40 characters is per part of the name

### Requirement: Names imported bare
`IMPORT a, b FROM Words` SHALL make each listed name usable without `Words.` in the file that writes it, as
well as with it. The line SHALL fail when a name is not exported, when the file defines the same name, or
when another import brings in the same name.

#### Scenario: A bare FUNCTION
- **WHEN** a program holds `IMPORT Tidy FROM Words` and `PRINT Tidy$("  a  ")`
- **THEN** it prints `a`

#### Scenario: The program's own name
- **WHEN** a program holds `IMPORT Tidy FROM Words` and defines its own `FUNCTION Tidy$`
- **THEN** the compile fails at `Tidy` in the `IMPORT` line with an error that names the program's
  `FUNCTION Tidy$` and its line

#### Scenario: Two modules with one name
- **WHEN** a program holds `IMPORT Count FROM Words` and `IMPORT Count FROM Lists`
- **THEN** the compile fails at the second `Count` with an error that says `Count` is imported from `Words`
  already

#### Scenario: A bare name of a module not imported whole
- **WHEN** a program holds `IMPORT Tidy FROM Words` and no other import of `Words`, and calls `Words.Pad$`
- **THEN** the program builds: the line imports the module, and `Pad` is reached qualified

### Requirement: An exported variable
An exported variable SHALL be one variable for the whole program. Another file SHALL read it, set it, and
pass it to a SUB, which then changes it, as a variable of its own. It SHALL do so from its top level and from
its procedures, and a module that imports the module SHALL do the same. A member of an exported variable of a
`TYPE` SHALL be written after the variable's qualified name.

#### Scenario: Set from the program
- **WHEN** module `Game` exports `DIM SHARED score AS LONG` and a SUB `Show` that prints `score`, and a program holds
  `Game.score = 5` and `Game.Show`
- **THEN** the program prints ` 5`

#### Scenario: Passed to a SUB
- **WHEN** a program holds `SUB Bump (n AS LONG): n = n + 1: END SUB` and calls `Bump Game.score` after
  `Game.score = 5`, then `PRINT Game.score`
- **THEN** it prints ` 6`

#### Scenario: Read in a procedure
- **WHEN** module `Game` exports `DIM SHARED score AS INTEGER`, and a SUB of the program and a SUB of module
  `Board`, which imports `Game`, each print `Game.score`, under `OPTION _EXPLICIT`
- **THEN** the program compiles, and each prints the value the program set

#### Scenario: A member of an exported record
- **WHEN** module `Game` exports `TYPE Rec` with a member `moves` and `DIM SHARED player AS Rec`, and a program
  holds `Game.player.moves = 6` and `PRINT Game.player.moves`
- **THEN** the program prints ` 6`

### Requirement: A module's own variables
A variable declared at a module's top level SHALL live as long as the program. The module's procedures SHALL
see it as they would see a variable of the main module: a `DIM SHARED` variable in every procedure, and a
plain `DIM` variable only in a procedure that names it in its own `SHARED` statement.

#### Scenario: Kept between calls
- **WHEN** module `Words` holds `DIM SHARED calls AS LONG` and `FUNCTION Tidy$` adds 1 to it, exports
  `FUNCTION Used&` that returns it, and a program calls `Words.Tidy$` twice and prints `Words.Used&`
- **THEN** the program prints ` 2`

#### Scenario: A plain DIM in a procedure
- **WHEN** module `Words` holds `DIM count AS LONG` at its top level, and its `SUB Bump` holds
  `count = count + 1` with no declaration of `count`
- **THEN** the compile fails at `count` in `SUB Bump` with an error that says `count` is declared at the top
  of the module without `SHARED`

#### Scenario: A SHARED statement
- **WHEN** module `Words` holds `DIM count AS LONG` and `count = 4` at its top level, and its exported
  `FUNCTION Counted&` holds `SHARED count AS LONG` and returns it (without `AS`, `SHARED` names a `SINGLE`,
  as in the main module)
- **THEN** a program's `PRINT Words.Counted&` prints ` 4`

### Requirement: A module's statements run before the main program
A module's top-level statements SHALL run once, before the main program's first statement. The modules a
module imports SHALL run before it, in the order of its `IMPORT` lines. A module that several files import
SHALL run once, at the first place this order reaches it.

#### Scenario: Two modules and a program
- **WHEN** module `A` prints `A`, module `B` imports `A` and prints `B`, and a program imports `B`, then `A`,
  and prints `main`
- **THEN** the program prints `A`, `B` and `main` on three lines

#### Scenario: Setup of a variable
- **WHEN** module `Words` holds `DIM SHARED spaces AS STRING` and `spaces = SPACE$(3)` at its top level, and
  exports `FUNCTION Pad$` that uses `spaces`
- **THEN** a program's first call of `Words.Pad$` sees the three spaces

### Requirement: No import cycle
A module that imports itself, directly or through other modules, SHALL be a compile error at the `IMPORT`
line that closes the cycle. The error SHALL name each module of the cycle in order, and say to move what
they share into a module of its own.

#### Scenario: Two modules
- **WHEN** module `Player` imports `Enemy`, and module `Enemy` imports `Player`
- **THEN** the compile fails with an error that says `Player` imports `Enemy`, which imports `Player`

### Requirement: A module sees only its own names
Inside a module, a name SHALL be one of the module's own, one of its imports', or a built-in. The main
program's procedures, constants, types, enums and variables, `DIM SHARED` ones too, SHALL NOT be visible in
a module.

#### Scenario: The program's constant
- **WHEN** a program holds `CONST Limit = 10` and imports `Words`, whose `FUNCTION Tidy$` uses `Limit`
- **THEN** the compile fails at `Limit` in `words.bas`, which declares no such variable

#### Scenario: The program's SUB
- **WHEN** a program defines `SUB Note`, and module `Words` calls `Note`
- **THEN** the compile fails at that call in `words.bas`

### Requirement: Variables are declared in a module
A module file SHALL compile as under `OPTION _EXPLICIT`: every variable SHALL be declared before it is used.

#### Scenario: An undeclared variable
- **WHEN** a module's SUB holds `n = 1` with no declaration of `n`
- **THEN** the compile fails at `n` with the error that `OPTION _EXPLICIT` gives

### Requirement: A module starts with the defaults
A module SHALL start with the default type `SINGLE` for every letter and with `OPTION BASE 0`, whatever the
importing file holds. Its own `DEFINT`-family and `OPTION BASE` statements SHALL cover the module only.

#### Scenario: DEFINT in the program
- **WHEN** a program holds `IMPORT Words` and then `DEFINT A-Z`, and module `Words` declares `DIM x` and exports
  `FUNCTION Half` that returns `x / 2` after `x = 3`
- **THEN** `PRINT Words.Half` prints ` 1.5`

### Requirement: A module's name clashes only with a name that can stand before a dot
In a file that imports module `Words`, or imports it as `W`, no name SHALL start with `Words.`, or with `W` and
`W.`, and no `ENUM` and no variable or array of a `TYPE` SHALL be named `Words`, or `W`: an enum's members and a
record's fields follow a dot. Such a name SHALL be a compile error that names the import. A plain variable, a `CONST`, a procedure, a
label and a `TYPE` MAY be named `Words`, with or without a type suffix, since no dot follows them. The same SHALL
hold inside module `Words` for its own name.

#### Scenario: A record named like the module
- **WHEN** a program holds `IMPORT Words` and `DIM Words AS Rec`
- **THEN** the compile fails at `Words` in the `DIM` line with an error that names the import of `Words`

#### Scenario: A plain variable named like the module
- **WHEN** a program holds `IMPORT Text`, `text$ = "  a  "` and `PRINT Text.Trim$(text$)`, where `Text`
  exports `Trim$`
- **THEN** it compiles, and `text$` is the variable and `Text.Trim$` the module's FUNCTION

#### Scenario: A dotted procedure name
- **WHEN** a program holds `IMPORT Words` and defines `FUNCTION Words.Extra$`
- **THEN** the compile fails at the FUNCTION's name with an error that names the import of `Words`

#### Scenario: A file without the feature
- **WHEN** a program without `MODULES` defines `FUNCTION Words.Tidy$` and calls it as `Words.Tidy$`
- **THEN** it compiles as QB64pe compiles it: the dotted name is a plain name

### Requirement: What a module file does not hold yet
A module file SHALL NOT hold, in this release: `$INCLUDE`; at its top level, a label, a line number, `GOTO`,
`GOSUB`, `RETURN`, `ON … GOTO`, `ON … GOSUB`, `END`, `SYSTEM` or `STOP`; anywhere, `ON ERROR`, `RESUME`,
`DATA`, `READ`, `RESTORE`, `COMMON`, `CHAIN` or a metacommand that sets something for the whole program,
`$USELIBRARY` among them. Each SHALL be an error that says modules do not support it yet. The error for `ON ERROR` and
`RESUME` SHALL also say to use a `TRY` block (spec `language/try-blocks`), which a module may hold.

#### Scenario: An include
- **WHEN** a module file holds `'$INCLUDE: 'old.bi'`
- **THEN** the compile fails at that line with an error that says a module cannot include a file yet

#### Scenario: A label at the top level
- **WHEN** a module holds `start:` at its top level
- **THEN** the compile fails at that label with the error of this requirement

#### Scenario: A label in a procedure
- **WHEN** a module's SUB holds a label and a `GOTO` to it
- **THEN** the module compiles

#### Scenario: An error handler
- **WHEN** a module's SUB holds `ON ERROR GOTO handler`
- **THEN** the compile fails at that statement with the error of this requirement, which names `TRY`

#### Scenario: A console metacommand
- **WHEN** a module file holds `$CONSOLE:ONLY`
- **THEN** the compile fails at that line with an error that says the main file sets the program's console

### Requirement: A C library in a module
A module file SHALL accept a `DECLARE LIBRARY` block in every form the main program accepts. Its procedures
SHALL be names of the module: hidden unless the `EXPORT` list names them, and named with the module's name
or a bare import from other files. The name a procedure calls in C SHALL be the one it would call in the
main program: its `ALIAS`, else its name as written. A path in the block SHALL be read from the module
file's folder.

#### Scenario: An exported C function
- **WHEN** module `Calc` holds `EXPORT add` and a `DECLARE LIBRARY "calc"` block that declares
  `FUNCTION add& (BYVAL a AS LONG, BYVAL b AS LONG)`, with `calc.h` beside `calc.bas` defining `add`, and a
  program holds `PRINT Calc.add&(2, 3)`
- **THEN** the program prints ` 5`

#### Scenario: A hidden C function
- **WHEN** module `Calc` declares `add&` in a `DECLARE LIBRARY` block and does not export it, and a program
  holds `PRINT Calc.add&(2, 3)`
- **THEN** the compile fails at `Calc.add&` with an error that says `Calc` does not export `add`

#### Scenario: Used inside its module
- **WHEN** module `Calc` declares `add&` in a `DECLARE LIBRARY` block without exporting it, and exports
  `FUNCTION Twice& (n AS LONG)` that returns `add&(n, n)`
- **THEN** a program's `PRINT Calc.Twice&(4)` prints ` 8`

### Requirement: MODULE, EXPORT and IMPORT where they are no words
In a file with `MODULES` off, or on with the underscore spelling, `MODULE`, `EXPORT` and `IMPORT` SHALL be
ordinary names, as in QB64pe. With the feature off, a statement that starts with one of them and is no call
of a SUB of that name SHALL be an error that names the line `$EXTENSIONS:MODULES`.

#### Scenario: IMPORT with the feature off
- **WHEN** a file with no `$EXTENSIONS` line holds `IMPORT Words`
- **THEN** the compile fails at that line with an error that says `IMPORT` is a language extension and names
  `$EXTENSIONS:MODULES`

#### Scenario: A variable named import
- **WHEN** a file with no `$EXTENSIONS` line holds `import = 2: PRINT import`
- **THEN** it compiles and prints ` 2`

### Requirement: An import of another kind is refused
An `IMPORT` line whose name is followed by a string, such as `IMPORT PYTHON "pandas" AS pd`, SHALL be an
error that says importing a library of another language is not supported.

#### Scenario: A Python library
- **WHEN** a program holds `IMPORT PYTHON "pandas" AS pd`
- **THEN** the compile fails at that line with that error

### Requirement: A module's switch is its own
A module file SHALL have its own extensions, from its own `$EXTENSIONS` lines and its project's default, as
any file has (spec `compiler/extensions`, "The setting is per file"). The importing file's lines SHALL NOT
reach it.

#### Scenario: The importer's ENUM
- **WHEN** `main.bas` holds `$EXTENSIONS:MODULES, ENUM`, and `words.bas` holds `$EXTENSIONS:MODULES` and an
  `ENUM` block, with no settings file
- **THEN** the compile fails at the `ENUM` block in `words.bas`, where `ENUM` is off

### Requirement: A standard module
A standard module SHALL be a module that ships inside the compiler and needs no file or folder on the
user's machine. It SHALL be a module file as any other: the rules of this spec hold for it, and it turns
on the extensions it uses in its own lines. A message that names it SHALL show it as
`internal\support\modules\` and its file name. The standard modules in this release SHALL be `Text`.

#### Scenario: Imported by a module
- **WHEN** module `Words` holds `IMPORT Text` and exports a FUNCTION that calls `Text.Count`, and a program
  imports `Words`
- **THEN** the program builds, and `Text` is not a name of the program's main file

#### Scenario: Under an alias
- **WHEN** a program holds `IMPORT Text AS T` and `PRINT T.Count("ab")`
- **THEN** it prints ` 2`

#### Scenario: In a project with every extension off
- **WHEN** a main file holds only `$EXTENSIONS:MODULES`, `IMPORT Text` and `PRINT Text.Count("ab")`, with no
  settings file
- **THEN** it prints ` 2`: the standard module's own lines turn on what it uses

#### Scenario: Without a compiler folder
- **WHEN** a program that imports `Text` is checked with `qb64rust -z` from a folder that holds only the
  program
- **THEN** the check passes

### Requirement: An error in a standard module
An error that a standard module's statement raises SHALL be raised at the statement that called it, with
that statement's line, as a built-in's error is. A module of the program SHALL keep its own lines.

#### Scenario: An error at the caller's line
- **WHEN** a program has `ON ERROR GOTO handler`, its line 9 holds `PRINT Text.Char$(-1)`, and the
  handler prints `ERR` and `_ERRORLINE` and does `RESUME NEXT`
- **THEN** it prints ` 5  9`, and goes on with line 10

### Requirement: A standard module in the other builds
A standard module's code SHALL be the compiler's in the other builds, as a built-in's is. A coverage build
SHALL count none of its statements, a value-trace build SHALL record none of its values, and a call-trace
build SHALL push no frame for its procedures. No record SHALL name its file. A debug build's symbol file SHALL
list none of its procedures, so the debug adapter steps over a call of one.

#### Scenario: Coverage of a program that imports Text
- **WHEN** a program that calls `Text.Count` is built with `--coverage` and run
- **THEN** its record names only the program's own files, and `tools\coverage\coverage.py` reports it

#### Scenario: The symbol file
- **WHEN** a program with one FUNCTION of its own that calls `Text.Left$` is built with `--debug`
- **THEN** the procedures of its symbol file are that FUNCTION alone

### Requirement: A module's procedure with a built-in's name
A SUB or FUNCTION that a module exports MAY have the name of a built-in whose name does not start with `_`,
as `FUNCTION Left$`. Another file SHALL call it only with the module's name or alias and a dot, as
`Text.Left$`. In the module itself the name alone SHALL stay the built-in. Naming it in an
`IMPORT … FROM` list SHALL be a compile error that says to call it with the module's name. A procedure
the module does not export SHALL NOT have such a name, as in any other file.

#### Scenario: Called with the module's name
- **WHEN** module `Words` exports `FUNCTION Left$ (s AS STRING, n AS LONG)`, whose body is
  `Left$ = "<" + LEFT$(s, n) + ">"`, and a program holds `PRINT Words.Left$("abc", 2); LEFT$("abc", 1)`
- **THEN** it prints `<ab>a`: the module's own `LEFT$` and the program's are the built-in

#### Scenario: Imported bare
- **WHEN** a program holds `IMPORT Left FROM Words`, with `Words` as above
- **THEN** the compile fails at `Left` with an error that says it is called only as `Words.Left`

#### Scenario: Not exported
- **WHEN** module `Words` defines `FUNCTION Mid$ (s AS STRING)` and does not export `Mid`
- **THEN** the compile fails at the FUNCTION line with the error of a procedure named like a built-in
