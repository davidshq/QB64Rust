# Delta: editor/debug-adapter

## MODIFIED Requirements

### Requirement: Data breakpoints
`dataBreakpointInfo` SHALL offer a data breakpoint for a scalar variable, an array element or a member of at most
8 bytes, and `setDataBreakpoints` SHALL set it as a hardware watchpoint on its bytes (write, read or both as
asked). A larger value (a `STRING`'s text, a `_FLOAT`, a `STRING * n` longer than 8) SHALL get no data
breakpoint, with a description saying why. With a condition on the watched value (`> 100`, or its own name first), the
program SHALL stop only at a change after which the condition holds.

#### Scenario: Watch a variable
- **WHEN** the client sets a data breakpoint on `total` and continues
- **THEN** the program stops at the line that changes `total`, with reason `data breakpoint`

#### Scenario: Watch for a value
- **WHEN** the client sets a data breakpoint on `total` with the condition `> 100`, and a loop adds 10 to `total` from 0
- **THEN** the program stops once `total` is 110, and at no change before it

## ADDED Requirements

### Requirement: Conditions in BASIC terms
A line breakpoint's condition SHALL be a variable, as `evaluate` takes it, compared by `=`, `<>`, `<`, `<=`, `>` or `>=` with
a number, a quoted text or a variable; or a variable alone, which holds when it is not 0. The program SHALL stop only
when it holds, and a hit count SHALL count only such hits. A condition that cannot be read SHALL be refused with the
reason, and one that cannot be checked at a stop SHALL stop the program, with the reason in the Debug Console.

#### Scenario: A pass of a loop
- **WHEN** a breakpoint in `FOR i = 1 TO 30` has the condition `i = 25`
- **THEN** the program stops there once, with `i` at 25

#### Scenario: A string
- **WHEN** a breakpoint has the condition `s = "done"` and `s` is `done`
- **THEN** the program stops there

#### Scenario: A name that is no variable
- **WHEN** the client sets a breakpoint with the condition `nosuch = 1`, and the program has no such variable
- **THEN** its answer is not verified, with a message that names `NOSUCH`

### Requirement: Log messages in BASIC terms
A line breakpoint with a log message SHALL show it in the Debug Console, with each `{variable}` as `evaluate` shows it, and
SHALL not stop the program.

#### Scenario: A variable in a log message
- **WHEN** a breakpoint has the log message `total is {total}` and `total` is 465
- **THEN** the Debug Console shows `total is 465` and the program does not stop

### Requirement: Steps past a condition that does not hold
A step SHALL end where it would end without the breakpoints whose condition does not hold.

#### Scenario: Step over a SUB with such a breakpoint
- **WHEN** the client steps over `CALL work(3)`, and a breakpoint in `work` has a condition that does not hold
- **THEN** one `stopped` event follows, at the line after the call

### Requirement: Pause while a condition is checked
A `pause` SHALL stop the program also while the condition of a breakpoint is checked again and again, with reason
`pause`.

#### Scenario: Pause in a loop with such a breakpoint
- **WHEN** a loop runs over a breakpoint whose condition does not hold, and the client sends `pause`
- **THEN** the program stops with reason `pause`, and the client is shown no error
