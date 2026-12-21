# language/shared-records Specification

## Purpose

Shared records, behind the extension `REFTYPES`: a `REF TYPE` block, whose records are shared and not copied; `NEW`,
which makes one; `NOTHING` and the test a field of such a value needs; and how long a record lives.

## Requirements

### Requirement: The REF TYPE block
In a file with `REFTYPES` on (spec `compiler/extensions`), a block `REF TYPE name … END TYPE` SHALL declare a
shared record type. Its fields SHALL be written as a `TYPE`'s members are, and a field SHALL be of any type a
variable may have: a number, a `STRING`, a `TYPE`, an enum, a list, a map, or a shared record type. A field
SHALL NOT be an array; a list takes that place. Nor SHALL it be a `_BIT`, as a `TYPE`'s member and a list's item
may not. The program's shared record types SHALL be known before its
statements, so two types may name each other in either order. A `REF TYPE` and a `TYPE` SHALL NOT share a
name.

#### Scenario: Two types that name each other
- **WHEN** a program declares `REF TYPE City` with a field `army AS Army OR NOTHING`, then `REF TYPE Army`
  with a field `location AS City`
- **THEN** it compiles

#### Scenario: A field of every kind
- **WHEN** a `REF TYPE City` holds `name AS STRING`, `place AS Position` (a `TYPE`), `roads AS LIST OF City`
  and `owner AS Side` (a `REF TYPE`)
- **THEN** it compiles

#### Scenario: An array field
- **WHEN** a `REF TYPE` holds `scores(10) AS LONG`
- **THEN** the compile fails at that field with an error that says to use a `LIST OF LONG`

#### Scenario: With the feature off
- **WHEN** a file without `REFTYPES` holds `REF TYPE City`
- **THEN** the compile fails at that line with an error that names `$EXTENSIONS:REFTYPES`

### Requirement: Making a record with NEW
`NEW name(field = value, …)` SHALL make a new record of the shared type `name` and give a reference to it.
Fields SHALL be given by name, in any order, each at most once. A field left out SHALL get its zero value, as a
`TYPE`'s member does: 0, an empty string, an empty list or map, a `TYPE` of zeros, or `NOTHING` for a field
declared `OR NOTHING`. `NEW name` with no parentheses SHALL make a record whose fields all take their zero
value.

#### Scenario: Named fields
- **WHEN** a program holds `DIM s AS Side = NEW Side(cash = 500, name = "Rebels")` and
  `PRINT s.name; s.cash`
- **THEN** it prints `Rebels 500`

#### Scenario: A field left out
- **WHEN** `Side` has a field `is_computer AS INTEGER` and a program holds
  `DIM s AS Side = NEW Side(name = "Union")` and `PRINT s.is_computer`
- **THEN** it prints ` 0`

#### Scenario: A field that is not there
- **WHEN** a line is `DIM s AS Side = NEW Side(gold = 5)` and `Side` has no field `gold`
- **THEN** the compile fails at `gold`

#### Scenario: A field given twice
- **WHEN** a line is `DIM s AS Side = NEW Side(cash = 1, cash = 2)`
- **THEN** the compile fails at the second `cash`

### Requirement: A field that must refer to a record
A field whose type is a shared record type without `OR NOTHING` SHALL have no zero value. Leaving it out of a
`NEW` SHALL be a compile error that names the field. Two or more shared record types whose fields of that kind
form a circle (`City` must have an `Army` and `Army` must have a `City`) SHALL be a compile error at the first
of their `REF TYPE` lines, which says that neither can be made first and to write `OR NOTHING` on one of the
fields.

#### Scenario: A field left out
- **WHEN** `City` has `owner AS Side` and a line is `DIM c AS City = NEW City(name = "Richmond")`
- **THEN** the compile fails at that line with an error that names `owner`

#### Scenario: Neither can be made first
- **WHEN** `REF TYPE City` holds `army AS Army` and `REF TYPE Army` holds `location AS City`
- **THEN** the compile fails at `REF TYPE City` with an error that says to write `OR NOTHING` on one of the
  two fields

