# 10. Control flow

A program runs its statements in the order of the text, from the first statement of the main module. The statements of
this chapter change that order. Calls of procedures are in chapter 11, and what an error does in chapter 14.

A *condition* is a number that counts as true when it is not 0 (section 6.3).

## 10.1 IF

### Syntax

<!-- grammar: IfBlock LineIf LineStatements -->
```ebnf
IfBlock        = "IF" Expression "THEN" newline LinePrefix Body
                 { "ELSEIF" Expression "THEN" Body } [ "ELSE" Body ] ( "END" "IF" | "ENDIF" ) .
LineIf         = "IF" Expression ( "THEN" ( LineStatements [ "ELSE" [ LineStatements ] ] | "ELSE" [ LineStatements ]
                                          | "REM" )
                                 | "GOTO" JumpTarget { ":" [ Statement ] } [ "ELSE" [ LineStatements ] ] ) .
LineStatements = ( number | Statement | ":" [ Statement ] ) { ":" [ Statement ] } .
```
<!-- end grammar -->

### Examples

```qb64
IF n = 0 THEN
    PRINT "none"
ELSEIF n = 1 THEN
    PRINT "one"
ELSE
    PRINT "many"
END IF

IF n > 9 THEN PRINT "big": n = 9 ELSE PRINT "small"
```

### Semantics

- `flow.if.1` An `IF` whose `THEN` is the last word of its line, but for a comment that starts with `'`, is a block. Any
  other `IF` is a single-line `IF`, also when a comment that starts with `REM` follows the `THEN`.
  <!-- src: crates\syntax\src\parser\blocks.rs -->
  <!-- test: tests\frontend\blocks_if; crates\syntax\tests\it\parser.rs -->
- `flow.if.2` A block evaluates its conditions in order, up to the first that is true, and runs the statements below that
  one. With none true, it runs those below `ELSE`, if there is one.
  <!-- src: language/control-flow "IF" -->
  <!-- test: tests\corpus\slice\s13_if; tests\frontend\lower_if -->
- `flow.if.3` In a single-line `IF`, every statement between `THEN` and `ELSE` belongs to the true part, and every
  statement after `ELSE`, up to the end of the line, to the other. An `ELSE` belongs to the nearest `IF` before it on
  the line that has none.
  <!-- src: language/control-flow "IF" -->
  <!-- test: tests\corpus\slice\s13_if -->
- `flow.if.4` A number right after `THEN` or `ELSE` in a single-line `IF` is a jump to the line of that number.
  `IF c GOTO label` is `IF c THEN GOTO label`.
  <!-- src: language/control-flow "Line numbers as jump targets"; language/control-flow "IF" -->
  <!-- test: verification\v54_x13_if_goto; tests\frontend\line_numbers -->
- `flow.if.5` A block that starts in a single-line `IF` ends on the same line, before the `IF`'s `ELSE` if it started in
  the true part.
  <!-- src: language/control-flow "IF"; crates\syntax\src\parser\blocks.rs -->
  <!-- test: crates\syntax\tests\it\parser.rs; verification\v17_b_elseif -->

## 10.2 FOR

### Syntax

<!-- grammar: ForBlock ForChain ForHeader -->
```ebnf
ForBlock  = ForHeader Separator Body "NEXT" [ name ]
          | ForHeader Separator Body ForChain "," name .
ForChain  = ForHeader Separator Body "NEXT" name
          | ForHeader Separator Body ForChain "," name .
ForHeader = "FOR" name [ Arguments ] [ "AS" Type ] "=" Expression "TO" Expression [ "STEP" Expression ]
          | "FOR" "EACH" name [ "AS" Type ] "IN" Expression .
```
<!-- end grammar -->

### Examples

```qb64
FOR i AS LONG = 10 TO 1 STEP -3
    PRINT i;        ' 10 7 4 1
NEXT i
```

### Semantics

- `flow.for.1` The counter is a variable of a numeric type but `_BIT` and `_BIT * n`, or a numeric member of a record in a
  variable. An array's element is none.
  <!-- src: language/control-flow "FOR loops" -->
  <!-- test: tests\frontend\for_member_ir; verification\v17_c_for_array; verification\v56_f2_for_element_member -->
