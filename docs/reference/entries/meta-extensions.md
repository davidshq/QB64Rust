# $EXTENSIONS

`$EXTENSIONS:name` turns a language extension of QB64Rust on for the file it stands in, such as `ENUM`. A file
without the line is read as QB64pe reads it.

## Syntax

```text
$EXTENSIONS:item[, item]...
```

## Behavior

An item is a feature's name (`ENUM`, `MODULES`, `COLLECTIONS`, `CALLPARENS`, `DIMINIT`, `OPASSIGN`, `INTERPOLATION`, `RETURNVALUE`, `PARAMS`, `REFTYPES`, `TRYCATCH`) or a group's (`QB64RUST`, every extension of QB64Rust's own), with `!` before
it to turn it off: `$EXTENSIONS: QB64RUST, !ENUM`. Letter case is ignored. A file may have several lines, applied in
order, and the last item that names a feature decides.
<!-- src: compiler/extensions "The $EXTENSIONS line"; compiler/extensions "Named features and groups" -->

The lines stand before the file's first statement: only blank lines, comments and other metacommands may stand
above them. They cover the whole file. A line in a `$IF` branch that is not taken changes nothing.
<!-- src: compiler/extensions "Where the line stands" -->

The setting is per file. A file included with `$INCLUDE` does not get the extensions of the file that includes it,
but what a file declares with one, such as an enum, may be used in every file of the program.
<!-- src: compiler/extensions "The setting is per file"; verification\v81_c2_enum_from_include -->

`_ENUM` turns the feature on with its words spelled with an underscore (`_ENUM`, `_ENUMNAME$`, `_ENUMVALID`), and
leaves the plain words free as names. A program that already uses `enum` as a variable keeps it this way.
`COLLECTIONS`, `CALLPARENS`, `DIMINIT`, `OPASSIGN`, `INTERPOLATION`, `RETURNVALUE` and `PARAMS` reserve no word, so they have no underscore spelling: `_COLLECTIONS` is an
unknown name.
<!-- src: compiler/extensions "The plain spelling and the underscore spelling" -->

`qb64rust.toml` may set a default for every file of its folder in an `[extensions]` table; a file's lines go over it
for each feature they name. `qb64rust --list-extensions` lists the features and groups.
<!-- src: compiler/extensions "Extensions table of the settings file"; compiler/extensions "A file's lines go over the project's default"; compiler/extensions "Listing the extensions" -->

## Errors

These are compile errors at the line:

- A name that is no feature and no group: "unknown extension `ENUMS`; the extensions are ENUM, MODULES, COLLECTIONS, CALLPARENS, DIMINIT, OPASSIGN, INTERPOLATION, RETURNVALUE, PARAMS, REFTYPES, TRYCATCH, QB64RUST".
  <!-- src: compiler/extensions "A bad $EXTENSIONS line" -->
- A line with no item, or an empty item.
  <!-- src: compiler/extensions "A bad $EXTENSIONS line" -->
- A line below a statement: "a `$EXTENSIONS` line must stand before the file's first statement".
  <!-- src: compiler/extensions "Where the line stands" -->

## Differences

From QB64pe: QB64pe rejects the line, "Syntax error" at it (`DIVERGENCES-QB64PE.md` D-085).
<!-- src: D-085; verification\v81_a1_extensions_line -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:meta-extensions_1 -->
```qb64
$EXTENSIONS:ENUM
ENUM Fruit
    Apple
    Pear
END ENUM

DIM f AS Fruit
f = Fruit.Pear
PRINT f
END
```

Not run: QB64pe rejects a file with a `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. The `$EXTENSIONS` line is run in verification\v81_e1_enum_values_names and the other programs of the v81 family.
<!-- end generated -->

## See also

[`ENUM`](enum.md), [`$INCLUDE`](meta-include.md), [`$IF`](meta-if.md)
