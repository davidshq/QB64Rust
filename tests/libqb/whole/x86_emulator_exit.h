// A test of the x86 emulator ending the program itself (libqb/internal/c/libqb/src/x86-emulator.cpp, the end of
// cpu_call): code that runs into a zero byte, not a far RET, ends the program with the byte at cmem[0] as its exit
// status. The call does not return, so this is a program of its own, and tools/libqb/unit_tests.py judges it by its
// exit status (EXIT_STATUS there), not by a summary line.
//
// The emulator's other end is not tested: an opcode it does not know shows the alert "Unknown Opcode (xx)" and exits
// with status 86. The alert is a message box that waits for its button, and nothing here can press it.

#include "x86_emulator.h"

int32_t x86_emulator_exit_test() {
    cmem[0] = 37;
    x86_emulator_test::run({0xB8, 0x34, 0x12, 0x00}); // mov ax,1234h; then a zero byte
    printf("x86_emulator_exit: call_absolute returned\n");
    return 1;
}