- `flow.for.2` The first value, the limit and the step are evaluated once, in that order, before the loop. Without `STEP`
  the step is 1. The first value is assigned to the counter.
  <!-- src: language/control-flow "FOR loops" -->
  <!-- test: tests\corpus\slice\s15_for; tests\frontend\lower_for -->
- `flow.for.3` With an integer counter, the first value and the step are integers (`conv.num.1`). The limit may be of any numeric type,
  and is neither rounded nor converted to the counter's type.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\for.bas; tests\frontend\next_fractions_errors -->
- `flow.for.4` The body runs while the counter is not beyond the limit: not above it with a step of 0 or more, not below
  it with a negative step. The test comes before each pass, so the body may run no time.
  <!-- src: language/control-flow "FOR loops" -->
  <!-- test: tests\corpus\slice\s15_for -->
- `flow.for.5` `NEXT` adds the step to the value that the counter then has, so a change of the counter in the body counts.
  After the loop, the counter holds the first value that was beyond the limit, or by `flow.for.6` its last one.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: tests\corpus\slice\s15_for; crates\driver\tests\it\numbers\for.bas -->
- `flow.for.6` When the counter's type does not hold the sum, the loop ends without an error and the counter keeps its
  value: `FOR b = 250 TO 255` leaves an `_UNSIGNED _BYTE` at 255. A floating-point type does not hold an infinite sum.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\for.bas -->
- `flow.for.7` A step of 0 raises error 5 at the `FOR`, whatever the counter's type, and the body does not run.
  <!-- src: crates\sema\src\check\numbers.rs -->
  <!-- test: crates\driver\tests\it\numbers\for.bas -->
- `flow.for.8` `FOR name AS type = …` declares the counter. It is known from the body's first statement to the `NEXT`. The
  name may not be one that is already a variable, a parameter or a constant there. Two loops may declare one name.
  <!-- src: language/control-flow "A FOR line that declares its counter"; language/control-flow "The scope of a declared FOR counter"; language/control-flow "Names a declared FOR counter cannot take" -->
  <!-- test: verification\v93_b1_for_counters; tests\frontend\diminit_for_errors; crates\driver\tests\it\numbers\features.bas -->
- `flow.for.9` `NEXT` closes the innermost `FOR`. A name after it is that `FOR`'s counter, and several names close as many
  loops, the innermost first.
  <!-- src: language/control-flow "NEXT variables" -->
  <!-- test: tests\frontend\lower_loops; verification\v17_c_err_next_wrong -->

## 10.3 FOR EACH

### Examples

```qb64
DIM names AS LIST OF STRING
names = ["Ann", "Bo"]
FOR EACH n AS STRING IN names
    PRINT n
NEXT
```

### Semantics

- `flow.each.1` `FOR EACH variable IN source` runs its body once for each part of the source, in order, with the part in
  the variable.
  <!-- src: language/collections "FOR EACH over a list or a map"; language/enums "A loop over all members"; language/unicode-strings "FOR EACH over a string's characters" -->
  <!-- test: verification\v85_e8_for_each; verification\v81_e2_for_each; verification\v88_c1_for_each_chars; crates\driver\tests\it\numbers\features.bas -->

  | Source | Part | Variable |
  |---|---|---|
  | A list, or a list in `[` and `]` | Each item, by its index | One that an item may be assigned to |
  | A map | Each key, in the order they were added | One that a key may be assigned to |
  | The name of an enum | Each member, in the order of its block | One of that enum |
  | A string | The code point of each character | `LONG` or a numeric type that holds as much |

- `flow.each.2` An array is no source, and neither is anything else that the table does not name.
  <!-- src: language/collections "FOR EACH over a list or a map" -->
  <!-- test: tests\frontend\coll_for_each_errors; tests\frontend\strings_for_each_errors -->
- `flow.each.3` The source is evaluated once, before the first pass. The loop goes over what it held then, whatever the
  body does to it. A change of the variable in the body does not change what comes next, and changes nothing in the
  source.
  <!-- src: language/collections "FOR EACH over a list or a map"; language/unicode-strings "FOR EACH over a string's characters" -->
  <!-- test: verification\v85_e8_for_each; verification\v88_c1_for_each_chars -->
