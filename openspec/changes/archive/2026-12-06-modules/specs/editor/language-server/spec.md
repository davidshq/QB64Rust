# Spec Delta

## ADDED Requirements

### Requirement: The program of a module file
A module file SHALL be checked on its own: the server SHALL read it as a program would import it, with its
own imports, and SHALL report no error for having no main program. A module file SHALL NOT be taken as an
included file of a program that imports it.

#### Scenario: A module opened alone
- **WHEN** `words.bas`, a module with no errors, is the only open document
- **THEN** the document gets no diagnostic

#### Scenario: An error in a module
- **WHEN** `words.bas` is open and its `FUNCTION Tidy$` calls the program's `SUB Note`, which the module
  cannot see
- **THEN** the document gets the error at that call, whether or not a program that imports it is open

### Requirement: Modules in completion
After an imported module's name or alias and a dot, completion SHALL offer the module's exported names
only. In an `EXPORT` line it SHALL offer the module's own names. After `IMPORT` and after `FROM` it SHALL
offer the modules found where the import would look. The feature's words SHALL be offered only in a
document that has the feature on, in its spelling.

#### Scenario: After the module's name
- **WHEN** module `Words` exports `Tidy` and `Pad` and hides `Strip`, and the user has typed `Words.` in a
  program that imports it
- **THEN** `Tidy` and `Pad` are the items, and `Strip` is not

#### Scenario: After IMPORT
- **WHEN** `words.bas` and `lists.bas` are modules beside the document, and the user has typed `IMPORT `
- **THEN** `Words` and `Lists` are among the items

### Requirement: Modules in hover, definition and references
Hover on a module's name SHALL show its file and its exports. Hover on an exported name SHALL show its
declaration and its module. Go to definition SHALL go from an exported name, qualified or bare, to its
declaration in the module's file, and from a module's name to its `MODULE` line. Find references on an
exported name SHALL give its uses in every file of the program.

#### Scenario: Definition across files
- **WHEN** a program holds `PRINT Words.Tidy$(a$)`, and go to definition is asked on `Tidy$`
- **THEN** the answer is the `FUNCTION Tidy$` line in `words.bas`

#### Scenario: References from the module
- **WHEN** `words.bas` is open, `main.bas` imports it and calls `Words.Tidy$` twice, and find references is
  asked on `Tidy$` in `words.bas`
- **THEN** the answer holds the declaration and the two calls in `main.bas`

### Requirement: Renaming across modules
Rename of an exported name SHALL change its declaration, its `EXPORT` entry, its uses in the module, and in
every file of the program the part after the dot of each qualified use, each bare import of it and each bare
use. Rename of a module's name SHALL be refused, since it is also the name of its file.

#### Scenario: An exported FUNCTION
- **WHEN** `Tidy$` of module `Words` is renamed to `Clean$`, and a program holds `IMPORT Tidy FROM Words`,
  `PRINT Tidy$(a$)` and `PRINT Words.Tidy$(b$)`
- **THEN** the program's lines become `IMPORT Clean FROM Words`, `PRINT Clean$(a$)` and
  `PRINT Words.Clean$(b$)`, and the module's `EXPORT` line names `Clean`

#### Scenario: A module's name
- **WHEN** rename is asked on `Words` in `IMPORT Words`
- **THEN** the server refuses with a message that says the module's name is its file's name
