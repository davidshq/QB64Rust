# Design: debugger-conditions

## Measured

On Windows on 2026-12-26, with a loop that adds 1 to a `LONG`:

| What | Result |
|---|---|
| Stop and continue at a data breakpoint, through the adapter | 300 a second |
| The same, with the stack and one value read by the client | 118 a second |
| A C++ condition that `lldb` checks itself, on a line | about 100 a second, the start of the session included |
| A C++ condition that `lldb` checks itself, on a data breakpoint | never stopped, though it became true |
| `continue` after a stop in a SUB that `next` was stepping over | the step ends after the call, as without the stop |

## Decisions

### D1. The adapter judges the condition

The adapter keeps the condition and sets the breakpoint without it. At a stop there it reads the values, compares them,
and reports the stop or continues.

*Instead of* translating the condition to C++ for `lldb`: that is no faster, did not work on a data breakpoint, and
cannot compare a `STRING` simply.

**The cost:** a check takes up to about a hundredth of a second, so a condition on a line that runs 100,000 times takes
minutes. The README says so. An `IF` in the program is the way in such a loop.

### D2. One comparison, no expressions

The form is a variable, `=`, `<>`, `<`, `<=`, `>` or `>=`, and a number, a quoted text or another variable. A variable
alone holds when it is not 0. The variable may be an element or a member, as in Watch.

- A number written beside a `SINGLE` is taken as a `SINGLE`, so that `x! = .1` holds as it does in BASIC.
- Strings are compared by their bytes, all of them. A `STRING * n` has its trailing spaces.
- On a data breakpoint the left side is the watched value. It may be left out, or be that value's own name.

A condition is refused when it is set (`verified: false`, with a message) if it cannot be read or if no variable of the
program has the name. If it can only fail at a stop, such as a variable of another SUB, the program stops and the Debug
Console says why.

### D3. Steps

When a stop is not reported while a step is under way:

- the step ends there if it has reached another line, in the same procedure or, for "step into", in any;
- otherwise the adapter continues, and `lldb` finishes its own step (measured above).

### D4. Data breakpoints with no id

`lldb-dap` names the breakpoints of a stop by id. If an older one gives no id for a data breakpoint, each data
breakpoint with a condition is judged by its value, unless one without a condition is set. Then the stop is reported.
Version 20, which Ubuntu has, also gives no id in its answer when the breakpoint is set (measured on 2026-12-29). The
adapter then keeps the condition under a number of its own.

### D5. Pause

A program on such a line is stopped much of the time. `lldb-dap` does nothing with a pause that comes then, or refuses
it. So once a pause has been asked for, the next stop is reported as the pause, whether the condition holds or not.
Without this, 3 of 6 pauses never stopped the program. With it, 20 of 20 did (Windows, 2026-12-26).

On Linux a pause is a signal to one thread, while the program's thread may be at such a line. `lldb-dap` then sends
an event for each. Once the client has been told of a halt, another event of the same halt does not resume the
program.

On macOS the second event is a `step`, when the pause comes while `lldb` takes the program past the breakpoint. The
program then stands one instruction after it, to which `clang` gave line 0, so the pause showed no BASIC line. A debug
build for macOS therefore has `-fno-global-isel`, with which such an instruction has its line (measured on
2026-12-29).

### D6. Function breakpoints are left as they are

Their names and conditions go to `lldb` unchanged, so a SUB is `SUB_SHOW` there and its condition is C++.