- `flow.each.4` `FOR EACH name AS type IN source` declares the variable, by the rules of `flow.for.8`. The source is read
  before the variable is declared. A variable declared before the loop keeps its value with an empty source, and holds
  what the body left in it after the last pass.
  <!-- src: crates\sema\src\check\blocks.rs -->
  <!-- test: crates\driver\tests\it\declarations.rs; tests\frontend\next_for_each_declared_errors; verification\v85_e8_for_each -->
- `flow.each.5` `NEXT`, `EXIT FOR` and `_CONTINUE` work as in a `FOR`.
  <!-- src: language/enums "How a FOR EACH loop is closed and left" -->
  <!-- test: verification\v85_e8_for_each; verification\v81_e2_for_each -->

## 10.4 DO and WHILE

### Syntax

<!-- grammar: DoBlock LoopTest WhileBlock -->
```ebnf
DoBlock   = "DO" LoopTest Separator Body "LOOP"
          | "DO" Separator Body "LOOP" [ LoopTest ] .
LoopTest  = ( "WHILE" | "UNTIL" ) Expression .
WhileBlock = "WHILE" Expression Separator Body "WEND" .
```
<!-- end grammar -->

### Semantics

- `flow.loop.1` `DO WHILE c` and `WHILE c` test before each pass, and run the body while `c` is true. `DO UNTIL c` runs
  it while `c` is false.
  <!-- src: language/control-flow "DO and WHILE loops" -->
  <!-- test: tests\corpus\slice\s14_loops -->
- `flow.loop.2` `LOOP WHILE c` and `LOOP UNTIL c` test after each pass, so the body runs at least once. A `DO` has one
  test at most, at its `DO` or at its `LOOP`. With none, it runs until a statement leaves it.
  <!-- src: language/control-flow "DO and WHILE loops" -->
  <!-- test: tests\corpus\slice\s14_loops; tests\frontend\blocks_loops; tests\frontend\blocks_errors -->

## 10.5 SELECT

### Syntax

<!-- grammar: SelectBlock CaseTest CaseExpression case_name -->
```ebnf
SelectBlock = "SELECT" ( "CASE" | "EVERYCASE" ) Expression Separator { Separator }
              { "CASE" ( "ELSE" | CaseTest { "," CaseTest } ) Separator Body } "END" "SELECT" .
CaseTest  = "IS" ( "=" | "<>" | "<" | ">" | "<=" | ">=" ) Expression | CaseExpression [ "TO" Expression ] .
CaseExpression = ( PrefixOperator Operand | ( string | ValueStart | case_name [ Arguments ] ) Postfix ) Tail .
case_name = <a value_name other than IS> .
```
<!-- end grammar -->

### Examples

```qb64
SELECT CASE score
    CASE IS < 0: PRINT "lost"
    CASE 0 TO 9, 99: PRINT "small, or 99"
    CASE ELSE: PRINT "good"
END SELECT
```

### Semantics

- `flow.select.1` `SELECT CASE e` runs the statements below the first `CASE` that has a test which `e` passes, and no
  other. With none, it runs those below `CASE ELSE`, if there is one. The tests are evaluated in order, up to the one
  that decides.
  <!-- src: language/control-flow "SELECT CASE" -->
  <!-- test: tests\corpus\slice\s28_select_case; tests\frontend\select_ir -->
- `flow.select.2` `e` passes the test `v` when it is equal to `v`, the test `a TO b` when it is neither below `a` nor above
  `b`, and the test `IS op v` when that comparison is true.
  <!-- src: language/control-flow "SELECT CASE" -->
  <!-- test: tests\corpus\slice\s28_select_case -->
- `flow.select.3` Each comparison is the one that the same operator makes in an expression (chapter 7). An `INTEGER` of 2 does
  not pass `CASE 1.6`, and passes `CASE IS > 1.6`.
  <!-- src: crates\driver\tests\it\source_order.rs -->
  <!-- test: crates\driver\tests\it\source_order\select.bas; crates\driver\tests\it\source_order.rs -->
- `flow.select.4` `e` is evaluated once, before the first test, also when it is a variable alone. What a test or the
  statements of a `CASE` store in the variable changes no later test. Each call of a procedure has its own value of `e`.
  <!-- src: crates\driver\tests\it\source_order.rs -->
  <!-- test: crates\driver\tests\it\source_order\select.bas; tests\frontend\select_next_ir -->
