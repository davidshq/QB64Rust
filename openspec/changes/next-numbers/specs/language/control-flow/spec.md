## ADDED Requirements

### Requirement: The values of a FOR with a whole-number counter in the edition next
In the edition `next`, the first value and the step of a `FOR` whose counter has an integer type SHALL be whole numbers: one that
may be a fraction SHALL be a compile error, whose message names `\`. The limit MAY be a fraction, and SHALL NOT be rounded:
the body SHALL run while the counter's value is not beyond it. This SHALL hold for a limit that the counter's type does not
hold, and for every value of an `_UNSIGNED _INTEGER64` counter.

#### Scenario: A limit with a fraction
- **WHEN** `FOR i AS LONG = 1 TO 7 / 2: PRINT i;: NEXT` runs
- **THEN** it prints ` 1  2  3 `

#### Scenario: Counting down to a fraction
- **WHEN** `FOR i AS LONG = 3 TO .5 STEP -1: PRINT i;: NEXT` runs
- **THEN** it prints ` 3  2  1 `

#### Scenario: A limit below an unsigned counter
- **WHEN** `v` is an `_UNSIGNED _INTEGER64` and `FOR v = 0 TO -1: PRINT v;: NEXT` runs
- **THEN** nothing is printed, and no error is raised

#### Scenario: A step that is a fraction
- **WHEN** a line is `FOR i AS LONG = 1 TO 10 STEP .5` or `FOR i AS LONG = 1 TO 10 STEP n / 2`
- **THEN** the compile fails at the step, and the error names `\`

#### Scenario: A counter with a fraction
- **WHEN** `FOR s AS DOUBLE = 0 TO 1 STEP .25: PRINT s;: NEXT` runs
- **THEN** it prints ` 0  .25  .5  .75  1 `

### Requirement: A FOR step of zero in the edition next
In the edition `next`, a step of 0 SHALL raise error 5 at the `FOR` line, whatever the counter's type, and the body SHALL NOT run.

#### Scenario: A step from a variable
- **WHEN** `n` is 0 and `FOR i AS LONG = 1 TO 3 STEP n` runs in a `TRY` part
- **THEN** `ERR` is 5 in the `CATCH` part, and the body has not run

### Requirement: A FOR that ends at its counter's largest value in the edition next
In the edition `next`, a `FOR` SHALL end without an error when the counter's next value does not fit its type. The counter SHALL then
keep its last value. When the next value fits, the counter SHALL hold it after the loop.

#### Scenario: Up to 255
- **WHEN** `b` is an `_UNSIGNED _BYTE` and `FOR b = 250 TO 255: PRINT b;: NEXT: PRINT b` runs
- **THEN** it prints ` 250  251  252  253  254  255  255 `

#### Scenario: Down to 0
- **WHEN** `u` is an `_UNSIGNED INTEGER` and `FOR u = 2 TO 0 STEP -1: PRINT u;: NEXT: PRINT u` runs
- **THEN** it prints ` 2  1  0  0 `

#### Scenario: The largest _INTEGER64
- **WHEN** `FOR q = 9223372036854775800 TO 9223372036854775807 STEP 5` runs with `q` an `_INTEGER64`
- **THEN** the body runs twice, and the loop ends

#### Scenario: The largest _UNSIGNED _INTEGER64
- **WHEN** `FOR v = 18446744073709551613 TO 18446744073709551615: PRINT v;: NEXT` runs with `v` an `_UNSIGNED _INTEGER64`
- **THEN** it prints ` 18446744073709551613  18446744073709551614  18446744073709551615 `, and the loop ends

#### Scenario: The largest SINGLE
- **WHEN** `s` is a `SINGLE` and `FOR s = 3E+38 TO 3.4E+38 STEP 1E+38: NEXT: PRINT s` runs
- **THEN** it prints ` 3E+38 `, and no error is raised

#### Scenario: Any other loop
- **WHEN** `FOR i = 1 TO 3: NEXT: PRINT i` runs with `i` a `LONG`
- **THEN** it prints ` 4 `
