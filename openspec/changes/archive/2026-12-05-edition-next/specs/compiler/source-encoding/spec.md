## MODIFIED Requirements

### Requirement: A file's encoding
Each source file of a program SHALL have one encoding, UTF-8 or code page 437, found in this order:

1. the file's own `'$ENCODING` line;
2. the `encoding` key of the `[project]` table of the program's `qb64rust.toml`, when the file is in the
   settings file's folder or a folder below it;
3. UTF-8 when that table holds `edition = "next"`, or the command line gives `--edition next` (spec
   `compiler/editions`), for a file in the same folders;
4. code page 437.

A file's encoding SHALL NOT pass to the files it includes: each included file is decided by the same four
steps.

#### Scenario: Nothing declared
- **WHEN** `p.bas` has no `'$ENCODING` line and no `qb64rust.toml` is found
- **THEN** `p.bas` is read as code page 437, and its C++ is the same as before this change

#### Scenario: The project's key
- **WHEN** `qb64rust.toml` holds `[project]` and `encoding = "utf-8"`, beside `main.bas`, which includes
  `ui\menu.bm`
- **THEN** both files are UTF-8

#### Scenario: A file's line wins
- **WHEN** the project's key is `"utf-8"` and `old.bi` holds the line `'$ENCODING:CP437`
- **THEN** `old.bi` is read as code page 437 and the project's other files as UTF-8

#### Scenario: A file outside the project's folder
- **WHEN** the project's key is `"utf-8"` and `main.bas` includes a library's file from the compiler's folder
- **THEN** that file is read as code page 437 unless it has its own line

#### Scenario: The next edition
- **WHEN** `qb64rust.toml` holds `[project]` and `edition = "next"`, and no `encoding` key
- **THEN** the project's files are UTF-8

#### Scenario: The next edition with the old encoding
- **WHEN** `qb64rust.toml` holds `edition = "next"` and `encoding = "cp437"` under `[project]`
- **THEN** the project's files are code page 437