- `flow.select.5` `SELECT EVERYCASE e` runs the statements of every `CASE` with a test that `e` passes, in order, and those
  of `CASE ELSE` only when there was none.
  <!-- src: language/control-flow "SELECT EVERYCASE" -->
  <!-- test: tests\corpus\slice\s28_select_case -->
- `flow.select.6` `e` is a number, a string or an enum value, and each test has its kind. `CASE ELSE` is the last `CASE`, and
  stands once. Before the first `CASE` there are only comments.
  <!-- src: language/control-flow "SELECT CASE"; crates\syntax\src\parser\blocks.rs -->
  <!-- test: tests\frontend\select_errors; tests\frontend\blocks_select; tests\frontend\blocks_errors -->
- `flow.select.7` A `SELECT` over an enum without `CASE ELSE` names every member of it in its tests, alone or in a range.
  A missing member is an error.
  <!-- src: language/enums "A SELECT CASE over an enum names every member" -->
  <!-- test: tests\frontend\enum_select_errors; tests\frontend\enum_select_check -->

## 10.6 Leaving a block

### Syntax

<!-- grammar: ExitStatement -->
```ebnf
ExitStatement = "EXIT" ( "SUB" | "FUNCTION" | "FOR" | "DO" | "WHILE" | "SELECT" | "CASE" | "DEF" ) .
```
<!-- end grammar -->

### Semantics

- `flow.exit.1` `EXIT FOR`, `EXIT DO` and `EXIT WHILE` go on after the innermost loop of that kind around them, through any
  other blocks between. With no such loop in the body they are errors.
  <!-- src: language/control-flow "EXIT from loops" -->
  <!-- test: tests\corpus\slice\s14_loops; tests\frontend\blocks_errors -->
- `flow.exit.2` `_CONTINUE` goes on with the next pass of the innermost `FOR`, `DO` or `WHILE`: a `FOR` adds its step, and
  the loop's test is made. Outside a loop it is an error.
  <!-- src: language/control-flow "_CONTINUE" -->
  <!-- test: tests\corpus\slice\s147_continue; tests\frontend\continue_errors -->
- `flow.exit.3` `EXIT SELECT` goes on after the innermost `SELECT`. `EXIT CASE` does the same, but in a `SELECT EVERYCASE`
  goes on with the next `CASE`. Outside a `CASE` both are errors.
  <!-- src: language/control-flow "EXIT SELECT and EXIT CASE" -->
  <!-- test: tests\corpus\slice\s79_exit_select; tests\frontend\exit_select_errors -->
- `flow.exit.4` `EXIT SUB` and `EXIT FUNCTION` leave the procedure (chapter 11).
  <!-- src: language/procedures "Calls" -->
  <!-- test: tests\frontend\proc_errors -->

## 10.7 Jumps

### Syntax

<!-- grammar: JumpTarget OnJump -->
```ebnf
JumpTarget    = name | number .
OnJump        = "ON" OnExpression ( "GOTO" | "GOSUB" ) [ JumpTarget ] { "," [ JumpTarget ] } .
```
<!-- end grammar -->

### Examples

```qb64
retry:
tries = tries + 1
IF tries < 3 THEN GOTO retry
```

### Semantics

- `flow.jump.1` A name and a colon at the start of a line is a label, and a number there is a line number. Both name the
  place where they stand. They belong to their body, and no two of one body are the same. The order of line numbers
  means nothing.
  <!-- src: language/control-flow "Labels per body"; language/control-flow "Line numbers" -->
  <!-- test: tests\frontend\labels_bodies; tests\frontend\labels_errors; verification\v54_a_line_numbers -->
- `flow.jump.9` A label that no statement names is an error (`notation.edition.4`). A line number may be without use. So
  `names.Clear: PRINT "ok"` is an error: at the start of a line, `names.Clear:` is a label.
  <!-- src: compiler/editions "What the next edition turns on"; compiler/lints "Unused label" -->
  <!-- test: crates\driver\tests\it\editions.rs -->
- `flow.jump.2` Zeros before a line number do not count: `010` is the line `10`. `10` and `10.0` are two lines.
  <!-- src: language/control-flow "The spelling of a line number" -->
  <!-- test: verification\v54_x04_leading_zero; verification\v54_x03_ten_and_ten_point_zero -->
- `flow.jump.3` `GOTO` goes on at a label or a line number of the same body. Any other target is an error.
  <!-- src: language/control-flow "GOTO" -->
  <!-- test: tests\corpus\slice\s16_goto_gosub; verification\v17_d_err_goto_main_from_sub -->
