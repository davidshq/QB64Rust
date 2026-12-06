# Spec Delta

## ADDED Requirements

### Requirement: The adapter's backend on macOS
On macOS `qb64rust dap` SHALL start `bin/lldb-dap` of a toolchain folder given by option or variable, else the
`lldb-dap` that `xcrun -f lldb-dap` names. When there is none, it SHALL answer `initialize` with an error that
names `lldb-dap` and says that Xcode 16 or its Command Line Tools, or later, provide it.

#### Scenario: Xcode's lldb-dap
- **WHEN** a client sends `initialize` on a Mac with the Command Line Tools of Xcode 16 installed
- **THEN** the adapter answers with its capabilities, as on Windows and Linux

#### Scenario: Older tools
- **WHEN** `xcrun -f lldb-dap` finds nothing and a client sends `initialize`
- **THEN** the answer is an error whose message names `lldb-dap` and Xcode 16

### Requirement: A debug build can be debugged after its objects are gone
On macOS a debug build SHALL leave its debug information where the debugger finds it without the build's
object files: in a `<name>.dSYM` bundle beside the executable. A build that is not a debug build SHALL write no
`.dSYM`.

#### Scenario: Breakpoint after the build folder is cleaned
- **WHEN** a program is built for debugging on macOS, its build folder is removed, and a debug session sets a
  breakpoint on a BASIC line
- **THEN** the session stops at that line and shows the BASIC source

#### Scenario: A plain build
- **WHEN** `qb64rust -x hello.bas` runs on macOS
- **THEN** no `hello.dSYM` is written

#### Scenario: The build cache
- **WHEN** a build cache is in use and a program is built with `--debug` on macOS, twice
- **THEN** it is built both times, and the cache neither gives nor keeps a debug build, since an entry of the
  cache is one file and the `.dSYM` is a folder beside it

### Requirement: Stop on a runtime error on macOS arm64
The stop on a BASIC runtime error (spec "Stop on a runtime error") SHALL report the error's code on macOS
arm64 as on the other platforms.

#### Scenario: Division by zero
- **WHEN** a program divides an integer by zero under the debugger on macOS, with "BASIC runtime errors" on
- **THEN** the session stops with exception information naming error 11 and the BASIC line
