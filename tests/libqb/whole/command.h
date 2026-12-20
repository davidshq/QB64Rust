// Tests of COMMAND$ and _COMMANDCOUNT (libqb/internal/c/libqb/src/command.cpp), with a command line of the test's
// own. The values follow from the code's own rules and were confirmed by a run before its static variable became a
// local.

#include "check.h"

#include <string>

namespace command_test {
using namespace libqb_test;

void arguments() {
    char name[] = "prog", one[] = "first", two[] = "second one", empty[] = "";
    char *args[] = {name, one, two, empty};
    command_initialize(4, args);
    CHECK_INT("_COMMANDCOUNT", func__commandcount(), 3);
    CHECK_TEXT("COMMAND$", text(func_command(0, 0)), "first second one ");
    CHECK_TEXT("COMMAND$(0)", text(func_command(0, 1)), "prog");
    CHECK_TEXT("COMMAND$(1)", text(func_command(1, 1)), "first");
    CHECK_TEXT("COMMAND$(2)", text(func_command(2, 1)), "second one");
    CHECK_TEXT("COMMAND$(3), an empty one", text(func_command(3, 1)), "");
    CHECK_TEXT("COMMAND$(4)", text(func_command(4, 1)), "");
    CHECK_TEXT("COMMAND$(-1)", text(func_command(-1, 1)), "");
    command_initialize(1, args);
    CHECK_INT("_COMMANDCOUNT without arguments", func__commandcount(), 0);
    CHECK_TEXT("COMMAND$ without arguments", text(func_command(0, 0)), "");
    CHECK_TEXT("COMMAND$(1) without arguments", text(func_command(1, 1)), "");
}

} // namespace command_test

int32_t command_tests() {
    command_test::arguments();
    return libqb_test::finish("command");
}
