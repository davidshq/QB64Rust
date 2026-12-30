## MODIFIED Requirements

### Requirement: How a FOR EACH loop is closed and left
A `FOR EACH` loop SHALL be closed by `NEXT`, by `NEXT` and its variable, or by a list of `NEXT`
variables, by the rules for `FOR`. `_CONTINUE` SHALL go on with the next member, and `EXIT FOR` and `GOTO`
SHALL leave it as they leave a `FOR`. When the loop ends after its last pass, the variable SHALL hold the
last member, also if the body changed it. After `EXIT FOR` or a `GOTO` out, it SHALL keep the value it has
there.
In the edition `next` the variable SHALL instead hold after the last pass what the body left in it, as after a loop
over a list.

#### Scenario: NEXT with the variable
- **WHEN** `c` is declared `AS Hue` and a program holds `FOR EACH c IN Hue: PRINT c: NEXT c`
- **THEN** the program compiles and prints each member

#### Scenario: NEXT with another variable
- **WHEN** a line is `FOR EACH c IN Hue: NEXT d`
- **THEN** the compile fails with the error that `FOR c = 1 TO 2: NEXT d` gives

#### Scenario: A NEXT list
- **WHEN** a program holds `FOR i = 1 TO 2: FOR EACH c IN Hue: PRINT i; c: NEXT c, i`
- **THEN** the program compiles and runs the inner loop once for each `i`

#### Scenario: _CONTINUE
- **WHEN** `ENUM Hue` has `Red`, `Green` and `Blue`, and a program holds
  `FOR EACH c IN Hue: IF c = Hue.Green THEN _CONTINUE` and then `PRINT c: NEXT`
- **THEN** it prints `Red` and `Blue`

#### Scenario: After the last pass
- **WHEN** `FOR EACH c IN Hue: NEXT` runs and is followed by `PRINT c`
- **THEN** it prints `Blue`, the last member

#### Scenario: After EXIT FOR
- **WHEN** a program holds `FOR EACH c IN Hue: IF c = Hue.Green THEN EXIT FOR` and then `NEXT: PRINT c`
- **THEN** it prints `Green`

#### Scenario: Changed by the body, in next
- **WHEN** a program of `next` holds `FOR EACH c IN Hue: c = Hue.Red: NEXT` and then `PRINT c`
- **THEN** it prints `Red`; in the edition `qb64pe` it prints `Blue`
