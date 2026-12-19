# testing/language-specification Specification

## Purpose

A specification of the language of the edition `next`: a formal grammar of its syntax, and numbered rules for what
the grammar cannot say. Checks hold the grammar to the parser, and each rule to its source and its test.

## Requirements

### Requirement: What the specification covers
`docs\specification\` SHALL specify the language of a file built with `edition = "next"` and no other setting. Its
first page SHALL say that it is not for learning the language, link to the tutorial and the reference, and list
which chapters are written. It SHALL specify the core language. For a built-in statement or function it SHALL point
to the language reference.

#### Scenario: A reader looks for a library statement
- **WHEN** a reader looks up `LINE (0, 0)-(9, 9)` in the grammar
- **THEN** the grammar names it as a library statement, and points to the reference's page for its form

#### Scenario: A chapter that is not written
- **WHEN** a chapter of the plan has no file and a reader opens the first page
- **THEN** it shows that the chapter is planned and not written

### Requirement: The appendixes
The first page SHALL list every rule that stands under Not fixed, with its text. `appendix-qb64pe.md` SHALL list where
the edition `qb64pe` differs from the specification, each difference with the rule it differs from, and SHALL hold no
rule of its own. `grammar.md` SHALL be the collected grammar.

#### Scenario: A limit of the implementation
- **WHEN** a chapter gains a rule under Not fixed and `render` runs
- **THEN** the first page lists that rule's name, its chapter and its text

### Requirement: The form of a section
A section of a chapter SHALL use only these headings, in this order, and leave out those it does not need: Syntax,
Examples, Semantics, Exceptions, Not fixed, Remarks. Semantics SHALL hold what the compiler must reject and what a
program does. Exceptions SHALL hold each run-time error with its number. Not fixed SHALL hold what is
implementation-defined or undefined. Examples and Remarks SHALL hold no rule.

#### Scenario: A run-time error
- **WHEN** the section on results says what `1 \ 0` does
- **THEN** error 11 is a rule under Exceptions

### Requirement: Numbered rules
Every statement of the specification that a program or a compiler can break SHALL be a rule with a name of the form
`<chapter>.<section>.<number>`, such as `expr.prec.2`. A name SHALL NOT be used for two rules, and the name of a rule
that is removed SHALL NOT be used again.

#### Scenario: A rule is removed
- **WHEN** `expr.form.3` is removed in a later change
- **THEN** its name stands in the list of retired names, and a new rule of that section gets another number

### Requirement: The source and the test of a rule
Each rule SHALL name at least one source in this repository: a requirement of a spec under `openspec\specs\`, a
divergence row, or a file. Each rule SHALL name a test that fails when the compiler breaks the rule, or say that it
has none.

#### Scenario: A rule that only the code states
- **WHEN** no requirement states that `NOT` binds looser than `=`
- **THEN** the rule names the parser's file as its source

### Requirement: Open behaviors are marked
A rule that describes a behavior waiting for a ruling SHALL describe what the compiler does today and SHALL be
marked as open, with the name of its question. The first page SHALL list the open rules.

#### Scenario: Division by zero
- **WHEN** the question Q7 of `studies\67` has no ruling
- **THEN** the rule on `1 / 0` says that the result is infinity, and is marked open with Q7

### Requirement: The grammar
`docs\specification\grammar.md` SHALL hold the syntax of the core language in EBNF, in the notation that chapter 1
defines: the tokens in terms of characters, and the statements, blocks, declarations and expressions in terms of
tokens. Every name a production uses SHALL be defined, and every production SHALL be reached from the production of
a source file or of a token. The syntax shown in a chapter SHALL be the grammar's own text.

#### Scenario: A chapter shows its syntax
- **WHEN** the production `Expression` is changed in `grammar.md` and chapter 7 is not refreshed
- **THEN** the specification's check fails and names chapter 7

#### Scenario: A name that is not defined
- **WHEN** a production uses `CaseItem` and no production defines it
- **THEN** the grammar's test fails and names `CaseItem` and the production that uses it

### Requirement: The grammar agrees with the parser
A test SHALL read the repository's test programs as files of the edition `next`, and broken copies of them, and
SHALL fail when the grammar accepts a program that the parser rejects, or the other way round. A failure SHALL name
the program, the line where the grammar stopped or the parser's first error, and how to repeat it.

#### Scenario: The parser learns a form
- **WHEN** a change makes the parser accept a new statement, a test program uses it, and `grammar.md` is not edited
- **THEN** the test fails and names that program and the line of the statement

#### Scenario: A form that should be rejected
- **WHEN** a broken copy of a program holds `x = 5 *`
- **THEN** the grammar and the parser both reject it

#### Scenario: An old program
- **WHEN** a program of the corpus uses a form that `next` has taken out, and the parser rejects it there
- **THEN** the grammar rejects it too

### Requirement: What the grammar's test leaves out
The test SHALL leave out the code a `$IF` leaves out, metacommand lines, programs that include a file, programs
whose `$EXTENSIONS` line spells `_ENUM` or `_MODULES` and so reserves other words than `next`, and the inside of a
library statement. It SHALL fail when fewer programs were compared, accepted or rejected than the
numbers it states.

#### Scenario: A folder of programs is renamed
- **WHEN** the test finds only half of the programs it read before
- **THEN** it fails and gives the number found and the least number

#### Scenario: A library statement
- **WHEN** a program holds `LINE (0, 0)-(9, 9), , BF`
- **THEN** the test takes it as one library statement and does not judge its form

### Requirement: Known differences
A difference between the grammar and the parser that is meant SHALL be a line of one list. The line SHALL name the
rule of the specification that states what the grammar cannot, or say that the rule's chapter is not written. The
test SHALL fail on a line that no longer matches any difference, and on a line that says a chapter is not written
when that chapter's file exists.

#### Scenario: A limit of the parser
- **WHEN** a program nests an expression deeper than the parser's limit, and the parser rejects it
- **THEN** the list's line for it names `expr.form.3`, and the test passes

#### Scenario: A chapter is written
- **WHEN** chapter 10 is written and a line of the list still says `chapter 10 not written`
- **THEN** the test fails and names the line

#### Scenario: A line left behind
- **WHEN** the parser changes and a line of the list matches nothing
- **THEN** the test fails and names the line

### Requirement: The specification check
`tools\specification\specification.py --check` SHALL be a step of `just quick`. It SHALL fail, naming the file and
the rule, when a rule's name is used twice, is retired or has the wrong form; when a rule names no source, or one
that does not exist; and when a rule names a test that does not exist, or neither names one nor says that it has
none. It SHALL print the number of rules, of rules without a test and of open rules.

#### Scenario: A requirement is renamed
- **WHEN** a rule names the requirement "Order of operands", and the spec's requirement gets another title
- **THEN** the check fails and names the rule and the requirement

#### Scenario: A rule without a test
- **WHEN** a rule says that it has no test
- **THEN** the check passes and counts it among the rules without a test

### Requirement: The check of the pages
The same check SHALL fail, naming the file and the cause, when a heading is unknown or out of order, when a syntax
shown in a chapter differs from the grammar, when a list on the first page differs from the chapters, when the text of
a chapter, the first page or the appendix names a rule that no chapter holds, or when a link leads nowhere.

#### Scenario: An unknown heading
- **WHEN** a section of chapter 7 has the heading "Legality rules"
- **THEN** the check fails and names the chapter and the heading
