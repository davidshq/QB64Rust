// Tests of SHELL and _SHELLHIDE (libqb/internal/c/libqb/src/shell.cpp), called as generated code calls them. The
// values follow from the code's own rules and were confirmed by a run before its static variables became locals.
//
// No call here may open a window: the hidden desktop the tests run on does not hide what Windows opens for a
// command. So the forms that show a window (SHELL, SHELL(...) and SHELL _DONTWAIT) run only a script through
// wscript //B, which has no window; `cmd` runs only through the forms with _HIDE. SHELL without a command, which opens
// a console, is not tested.

#include "check.h"

#include <cstdio>
#include <string>
#ifndef _WIN32
#    include <unistd.h>
#endif

namespace shell_test {
using namespace libqb_test;

const char *const OUT_FILE = "shell_test_out.txt";
const char *const SCRIPT = "shell_test.vbs";

// A temporary string, as a literal in generated code.
qbs *str(const char *s) { return qbs_new_txt(s); }

// The first line of the file a command wrote, without its spaces and line end at the end; "(none)" without a file.
std::string written() {
    FILE *f = fopen(OUT_FILE, "rb");
    if (!f)
        return "(none)";
    char line[200] = {};
    size_t n = fread(line, 1, sizeof(line) - 1, f);
    fclose(f);
    std::string s(line, n);
    s = s.substr(0, s.find_first_of("\r\n"));
    while (!s.empty() && s.back() == ' ')
        s.pop_back();
    return s;
}

// What `written` gives once a command nobody waits for has written its file, for at most 20 seconds.
std::string written_later() {
    for (int i = 0; i < 2000; i++) {
        std::string s = written();
        if (s != "(none)" && s != "")
            return s;
        Sleep(10);
    }
    return written();
}

void clear() { remove(OUT_FILE); }

void refused() {
    sub_shell2(str(""), 2);
    CHECK_INT("SHELL _HIDE with an empty command", take_error(), 5);
    sub_shell2(str(""), 0);
    CHECK_INT("SHELL _HIDE without a command", take_error(), 5);
    sub_shell4(str(""), 2);
    CHECK_INT("SHELL _DONTWAIT _HIDE with an empty command", take_error(), 5);
    sub_shell4(str(""), 0);
    CHECK_INT("SHELL _DONTWAIT _HIDE without a command", take_error(), 5);
    CHECK_INT("_SHELLHIDE of an empty command", func__shellhide(str("")), 1);
    CHECK_INT("_SHELLHIDE of an empty command: the error", take_error(), 5);

    clear();
    new_error = 5;
    CHECK_INT("SHELL(...) with an error pending", func_shell(str("echo a>shell_test_out.txt")), 1);
    CHECK_INT("_SHELLHIDE with an error pending", func__shellhide(str("echo a>shell_test_out.txt")), 1);
    sub_shell(str("echo a>shell_test_out.txt"), 1);
    sub_shell2(str("echo a>shell_test_out.txt"), 2);
    sub_shell3(str("echo a>shell_test_out.txt"), 2);
    take_error();
    CHECK_TEXT("nothing ran with an error pending", written(), "(none)");
}

void hidden() {
    clear();
    CHECK_INT("_SHELLHIDE of a command of cmd", func__shellhide(str("echo one>shell_test_out.txt")), 0);
    CHECK_TEXT("_SHELLHIDE of a command of cmd: the file", written(), "one");
    clear();
    sub_shell2(str("echo two>shell_test_out.txt"), 2);
    CHECK_TEXT("SHELL _HIDE", written(), "two");
    clear();
    sub_shell2(str("echo three>shell_test_out.txt"), 3);
    CHECK_TEXT("SHELL _DONTWAIT _HIDE", written_later(), "three");
    clear();
    sub_shell4(str("echo four>shell_test_out.txt"), 2);
    CHECK_TEXT("SHELL _DONTWAIT _HIDE, the function itself", written_later(), "four");
    clear();
    sub_shell3(str("echo five>shell_test_out.txt"), 3);
    CHECK_TEXT("SHELL _DONTWAIT with _HIDE", written_later(), "five");
#ifdef _WIN32
    CHECK_INT("_SHELLHIDE: the exit status of cmd", func__shellhide(str("cmd /c exit 7")), 7);
    CHECK_INT("_SHELLHIDE: an unknown command", func__shellhide(str("shell_test_no_such_program")), 1);
    CHECK_INT("_SHELLHIDE: an unknown command with a parameter", func__shellhide(str("shell_test_no_such a b")), 1);
    CHECK_INT("_SHELLHIDE: a quoted command with a space", func__shellhide(str("\"shell test no such\" a")), 1);
    CHECK_INT("_SHELLHIDE: a program without parameters", func__shellhide(str("hostname")), 0);
    // A call after one that failed starts from 0 again.
    CHECK_INT("_SHELLHIDE after a failure", func__shellhide(str("rem")), 0);
    sub_shell2(str("hostname"), 2);
    sub_shell4(str("hostname"), 2);
#else
    CHECK_INT("_SHELLHIDE: the status system() gives", func__shellhide(str("exit 7")), 7 * 256);
#endif
    CHECK_INT("no error", take_error(), 0);
    CHECK_INT("no call in progress", shell_call_in_progress, 0);
}

void shown() {
    clear();
#ifdef _WIN32
    // Writes its first argument to the file and ends with its second.
    FILE *f = fopen(SCRIPT, "wb");
    fputs("Set o = CreateObject(\"Scripting.FileSystemObject\").CreateTextFile(\"shell_test_out.txt\", True)\r\n"
          "o.WriteLine WScript.Arguments(0)\r\n"
          "o.Close\r\n"
          "WScript.Quit CInt(WScript.Arguments(1))\r\n",
          f);
    fclose(f);
    CHECK_INT("SHELL(...)", func_shell(str("wscript //B shell_test.vbs six 9")), 9);
    CHECK_TEXT("SHELL(...): the file", written(), "six");
    clear();
    CHECK_INT("SHELL(...) with a quoted parameter", func_shell(str("wscript //B shell_test.vbs \"a b\" 0")), 0);
    CHECK_TEXT("SHELL(...) with a quoted parameter: the file", written(), "a b");
    clear();
    sub_shell(str("wscript //B shell_test.vbs seven 0"), 1);
    CHECK_TEXT("SHELL", written(), "seven");
    clear();
    sub_shell3(str("wscript //B shell_test.vbs eight 0"), 2);
    CHECK_TEXT("SHELL _DONTWAIT", written_later(), "eight");
#else
    CHECK_INT("SHELL(...)", func_shell(str("echo six>shell_test_out.txt; exit 9")), 9);
    CHECK_TEXT("SHELL(...): the file", written(), "six");
    clear();
    sub_shell(str("echo seven>shell_test_out.txt"), 1);
    CHECK_TEXT("SHELL", written(), "seven");
    clear();
    sub_shell3(str("echo eight>shell_test_out.txt"), 2);
    CHECK_TEXT("SHELL _DONTWAIT", written_later(), "eight");
#endif
    CHECK_INT("no error", take_error(), 0);
    CHECK_INT("no call in progress", shell_call_in_progress, 0);
    Sleep(200); // a command nobody waits for may still hold its file
    clear();
    remove(SCRIPT);
}

} // namespace shell_test

int32_t shell_tests() {
    shell_test::refused();
    shell_test::hidden();
    shell_test::shown();
    return libqb_test::finish("shell");
}