- `flow.jump.4` A `GOTO`, an `ON n GOTO` and a line number after `THEN` or `ELSE` may leave a block, and a loop too. They may
  not go into one that they do not stand in. The parts of an `IF` and the `CASE` parts of a `SELECT` are blocks of
  their own here, so a jump from one part into another is an error. The label of a `RUN` stands in no block at
  all.
  <!-- src: compiler/editions "Forms the next edition leaves out" -->
  <!-- test: crates\driver\tests\it\editions.rs; verification\v17_c_jumps -->
- `flow.jump.5` `ON n GOTO a, b, …` goes on at the first label when `n` is 1, at the second when it is 2, and so on. `n`
  is rounded as `expr.val.4` says. When it is 0 or more than the number of labels, the next statement runs.
  <!-- src: language/control-flow "ON GOTO and ON GOSUB" -->
  <!-- test: tests\corpus\slice\s29_on_goto -->
- `flow.jump.6` `GOSUB`, `ON n GOSUB` and a `RETURN` in the main module are errors. A SUB takes their place.
  <!-- src: language/procedures "GOSUB is off where RETURNVALUE is on" -->
  <!-- test: tests\frontend\returnvalue_gosub_errors; tests\frontend\next_left_out_errors -->

### Exceptions

- `flow.jump.7` `ON n GOTO` with a negative `n` raises error 5.
  <!-- src: language/control-flow "ON GOTO and ON GOSUB" -->
  <!-- test: tests\corpus\slice\s29_on_goto -->

## 10.8 The end of a program

### Syntax

<!-- grammar: FlowStatement -->
```ebnf
FlowStatement = IfBlock | LineIf | ForBlock | DoBlock | WhileBlock | SelectBlock
              | ( "GOTO" | "GOSUB" ) JumpTarget | OnJump | ExitStatement | "_CONTINUE"
              | "END" [ EndExpression ] | ( "SYSTEM" | "STOP" | "RUN" ) [ Expression ] .
```
<!-- end grammar -->

### Semantics

- `flow.end.1` A program ends after the last statement of the main module, at an `END`, a `SYSTEM` or a `STOP`, and at a
  run-time error that nothing traps (chapter 14). After the last statement and at `END` it first writes "Press any
  key to continue" and waits for a key; at `SYSTEM` and `STOP` it does not.
  <!-- src: language/control-flow "END and SYSTEM with an exit code"; language/control-flow "STOP" -->
  <!-- test: tests\corpus\slice\s110_system_code; tests\corpus\slice\s111_end_code; tests\frontend\stop_ok -->
- `flow.end.2` `END n` and `SYSTEM n` give the system `n` as the program's exit code. Without `n` it is 0. `n` is converted to
  a `LONG` by the rules of section 6.2, so 4294967299 raises error 6 and does not end the program.
  <!-- src: language/control-flow "END and SYSTEM with an exit code"; crates\sema\src\check\mod.rs -->
  <!-- test: tests\corpus\slice\s110_system_code; tests\corpus\slice\s111_end_code; crates\driver\tests\it\numbers\bits.bas -->
- `flow.end.3` `RUN` starts the program again, with every variable at its first value, and `RUN label` starts it at a
  label of the main module. Both are errors in a procedure. `RUN file$` ends the program and starts another.
  <!-- src: language/control-flow "RUN"; language/control-flow "Fix run-in-procedure"; language/control-flow "RUN of a file" -->
  <!-- test: verification\v57_r01_restart; verification\v57_r02_label_main; tests\frontend\decided_fixes_errors -->

### Exceptions

- `flow.end.4` `RUN file$` raises error 53 when the program cannot be started, and the next statement then runs.
  <!-- src: language/control-flow "RUN of a file" -->
  <!-- test: verification\v57_r08_missing_file -->

### Not fixed

- `flow.end.5` How much of `n` an exit code keeps is implementation-defined: 32 bits on Windows, 8 on Linux and macOS.
  <!-- src: language/control-flow "END and SYSTEM with an exit code" -->
  <!-- test: none -->

### Remarks

Against the edition `qb64pe`, `next` has `FOR EACH` and a counter that its `FOR` declares, and has no `GOSUB`.