### Requirement: A reference that may be NOTHING
`type OR NOTHING`, where `type` is a shared record type, SHALL be a type after `AS` wherever the type itself
may stand. A value of that type SHALL refer to a record or be `NOTHING`, and a new variable, field or element
of it SHALL start as `NOTHING`. A value of a shared record type without `OR NOTHING` SHALL always refer to a
record. `NOTHING` SHALL be a value that may be stored into a place declared `OR NOTHING`, and storing it into
any other place SHALL be a compile error. A value declared `OR NOTHING` may be stored, passed or returned where
a record must be when a test shows that it is not `NOTHING` there (requirement "A dot on a value that may be
NOTHING needs a test"), and SHALL be a compile error without one. `OR NOTHING` after any type that is not a
shared record type SHALL be a compile error.

#### Scenario: Starts as NOTHING
- **WHEN** a program holds `DIM a AS Army OR NOTHING` and `PRINT a = NOTHING`
- **THEN** it prints `-1`

#### Scenario: NOTHING where a record must be
- **WHEN** `c` is declared `AS City` and a line is `c = NOTHING`
- **THEN** the compile fails at that line

#### Scenario: A tested value where a record must be
- **WHEN** `c` is declared `AS City` and `w` is declared `AS City OR NOTHING`, and a program holds
  `IF w <> NOTHING THEN c = w` and, after it, `c = w`
- **THEN** the compile fails at the second `w` only, with an error that shows `IF w <> NOTHING THEN`

#### Scenario: A number type
- **WHEN** a line is `DIM n AS LONG OR NOTHING`
- **THEN** the compile fails at that line

### Requirement: Where a shared record type may stand
A shared record type SHALL be a type after `AS` in `DIM`, `DIM SHARED`, `STATIC`, `SHARED`, a parameter, a
field, a `TYPE` member, an item or value type of a list or a map, an array's element type and a FUNCTION's
result. A variable of a shared record type without `OR NOTHING` SHALL be declared with its value (`DIM c AS
City = …`); without one it SHALL be a compile error, which names `$EXTENSIONS:DIMINIT` when that feature is
off. An array's elements and a `TYPE`'s member of a shared record type SHALL be declared `OR NOTHING`, since
they start with zero values. A list and a map SHALL take a shared record type as their item type without `OR
NOTHING`, since they start empty.

#### Scenario: A variable without a value
- **WHEN** a line is `DIM c AS City`
- **THEN** the compile fails at that line with an error that shows `DIM c AS City = NEW City(…)` and
  `DIM c AS City OR NOTHING`

#### Scenario: An array
- **WHEN** a line is `DIM cities(40) AS City`
- **THEN** the compile fails at that line with an error that says to write `AS City OR NOTHING`, or to use a
  `LIST OF City`

#### Scenario: A list
- **WHEN** a program holds `DIM cities AS LIST OF City` and `PRINT cities.Count`
- **THEN** it prints ` 0`

#### Scenario: A TYPE's member
- **WHEN** a `TYPE Order` holds `destination AS City`
- **THEN** the compile fails at that member with an error that says to write `AS City OR NOTHING`

### Requirement: Assignment shares the record
Assigning a value of a shared record type SHALL copy the reference and SHALL NOT copy the record's fields:
both places SHALL then refer to the same record. Copying a list, a map or a `TYPE` that holds references SHALL
copy the references, so both copies refer to the same records. `FOR EACH` over a list of shared records SHALL
give each record itself. There SHALL be no built-in copy of a shared record.

#### Scenario: Two names, one army
- **WHEN** a program holds `DIM a AS Army = NEW Army(…, supply = 10)`, `DIM b AS Army = a`, `b.supply = 3`
  and `PRINT a.supply`
- **THEN** it prints ` 3`

#### Scenario: A copied list holds the same records
- **WHEN** `l1` is a `LIST OF Army` holding one army, a program holds `l2 = l1`, `l2[0].supply = 0`, and
  `PRINT l1[0].supply; l1.Count; l2.Count`, and then `l2.Add NEW Army(…)` and `PRINT l1.Count`
- **THEN** it prints ` 0  1  1` and then ` 1`

#### Scenario: FOR EACH changes the record
- **WHEN** a program holds `FOR EACH a IN armies: a.supply = 0: NEXT` and then prints each army's supply
- **THEN** each supply is 0

### Requirement: Comparing references
`=` and `<>` between two values of the same shared record type, or between one and `NOTHING`, SHALL ask
whether they refer to the same record, giving -1 or 0. Records with equal fields SHALL NOT be equal. `<`,
`>`, `<=` and `>=` between references SHALL be compile errors. `=` between values of two different shared
record types SHALL be a compile error.

#### Scenario: Equal fields, two records
- **WHEN** a program makes two sides with `NEW Side(name = "A")` into `s` and `t` and holds `PRINT s = t`
- **THEN** it prints ` 0`

#### Scenario: The same record
- **WHEN** a program holds `DIM t AS Side = s` and `PRINT s = t`
- **THEN** it prints `-1`

### Requirement: Passing a shared record
A shared record passed to a SUB or FUNCTION SHALL be the caller's record: what the procedure does to its
fields, the caller SHALL see, with no mark at the call. Where `PARAMS` is on, the parameter SHALL hold a copy
of the reference, so a procedure that assigns another record to its parameter SHALL leave the caller's
variable as it was, unless the parameter and the argument are marked `BYREF`. Where `PARAMS` is off, the
argument SHALL be passed as any other is in that file. An army passed where a city is expected SHALL be a
compile error.

#### Scenario: The SUB changes the city
- **WHEN** `SUB Hold (c AS City)` holds `c.name = "Held"` and a program holds `Hold r` and `PRINT r.name`
- **THEN** it prints `Held`

#### Scenario: Another record for the parameter
- **WHEN** `PARAMS` is on, `SUB Swap (c AS City)` holds `c = other`, and a program holds `Swap r` and
  `PRINT r = other`
- **THEN** it prints ` 0`

#### Scenario: BYREF
- **WHEN** `PARAMS` is on, `SUB Swap (BYREF c AS City)` holds `c = other`, and a program holds
  `Swap BYREF r` and `PRINT r = other`
- **THEN** it prints `-1`

#### Scenario: The wrong type
- **WHEN** `SUB Hold (c AS City)` and a line is `Hold lee`, where `lee` is an `Army`
- **THEN** the compile fails at `lee`

### Requirement: A dot on a value that may be NOTHING needs a test
Reading or storing a field through a value declared `OR NOTHING` SHALL be a compile error unless the value is
known not to be `NOTHING` at that point. The error SHALL show the `IF` to write. A test SHALL be of a variable or
of a dotted name (`c.army`). An element of an array and a FUNCTION's result have no name to test: the error SHALL
say to store the value in a variable first. A test SHALL count:

- in the `THEN` part of `IF x <> NOTHING`, and in the `ELSE` and `ELSEIF` parts of `IF x = NOTHING`;
- after an `IF x = NOTHING THEN` whose part always leaves (`EXIT SUB`, `EXIT FUNCTION`, `EXIT DO`, `EXIT FOR`,
  `_CONTINUE`, `RETURN`, `GOTO`, `END`, `SYSTEM`) or gives `x` a record;
- in the body of `DO WHILE x <> NOTHING`, of `DO UNTIL x = NOTHING` and of `WHILE x <> NOTHING`, and after a loop
  that only such a test or an `EXIT` with `x` known leaves;
- on the right of `_ANDALSO` whose left side is such a test, and in the part an `IF` with that condition runs; on
  the right of `_ORELSE` whose left side is `x = NOTHING`, and in the `ELSE` part of such an `IF`;
- in `IF NOT x = NOTHING` as in `IF x <> NOTHING`.

An assignment to a variable or dotted name of a value that is never `NOTHING` (`w = NEW City`, `w = c` where `c` is
declared `AS City`), or that is itself known not to be, SHALL count as a test of that name. So does each pass of
a `FOR EACH` over a list of records for its variable.

A test SHALL stop counting at a line that assigns to the variable it tested or to any part of its dotted name
(`c` or `c.army`), where that variable is passed `BYREF` (or at all where `PARAMS` is off), at a label, at a
`GOSUB` and at `CLEAR`. In a loop it SHALL stop counting at the top of each pass when any line of the loop does
so. `AND` and `OR` SHALL NOT be tests: `IF c.army <> NOTHING AND c.army.supply > 0` SHALL be a compile error that
says to write `_ANDALSO`, or one `IF` inside the other.

#### Scenario: A dotted name tested
- **WHEN** a SUB holds `IF c.army <> NOTHING THEN c.army.supply -= 1`
- **THEN** it compiles

#### Scenario: No test
- **WHEN** a SUB holds `c.army.supply -= 1` with no test before it
- **THEN** the compile fails at `c.army.supply` with an error that shows `IF c.army <> NOTHING THEN`

#### Scenario: A test that leaves
- **WHEN** a SUB holds `IF c.army = NOTHING THEN EXIT SUB` and below it `PRINT c.army.name`
- **THEN** it compiles

#### Scenario: Walking up a tree
- **WHEN** a program holds `DIM w AS Pane OR NOTHING = start`, then
  `DO WHILE w <> NOTHING: PRINT w.title: w = w.parent: LOOP`
- **THEN** it compiles and prints each title up to the top

#### Scenario: An assignment ends the test
- **WHEN** inside `IF c.army <> NOTHING THEN` a line is `c.army = NOTHING`, and a later line in the same part
  is `PRINT c.army.name`
- **THEN** the compile fails at the later line

#### Scenario: A pass that empties the variable
- **WHEN** inside `IF w <> NOTHING THEN` a program holds `DO: PRINT w.title: w = w.parent: LOOP UNTIL n > 3`
- **THEN** the compile fails at `w.title`, since the second pass may have `NOTHING`

#### Scenario: A new record
- **WHEN** a program holds `DIM w AS Pane OR NOTHING`, `w = NEW Pane(title = "a")` and `PRINT w.title`
- **THEN** it compiles and prints `a`

#### Scenario: An element of an array
- **WHEN** a line is `IF cities(1) <> NOTHING THEN PRINT cities(1).name`
- **THEN** the compile fails at `cities(1).name` with an error that says to store it in a variable first

#### Scenario: AND
- **WHEN** a line is `IF c.army <> NOTHING AND c.army.supply > 0 THEN PRINT "ok"`
- **THEN** the compile fails at that line with an error that names `_ANDALSO`

### Requirement: The check at run time
Every use of a field through a reference SHALL check that the reference is not `NOTHING`. A reference that
is `NOTHING` there SHALL raise error 91, "Object variable not set", at that line, which `ON ERROR` may handle
as any other error. The use SHALL NOT read or write any memory: a read SHALL give the field's zero value, and
a store SHALL do nothing. This check SHALL stand behind the compile-time test, which a SUB called inside the
`IF`, or an event handler that runs between statements, can make untrue.

#### Scenario: A SUB inside the test
- **WHEN** a program holds `IF c.army <> NOTHING THEN Disband c: PRINT c.army.name`, where `Disband` sets
  `c.army = NOTHING`
- **THEN** the program stops with error 91 at that line

#### Scenario: Handled
- **WHEN** the same program has `ON ERROR GOTO handler`, and the handler prints `ERR` and does `RESUME NEXT`
- **THEN** it prints ` 91`, and the program goes on

### Requirement: A failed read of a reference
A read that fails under `ON ERROR` with `RESUME NEXT` and that would give a shared record, such as a list's
index that is not there (`cities[99]`), SHALL give `NOTHING` there, also where the type may not be
`NOTHING`. A FUNCTION whose result is a shared record type without `OR NOTHING`, and that ends without giving
one, SHALL raise error 91 at the call. A later use of such a value SHALL raise error 91, as in "The check at
run time".

#### Scenario: An index that is not there
- **WHEN** `cities` holds two cities, `c` is declared `AS City`, `ON ERROR GOTO h` with `h: PRINT ERR: RESUME
  NEXT`, and two lines are `c = cities[99]` and `PRINT c.name`
- **THEN** it prints ` 9`, then ` 91`

#### Scenario: A FUNCTION that gives nothing
- **WHEN** `FUNCTION Capital (s AS Side) RETURNS City` ends without `RETURN`, and a line is
  `PRINT Capital(s).name`
- **THEN** the program stops with error 91 at that line

### Requirement: The life of a record
A program SHALL never free a shared record itself. A record SHALL be freed once no variable, element, field,
item or value of the running statement that the program can reach refers to it. Freeing a record SHALL release
its strings, lists and maps and its references to other records. Freeing a long chain SHALL NOT run out of
stack. A SUB that raises an error which a handler ends with `RESUME label` is never left, so its strings and lists
stay, and its references with them: what they refer to SHALL NOT be freed.

#### Scenario: A record no longer used
- **WHEN** a SUB holds `DIM s AS Side = NEW Side(name = "A")` and is called 100,000 times, and the program
  then prints the count of live records
- **THEN** it prints ` 0`

#### Scenario: A long chain
- **WHEN** a program builds a chain of 1,000,000 records, each referring to the next, and drops its first
  record
- **THEN** the chain is freed, and the program goes on

### Requirement: Circles of records are freed
Records that refer to each other in a circle, directly or through a list, a map or a `TYPE`, SHALL be freed
by a collection once nothing else the program can reach refers to any of them. A collection SHALL run on its
own while the program runs. A verification program SHALL be able to run one, and to read the count of live
records, through a library header, as it reads the count of live list items; neither SHALL be part of the
language.

#### Scenario: A circle is freed
- **WHEN** a SUB makes a city and an army that refer to each other in local variables, is called 100,000
  times, and the program then runs a collection and prints the count of live records
- **THEN** it prints ` 0`

#### Scenario: A circle through a list
- **WHEN** a `REF TYPE Pane` holds `parent AS Pane OR NOTHING` and `children AS LIST OF Pane`, a program
  builds a tree of 1,000 panes, then sets its only variable that holds the root to `NOTHING`
- **THEN** after the next collection the count of live records is 0

#### Scenario: The collector runs on its own
- **WHEN** the SUB of "A circle is freed" is called 1,000,000 times, and the program never runs a collection
  itself
- **THEN** the count of live records stays below a bound that does not grow with the number of calls

### Requirement: What a reference is refused for
A value of a shared record type, and a `TYPE`, list, map or array that holds one at any depth, SHALL be a
compile error in `PRINT`, `PRINT #`, `WRITE`, `WRITE #`, `INPUT`, `GET`, `PUT`, `LEN`, `_MEM`, `VARPTR`,
`VARSEG`, `SADD`, `COMMON`, `FIELD`, `_ARRAYCOPY`, and a parameter or result of `DECLARE LIBRARY`. A reference SHALL
be one too wherever a number or a string is taken: in arithmetic, as a condition, as an argument of a built-in, as
a part of `_IIF`, and `Sort` of a list of them. Where a number or a string is taken, the message SHALL say to name
a field (`c.name`); where the bytes of the value are taken, that a reference has no meaning outside the running
program. `SWAP` of two variables of the same type SHALL be accepted.

#### Scenario: PUT of a record that holds a reference
- **WHEN** a `TYPE Order` holds `destination AS City OR NOTHING` and a line is `PUT #1, , o`
- **THEN** the compile fails at `o`

#### Scenario: PRINT of a reference
- **WHEN** a line is `PRINT c`, where `c` is a `City`
- **THEN** the compile fails at `c`

### Requirement: Shared records with the feature off
In a file with `REFTYPES` off, nothing of this spec SHALL be read: `REF`, `NEW` and `NOTHING` SHALL be
ordinary names, and a program that compiles today SHALL compile to the same C++. A file with `REFTYPES` off
that names a shared record type of a module file with it on, or reads or sets a field of such a record, SHALL
be a compile error at that place, which names `$EXTENSIONS:REFTYPES`.

#### Scenario: A module's shared type in a file with the feature off
- **WHEN** the module `World` exports the `REF TYPE` `City`, and a file with only `MODULES` on holds
  `DIM c AS World.City`
- **THEN** the compile fails at `World.City` with an error that names `$EXTENSIONS:REFTYPES`

#### Scenario: A variable named nothing
- **WHEN** a file without `REFTYPES` holds `nothing = 3: PRINT nothing`
- **THEN** it compiles and prints ` 3`
