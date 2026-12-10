# Spec Delta

## MODIFIED Requirements

### Requirement: Signature help
The server SHALL answer `textDocument/signatureHelp` at once, from the document's text before the cursor on its
line and the user procedures of the program's last parse. It SHALL find the innermost name followed by an open `(`
that names a built-in function or a user `SUB` or `FUNCTION`; failing that, a statement's first word (after `CALL`
when written) followed by a blank, naming a built-in or user `SUB`. A name with a dot whose first part is an
imported module or its alias, such as `Words.Tidy$` or `Text.Left$`, SHALL name that module's procedure, when no
procedure has the whole name. A user procedure's signature SHALL be its
header's text, each parameter marked; a built-in's SHALL be its hover form, each argument marked when its form is
a plain list. The active parameter SHALL be the count of commas at the call's own level. A statement SHALL start
after a `:` and after the word `THEN` or `ELSE` outside a string. In a string, in a comment, after `REM` and in a
`DATA` statement there SHALL be no signature help. The trigger characters are `(`, `,` and a blank.

#### Scenario: Built-in function
- **WHEN** the text before the cursor is `x$ = LEFT$(a$, `
- **THEN** the signature is `Left$(STRING, LONG) AS STRING` with the second parameter active

#### Scenario: User SUB as a statement
- **WHEN** the program has `SUB greet (who$, times AS INTEGER)` and the text before the cursor is `greet "Ann", `
- **THEN** the signature is the header's text with `times AS INTEGER` active

#### Scenario: After THEN
- **WHEN** the text before the cursor is `IF a THEN CLS 1, `
- **THEN** the signature is the form of `CLS` with the second parameter active

#### Scenario: A module's function
- **WHEN** the program has `IMPORT Text` and the text before the cursor is `PRINT Text.Left$("ab", `
- **THEN** the signature is `FUNCTION Left$ (s AS STRING, n AS LONG)` of the standard module `Text`, with `n AS
  LONG` active

## ADDED Requirements

### Requirement: A standard module in the editor
Completion, hover and signature help SHALL treat a standard module as any imported module. Since no file on disk
holds a standard module, go to definition on one of its names SHALL answer nothing, references SHALL leave out
its places, and a rename of one of its names SHALL be refused, with a message that names the module.

#### Scenario: Completion after the module's name
- **WHEN** the program has `IMPORT Text` and completion is asked after `Text.`
- **THEN** the items are the eleven functions `Text` exports, and not its helper `Bytes$`

#### Scenario: Go to definition
- **WHEN** go to definition is asked on `Count` of `Text.Count`
- **THEN** the answer is empty

#### Scenario: A rename
- **WHEN** a rename of `Count` of `Text.Count` is asked
- **THEN** it is refused: "`Count` is a name of the standard module `Text`, which is part of the compiler"
