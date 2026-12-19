# 13. Modules

A module is a file with names of its own. Another file sees only the names that the module exports. An included file
(section 3.3) is not a module: its lines are part of the file that includes it.

## 13.1 A module file

### Syntax

<!-- grammar: ModuleStatement -->
```ebnf
ModuleStatement = "MODULE" plain_name
                | "EXPORT" plain_name { "," plain_name }
                | "IMPORT" plain_name [ "AS" plain_name ] [ "FROM" string ]
                | "IMPORT" plain_name { "," plain_name } "FROM" plain_name .
```
<!-- end grammar -->

### Examples

```qb64
MODULE Counter
EXPORT Bump, Total

DIM SHARED count AS LONG

SUB Bump
    count += 1
END SUB

FUNCTION Total RETURNS LONG
    RETURN count
END FUNCTION
```

### Semantics

- `module.file.1` A file whose first statement is `MODULE name` is a module of that name. The whole file is the module,
  and it holds one `MODULE`.
  <!-- src: language/modules "The MODULE statement" -->
  <!-- test: tests\frontend\module_not_first_errors; tests\frontend\module_two_lines_errors; crates\driver\tests\it\modules.rs -->
- `module.file.2` A module is not a program: building one as the main file is an error.
  <!-- src: language/modules "A module file is not a program" -->
  <!-- test: crates\driver\tests\it\modules.rs -->
- `module.file.3` A module sees its own names, those of the modules it imports, and the built-in ones. It sees nothing of
  the main program.
  <!-- src: language/modules "A module sees only its own names" -->
  <!-- test: tests\frontend\module_own_names_errors; verification\v84_b1_module_program -->
- `module.file.4` A module starts with the default type `SINGLE` and with `OPTION BASE 0`, whatever the file that imports it
  holds. Its own statements for these hold in the module only.
  <!-- src: language/modules "A module starts with the defaults" -->
  <!-- test: verification\v84_d4_module_defaults -->
- `module.file.5` A module has no `$INCLUDE` and no metacommand that sets something for the whole program. At its top level
  it has no label, `GOTO`, `ON … GOTO`, `END`, `SYSTEM` or `STOP`. Nowhere does it have `ON ERROR`, `RESUME`, `DATA`,
  `READ`, `RESTORE` or `COMMON`.
  <!-- src: language/modules "What a module file does not hold yet" -->
  <!-- test: tests\frontend\module_include_errors; tests\frontend\module_top_jumps_errors; tests\frontend\module_whole_program_errors; tests\frontend\module_meta_errors -->

## 13.2 What a module exports

### Semantics

- `module.export.1` `EXPORT` names what other files may use: a SUB, a FUNCTION, a constant, a `TYPE`, an `ENUM`, a variable
  declared with `DIM SHARED`, or a procedure of a library that the module declares. Each is defined in the module, and is
  written without a type suffix.
  <!-- src: language/modules "The EXPORT list" -->
  <!-- test: tests\frontend\module_export_list_errors; tests\frontend\module_plain_dim_errors; verification\v84_e1_exported_c_function -->
- `module.export.2` The `EXPORT` and `IMPORT` lines of a module stand after its `MODULE` and above every other statement.
  <!-- src: language/modules "The EXPORT list"; language/modules "Where IMPORT stands" -->
  <!-- test: tests\frontend\module_export_below_errors; tests\frontend\module_import_below_errors -->
- `module.export.3` A name that is not exported is hidden: its use in another file is an error. Two modules may have hidden
  names that are the same.
  <!-- src: language/modules "What a module hides" -->
  <!-- test: tests\frontend\module_hidden_errors; verification\v84_b3_hidden_used_inside -->
- `module.export.4` An exported procedure, variable or type does not name a `TYPE` or an `ENUM` that the module hides. A
  type of another module may be named.
  <!-- src: language/modules "An export's types are exported too"; language/modules "A parameter or result of an imported module's type"; language/modules "An export's list or map type" -->
  <!-- test: tests\frontend\module_coll_hidden_errors; tests\frontend\module_hidden_errors; verification\v96_e1_imported_types -->
- `module.export.5` A module does not export a name that it has itself imported.
  <!-- src: language/modules "The EXPORT list" -->
  <!-- test: tests\frontend\module_reexport_errors -->
