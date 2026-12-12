# Tests that link the whole libqb

The files of `libqb\internal\c\libqb-cpp\` compile only inside `libqb.cpp`, so they cannot be tested alone as
`..\buffer.cpp` tests `buffer.cpp`. The tests here call their functions through a whole program instead:

- Each test program is a BASIC program, `<name>.bas`, whose `DECLARE LIBRARY` names a C++ header, `<name>.h`.
- The compiler builds it as any program, so the header is compiled into the program's `qbx.cpp`, with libqb's own
  flags, and calls libqb's functions as generated code does.
- The header's entry function runs the checks and returns how many failed; the program passes that to `SYSTEM`, so
  the exit code is 0 when all pass.

`tools\libqb\unit_tests.py` builds and runs them, with the tests in `..\` (the `check` step `libqb-unit`). One
program by hand:

    target\release\qb64rust.exe -x tests\libqb\whole\print_using.bas -o target\libqb-tests\whole\print_using.exe --no-settings

They are written for libqb's cleanup (`TODO.md`): the code they test may move into units of its own only once they
cover it (user, 2026-12-10). They test what the functions do, not where they are, so the same tests pass before and
after a move. Where a value can be measured, it was recorded from `qb64pe.exe` (the parity target) from the same
statement in BASIC; each header says so. What they run of the file each is written for is in
`..\unit-coverage.md` (the `check` step `libqb-unit-coverage`).

| File | What it tests |
|---|---|
| `check.h` | The checks the headers share: `CHECK_TEXT`, `CHECK_INT`, the error a call left (`take_error`), and the summary |
| `print_using.bas`, `.h` | `PRINT USING` (`libqb\src\print-using.cpp`): 70 formats with numbers of each type and strings, 12 that raise an error, and a call made while an error is pending |
| `x86_emulator.bas`, `.h` | The x86 emulator behind `CALL ABSOLUTE` (`libqb\src\x86-emulator.cpp`, `call_absolute`): each kind of instruction it runs, every 16-bit and 32-bit addressing form for each operand size, the segment prefixes and registers, the arguments and the stack it is given |
| `x86_emulator_exit.bas`, `.h` | The emulator ending the program: code that runs into a zero byte ends it with the byte at `cmem[0]` as its exit status. The call does not return, so the program passes by that exit status, 37, and prints no summary line (`EXIT_STATUS` in `unit_tests.py`) |
| `network.bas`, `network_stub.bas`, `network.h` | The network code (`libqb\src\network.cpp`), with libqb's sockets and without: bad info strings, HTTP without `$UNSTABLE:HTTP`, calls while an error is pending, handles that are not open, a refused connection and a host name that cannot be one, and a loopback host and client: text both ways, 5000 bytes at once, a second host on the port, a read with nothing sent, and sends after the client closed |

The loopback checks listen on a port, and a program that listens makes Windows Defender Firewall ask the user
(`docs\rules\testing.md`). So they run only when `QB64RUST_ALLOW_NETWORK=1`, as `check` sets in the suites VM:
`check libqb-unit --where vm`.
