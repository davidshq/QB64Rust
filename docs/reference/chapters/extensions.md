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
| `QB64RUST` | The group of every extension of QB64Rust's own, which QB64pe does not have |
<!-- src: compiler/extensions "Named features and groups"; language/enums "The ENUM block"; language/modules "The MODULE statement" -->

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

## A file with an extension is no QB64pe program

QB64pe rejects a `$EXTENSIONS` line, so a file that uses an extension builds with QB64Rust only.
<!-- src: D-085; verification\v81_a1_extensions_line -->