- `module.export.6` An exported procedure may have the name of a built-in that does not start with `_`, such as `Left$`. It is
  then called only with the module's name and a dot.
  <!-- src: language/modules "A module's procedure with a built-in's name" -->
  <!-- test: verification\v88_d4_builtin_name; crates\driver\tests\it\modules.rs -->

## 13.3 Importing

### Examples

```qb64
IMPORT Counter
IMPORT Geometry AS G FROM "shapes/geometry.bas"
IMPORT Total FROM Counter

Counter.Bump
PRINT Counter.Total; Total
```

### Semantics

- `module.import.1` `IMPORT name` makes the module's exported names usable in the file, each after the module's name and a
  dot. With `AS alias` they are used after the alias, and not after the name.
  <!-- src: language/modules "The IMPORT statement"; language/modules "A module's names from another file" -->
  <!-- test: verification\v84_c1_names_from_another_file; verification\v84_c6_alias; tests\frontend\module_alias_errors -->
- `module.import.2` `IMPORT a, b FROM name` makes those names usable alone too. A listed name is an error when the module
  does not export it, or when the file has the same name from elsewhere.
  <!-- src: language/modules "Names imported bare" -->
  <!-- test: verification\v84_c2_bare_name; tests\frontend\module_import_two_from_errors; tests\frontend\module_plain_names_ok -->
- `module.import.3` An `IMPORT` stands in the main file or a module, above every statement but `MODULE`, `EXPORT` and
  `IMPORT`. It holds for that file, and for a main file also in the files it includes. It does not stand in an included
  file.
  <!-- src: language/modules "Where IMPORT stands" -->
  <!-- test: tests\frontend\module_import_below_errors; tests\frontend\module_import_included_errors -->
- `module.import.4` The file of `IMPORT Words` is `words.bas`, in any case of letters. It is looked for in the folder of the
  importing file, then in the folder of `qb64rust.toml`, then among the standard modules. A path after `FROM` counts
  from the importing file's folder.
  <!-- src: language/modules "Finding the module's file" -->
  <!-- test: crates\driver\tests\it\modules.rs -->
- `module.import.5` The file found is a module of the name that the `IMPORT` gives.
  <!-- src: language/modules "Finding the module's file" -->
  <!-- test: crates\driver\tests\it\modules.rs -->
- `module.import.6` No module imports itself, directly or through others.
  <!-- src: language/modules "No import cycle" -->
  <!-- test: crates\driver\tests\it\modules.rs -->
- `module.import.7` In a file that imports `Words`, no enum, record variable or name with a dot may start with `Words` and a
  dot. A plain variable, a constant, a procedure and a label may be named `Words`.
  <!-- src: language/modules "A module's name clashes only with a name that can stand before a dot" -->
  <!-- test: tests\frontend\module_name_clash_errors; tests\frontend\module_plain_names_ok; verification\v84_a5_variable_named_import -->

### Remarks

The standard module `Text` comes with the compiler. It has the functions of strings that count characters. The
reference's chapter [The Text module](../reference/chapters/text-module.md) describes it.

## 13.4 A module when the program runs

### Semantics

- `module.run.1` The statements of a module outside its procedures run once, before the first statement of the main
  program. The modules that a file imports run in the order of its `IMPORT` lines, and before the file itself. A module
  that several files import runs at the first of these places.
  <!-- src: language/modules "A module's statements run before the main program" -->
  <!-- test: verification\v84_d1_run_order -->
- `module.run.2` A module's variables live as long as the program. Its procedures see those that it declares with
  `DIM SHARED`, and the others through a `SHARED` statement, as in a main module (section 5.3).
  <!-- src: language/modules "A module's own variables" -->
  <!-- test: verification\v84_d3_module_variables -->
- `module.run.3` An exported variable is one variable for the whole program. Each file that imports it reads it and stores in
  it.
  <!-- src: language/modules "An exported variable" -->
  <!-- test: verification\v84_c4_exported_variable -->

### Exceptions

- `module.run.4` An error in a module's procedure goes to the handler that the main program has set (chapter 14). An error
  in a standard module counts as one of the statement that called it.
  <!-- src: language/error-handling "Errors raised inside procedures"; language/modules "An error in a standard module" -->
  <!-- test: crates\driver\tests\it\modules.rs -->

### Remarks

Modules are new in `next`.
