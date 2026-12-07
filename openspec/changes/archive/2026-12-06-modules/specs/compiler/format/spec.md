# Spec Delta

## ADDED Requirements

### Requirement: Layout of MODULE, EXPORT and IMPORT lines
In a file with `MODULES` or `_MODULES` on (spec `compiler/extensions`), the words `MODULE`, `EXPORT`,
`IMPORT`, `AS` and `FROM` of these statements SHALL follow the keyword settings, written `Module`, `Export`,
`Import`, `As` and `From` in CamelCase. A comma in a list SHALL be followed by one blank. The lines SHALL
stand at the left margin.

#### Scenario: A module's head with the defaults
- **WHEN** a module file holds `module words`, `export tidy,pad` and `import lists as l` with leading blanks,
  and is formatted with no setting
- **THEN** the lines are `Module words`, `Export tidy, pad` and `Import lists As l`, each at the left margin

#### Scenario: Bare names and a file
- **WHEN** a program holds `import tidy , pad from words` and `import words from "lib/words.bas"`
- **THEN** the lines are `Import tidy, pad From words` and `Import words From "lib/words.bas"`

#### Scenario: The feature is off
- **WHEN** a file with no `$EXTENSIONS` line holds `import = 3`
- **THEN** `import` is written as the variable's name, not as a keyword

### Requirement: Module names spelled as declared
A module's name SHALL be spelled as its `MODULE` line spells it, in every `IMPORT` line and before the dot
of every qualified name. An exported name SHALL be spelled as its module declares it, after the dot and in a
bare import. An alias SHALL be spelled as its `IMPORT` line spells it.

#### Scenario: A qualified call
- **WHEN** `words.bas` holds `MODULE Words` and `FUNCTION Tidy$`, and a program holds `import words` and
  `print WORDS.tidy$(a$)`
- **THEN** the program's lines are written `Import Words` and `Print Words.Tidy$(a$)`
