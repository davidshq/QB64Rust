## MODIFIED Requirements

### Requirement: $USELIBRARY
`$USELIBRARY:'author/library'` SHALL read the descriptor `libraries\descriptors\author\library.ini` under the
compiler root and include the files its `[LIBRARY INCLUDES]` section names (under
`libraries\includes\author\library\`) where the old compiler does: `IncAtTop` before the first line,
`IncAfterMain` after the main module's implicit `END`, `IncAtBottom` after the last line (measured,
`verification\v58_u00`–`u26`). In a project with dependencies (spec `compiler/dependencies`), the descriptor SHALL
first be looked for in each dependency's folder, in the order of the `[dependencies]` table, then under the
compiler root. The library's files SHALL be read from the folder where its descriptor was found.

#### Scenario: A library with three files
- **WHEN** a program has `$USELIBRARY:'test/three'`, whose descriptor names a file of each kind, and calls a SUB
  of the bottom file and reads a `CONST` of the top file
- **THEN** it compiles and prints what the old compiler's program prints with the same library

#### Scenario: A descriptor with only some files
- **WHEN** the descriptor names only `IncAtBottom`, or names `IncAtTop=` with no value
- **THEN** only the bottom file is included (`verification\v58_u02`, `u18`)

#### Scenario: A descriptor's spelling
- **WHEN** the descriptor has a comment line, another section before `[library includes]` in lower case,
  `  incattop = "q_top.bi" ; a comment` and `IncAtBottom=q_bottom.bm ' a comment`
- **THEN** the two files are included (`verification\v58_u07`, `u23`)

#### Scenario: Nothing to include
- **WHEN** the descriptor has no `[LIBRARY INCLUDES]` section
- **THEN** the program compiles with nothing included (`verification\v58_u24`)

#### Scenario: The line's forms
- **WHEN** a program has `$uselibrary:'test/a' ' uses a`, `$USELIBRARY 'test/a'`, `$USELIBRARYX:'test/a'`,
  `$USELIBRARY:'  test/a  '` or `$USELIBRARY:'test/a'` followed by a tab and a word
- **THEN** each includes the library (`verification\v58_u09`–`u11`, `u21`, `u25`)

#### Scenario: In an included file and in a branch not taken
- **WHEN** the line stands in a file the program includes, or inside `$IF 0 THEN … $END IF`
- **THEN** the library is included from the included file, and not from the branch (`verification\v58_u08`,
  `u22`)

#### Scenario: A library from a dependency
- **WHEN** the project's dependency `pack` is a clone of the QB64-PE Libraries Pack, and a program has
  `$USELIBRARY:'a740g/Catch'`, and the compiler root holds no `libraries\` folder
- **THEN** the library's descriptor and files are read from the dependency's `libraries\` folder

#### Scenario: A dependency's library comes before the compiler root's
- **WHEN** both the dependency `pack` and the compiler root hold `libraries\descriptors\test\a.ini`
- **THEN** the dependency's descriptor is read, and the files it names are read from the dependency

#### Scenario: A library not fetched
- **WHEN** a program has `$USELIBRARY:'test/none'`, no folder searched holds its descriptor, and a git
  dependency of the project is not fetched
- **THEN** the compile fails with the error "Library descriptor for 'test/none' not found", and the message
  also names the dependency that is not fetched and says to run `qb64rust fetch`
