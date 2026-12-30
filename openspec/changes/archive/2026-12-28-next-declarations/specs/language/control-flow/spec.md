## ADDED Requirements

### Requirement: A variable belongs to its block in the edition next
In the edition `next`, a variable or array that a `DIM` or `STATIC` declares in a block SHALL be known from there to the
end of that block, and in the blocks inside it. A use below the block, and a declaration of the name there in a block
around it, SHALL be a compile error that names the block and its line. Two blocks of which neither holds the other MAY
declare one name, with any type.

#### Scenario: Two parts of an IF
- **WHEN** a program of `next` holds `DIM x AS LONG` in the `IF` part and `DIM x AS STRING` in the `ELSE` part of one `IF`
- **THEN** it compiles, and each part uses its own `x`

#### Scenario: Used after the block
- **WHEN** a `FOR` on line 2 holds `DIM total AS LONG`, and line 6, below its `NEXT`, is `PRINT total`
- **THEN** the compile fails at line 6 with an error that says `total` is known only inside the `FOR` of line 2

#### Scenario: The name of the surrounding code
- **WHEN** `DIM x AS LONG` stands above an `IF` that holds `DIM x AS LONG`
- **THEN** the compile fails at the second `x`

#### Scenario: Declared again below the block
- **WHEN** an `IF` on line 2 holds `DIM x AS LONG`, and `DIM x AS LONG` stands below its `END IF`
- **THEN** the compile fails at the second `x` with an error that names the `IF` of line 2

#### Scenario: A STATIC in a block
- **WHEN** a SUB that is called three times holds a loop with `STATIC n AS LONG`, `n = n + 1` and `PRINT n`, run once a call
- **THEN** it prints 1, 2 and 3

#### Scenario: The edition qb64pe
- **WHEN** a program of the edition `qb64pe` holds `DIM x AS LONG` in an `IF` and uses `x` below it
- **THEN** it compiles as before this change

### Requirement: What a block is for a declaration
Each of these SHALL be a block of its own: each part of an `IF`, also of an `IF` on one line; the body of a `FOR`, `FOR EACH`,
`DO` and `WHILE`; each `CASE`; and the `TRY`, `CATCH` and `FINALLY` part. The header of a block and the test after `LOOP`
SHALL stand outside its body. The branches of a `$IF` SHALL be no blocks.

#### Scenario: The test after LOOP
- **WHEN** a `DO` of `next` holds `DIM done AS LONG` and ends with `LOOP UNTIL done`
- **THEN** the compile fails at `done` in the `LOOP` line, and the error says to declare it above the `DO`

#### Scenario: A variable of the TRY part
- **WHEN** a `TRY` part holds `DIM f AS LONG` and the `FINALLY` part `CLOSE #f`
- **THEN** the compile fails at `f` in the `FINALLY` part

#### Scenario: A $IF
- **WHEN** a taken `$IF` holds `DIM x AS LONG` and `PRINT x` stands below its `$END IF`
- **THEN** the program compiles

### Requirement: A FOR EACH line that declares its variable
Where `DIMINIT` is on, `FOR EACH name AS type IN source` SHALL declare its variable. It SHALL be known only in the loop,
under the rules of a declared `FOR` counter ("The scope of a declared FOR counter", "Names a declared FOR counter cannot
take"), and SHALL have a type that the loop accepts for a variable declared before it.

#### Scenario: Over a list
- **WHEN** a program holds `FOR EACH n AS LONG IN [3, 1, 2]: PRINT n;: NEXT`
- **THEN** it prints ` 3  1  2 `

#### Scenario: Over an enum
- **WHEN** a program holds `FOR EACH h AS Hue IN Hue: PRINT ENUMNAME$(h): NEXT h`
- **THEN** it prints the name of each member

#### Scenario: Used after the loop
- **WHEN** `PRINT n` stands below that loop over a list
- **THEN** the compile fails there with an error that names the line of the `FOR EACH`

#### Scenario: Another type
- **WHEN** `names` is a `LIST OF STRING` and a line is `FOR EACH n AS LONG IN names`
- **THEN** the compile fails at `n`

#### Scenario: With the extension off
- **WHEN** a file has `COLLECTIONS` on and `DIMINIT` off, and holds `FOR EACH n AS LONG IN items`
- **THEN** the compile fails at that line
