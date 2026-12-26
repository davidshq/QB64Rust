# Language extensions

A language extension is a form QB64pe 4.7.0 does not accept, which QB64Rust adds behind a switch. A file turns one
on with a `$EXTENSIONS` line, or its project turns it on for every file. With none turned on, the compiler accepts
what QB64pe accepts.

The pages of this area: [$EXTENSIONS](../entries/meta-extensions.md), [ENUM](../entries/enum.md).

## Features and groups

Each extension is a feature with a name. A group names several features. `qb64rust --list-extensions` prints them.
<!-- src: compiler/extensions "Named features and groups"; compiler/extensions "Listing the extensions" -->

| Name | What it is |
|---|---|
| `ENUM` | Enums: a type of its own with named members, `ENUMNAME$`, `ENUMVALID` and `FOR EACH` |
| `MODULES` | Modules: `MODULE`, `EXPORT` and `IMPORT`, for a program in several files (chapter [Modules](modules.md)). Being built: the compiler takes them, and the formatter and the editor's language server do not know them yet |
| `COLLECTIONS` | Lists and maps: `LIST OF` and `MAP OF` types, items in square brackets and operations after a dot; and `FOR EACH c IN s$` over a string's characters, whose code points it gives ([Unicode strings](unicode-strings.md)). Being built: a list's items can be read and replaced, and its operations `Add`, `Insert`, `Remove`, `Clear`, `Count`, `Find`, `Has`, `Sort`, `Reverse`, `ToArray` and `FromArray` work; a whole list can be assigned, passed, swapped and written as a literal (`[1, 2]`); a map can be declared but not used |
| `CALLPARENS` | A SUB is called with its arguments in parentheses and no `CALL`: `Show(3, 4)`, `names.Add("Ann")`. The parentheses are the call's, so `Bump(n)` passes `n` itself; the form `Show 3, 4` is an error (chapter [Procedures](procedures.md#calls-with-parentheses)) |
| `DIMINIT` | A variable declared with its value, `DIM n AS LONG = 5`; a `STATIC` with a first value, `STATIC calls AS LONG = 10`; a `FOR` counter declared in its loop's line, `FOR i AS INTEGER = 1 TO 3`, known only inside that loop; and a constant with a type, `CONST total AS LONG = 3` (entries [DIM](../entries/dim.md), [STATIC](../entries/static.md), [FOR](../entries/for.md) and [CONST](../entries/const.md)) |
| `OPASSIGN` | The compound assignments `n += 1`, `n -= 1` and `n *= 2`, each of which stores what `n = n + (1)` stores, with the target's indexes evaluated once (chapter [Compound assignment](compound-assignment.md)) |
| `INTERPOLATION` | Interpolated strings, `$"{n} items"`: each expression in braces stands in the text, a string as it is, a number as `_TOSTR$` gives it, with no blank before it, and an enum's value as its member's name (chapter [String interpolation](string-interpolation.md)) |
| `RETURNVALUE` | `RETURN value` gives a FUNCTION's result and leaves it, and a bare `RETURN` leaves a SUB. A FUNCTION may have several named results, `RETURNS (quotient AS LONG, remainder AS LONG)`, given by `RETURN a, b` and taken by `q, r = DivMod(17, 5)`. `GOSUB`, `ON … GOSUB`, the main module's `RETURN` and a `GOSUB` handler of `ON TIMER`, `ON KEY` or `ON STRIG` are errors (chapter [Procedures](procedures.md#return-and-several-results)) |
| `PARAMS` | Every argument of a SUB or FUNCTION defined in the file is a copy: numbers, strings, records, lists, maps and whole arrays. `BYREF` before a parameter, and before the argument at each call, shares the caller's variable: `SUB Fill (BYREF cities() AS STRING)`, `Fill BYREF cities()` (chapter [Procedures](procedures.md#copied-arguments-and-byref)) |
| `REFTYPES` | Shared records: `REF TYPE City … END TYPE`, made by `NEW City(cname = "Cairo")`. `b = a` makes both names refer to the same record, and `City OR NOTHING` is a type whose value may be `NOTHING` (entries [REF TYPE](../entries/ref-type.md), [NEW](../entries/new.md) and [NOTHING](../entries/nothing.md)) |
| `TRYCATCH` | `TRY … CATCH … END TRY` takes the errors of files and devices and the program's own numbers; `ERROR n, message$` gives an error a text; and a statement that fails stores nothing (entries [TRY](../entries/try.md), [CATCH](../entries/catch.md) and [ERROR](../entries/error.md), chapter [Handling errors](error-handling.md)) |
| `QB64RUST` | The group of every extension of QB64Rust's own, which QB64pe does not have |
<!-- src: compiler/extensions "Named features and groups"; language/enums "The ENUM block"; language/modules "The MODULE statement"; language/procedures "A SUB call with parentheses"; language/arrays-and-types "A DIM item with a value"; language/control-flow "A FOR line that declares its counter"; language/compound-assignment "Compound assignment"; language/string-interpolation "An interpolated string"; tests\frontend\returnvalue_check.bas; tests\frontend\returnvalue_gosub_errors.bas; tests\frontend\params_ir.bas; tests\frontend\params_errors.bas; tests\frontend\reftypes_types_check.bas; crates\driver\tests\it\tries.rs -->

A feature that is off changes nothing: a program with no `$EXTENSIONS` line and no `[extensions]` table compiles as
before, and its words are ordinary names.
<!-- src: compiler/extensions "Named features and groups"; language/enums "ENUM where it is no word of the language" -->

## Turning an extension on

A line `$EXTENSIONS:ENUM` before the file's first statement turns `ENUM` on in that file. The setting is per file:
an included file has its own.
<!-- src: compiler/extensions "The $EXTENSIONS line"; compiler/extensions "Where the line stands"; compiler/extensions "The setting is per file" -->

The `[extensions]` table of `qb64rust.toml` sets a default for each file in the settings file's folder or below it,
and a file's own lines go over it for each feature they name. The edition `next` turns the group `QB64RUST` on
before the table is read ([Editions](editions.md)). `qb64rust init` and "QB64: New Project" put a new project in
that edition; a folder that already holds a program gets nothing turned on.
<!-- src: compiler/extensions "Extensions table of the settings file"; compiler/extensions "A file's lines go over the project's default"; compiler/project-init "Extensions of a new project"; compiler/project-init "Edition of a new project" -->

```toml
[extensions]
qb64rust = true
```

`--no-settings` leaves the table unread, and the files' own lines still count.
<!-- src: compiler/extensions "No settings file wanted" -->

## Keeping a name

A feature that adds words, such as `ENUM`, reserves them in a file where it is on. A file that already uses one as
a name writes `$EXTENSIONS:_ENUM`: the feature is then on with its words spelled with an underscore, and the plain
words stay free.
<!-- src: compiler/extensions "The plain spelling and the underscore spelling"; language/enums "The words of the feature are reserved where it is on" -->

`REFTYPES` reserves `REF`, `NEW` and `NOTHING`. `$EXTENSIONS:_REFTYPES` turns it on with `_REF TYPE`, `_NEW` and
`_NOTHING` instead.
<!-- src: tests\frontend\reftypes_underscore_check.bas; tests\frontend\reftypes_new_errors.bas -->

`TRYCATCH` reserves `TRY` and `CATCH`. `$EXTENSIONS:_TRYCATCH` turns it on with `_TRY`, `_CATCH` and `END _TRY`
instead.
<!-- src: crates\driver\tests\it\tries.rs; crates\syntax\tests\it\parser.rs -->

`COLLECTIONS` reserves no word, and it frees one: in a file with it on, `list` is an ordinary name. QB64pe
reserves `LIST`, which it uses only in `KEY LIST`, and `KEY LIST` still works there.
<!-- src: D-092; verification\v85_c1_list_as_variable -->

`CALLPARENS`, `DIMINIT`, `OPASSIGN`, `INTERPOLATION`, `RETURNVALUE` and `PARAMS` reserve no word either, so they have no underscore spelling. `PARAMS` reads `BYREF` only before a parameter or an argument, and `byref` stays free as a name.
<!-- src: compiler/extensions "A feature that reserves no word has one spelling" -->

## A file with an extension is no QB64pe program

QB64pe rejects a `$EXTENSIONS` line, so a file that uses an extension builds with QB64Rust only.
<!-- src: D-085; verification\v81_a1_extensions_line -->
