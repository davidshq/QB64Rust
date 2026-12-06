# Spec Delta

## ADDED Requirements

### Requirement: Finding a library on macOS
On macOS the compiler SHALL look for each name as the old compiler does there (`qb64pe.bas` 4639 onwards, the
`MacOSX` branches). At each place of the Linux lookup but `/usr/lib64/` (the written path, `/usr/lib/`, the
bare name, and the bare name under `/usr/lib/`) it SHALL look first for `lib<name>.<version>.dylib` and
`lib<name>.dylib`, neither for `STATIC`, then for the Linux names. Under `/usr/lib64/` it SHALL look for the
Linux names only, as the old compiler does. A header is found as on Linux.

#### Scenario: A dylib beside the program
- **WHEN** `libv37s.dylib` lies beside the program on macOS and a plain block names `"./v37s"`
- **THEN** the program links it with an `rpath` to its folder, and runs from another working folder

#### Scenario: A versioned dylib
- **WHEN** a `DYNAMIC` block names `"./v37s.1"` on macOS and `libv37s.1.dylib` lies beside the program
- **THEN** that file is the one the program loads

#### Scenario: STATIC skips dylibs
- **WHEN** a `STATIC` block names `"./v37b"` on macOS and both `libv37b.dylib` and `libv37b.a` lie beside the
  program
- **THEN** the program links `libv37b.a`

### Requirement: A library without a header on macOS
On macOS the compiler SHALL find the linkage of a procedure in a library without a header as the old compiler
does there: by the C name with a leading underscore in the output of `nm`, with no C++ name demangling.

#### Scenario: A C function of a static library
- **WHEN** a block names a static library beside the program on macOS, the library holds a C function the
  block declares, and no header exists
- **THEN** the program calls it, and `-z` writes its prototype as `extern "C"`
