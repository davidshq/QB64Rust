// Tests of libqb's file layer (libqb/internal/c/libqb/src/gfs.cpp): gfs_open, gfs_read, gfs_write, gfs_setpos,
// gfs_lof, gfs_lock and the others, called directly, on a file in the working folder. What it returns is listed in
// gfs.h (-2 an invalid handle, -3 a bad file mode, and so on). The values follow from the code's own rules and were
// confirmed by a run before its static variables became locals. Outside Windows gfs.cpp opens files through
// qb64rust-file.h (its GFS_C): it ignores locks, has no COM ports, and names a missing folder a bad file name (-11). WINDOWS_OR's
// second values, from a run on Linux, say so. What write_only_access() and permissions() write to a file open for writing alone,
// and the access a read-only or write-only file gives, are QB64Rust's own there (DIVERGENCES-QB64PE.md D-121, D-122).

#include "check.h"

#include "gfs.h"

#include <cstdio>
#include <string>
#ifndef QB64_WINDOWS
#    include <sys/stat.h>
#    include <unistd.h>
#endif

namespace gfs_test {
using namespace libqb_test;

inline const char *file_name() {
    return "libqb_gfs_test.dat";
}

inline int32_t open(const char *name, int32_t access, int32_t restrictions, int32_t how) {
    return gfs_open(qbs_new_txt(name), access, restrictions, how);
}

inline int32_t write(int32_t i, int64_t position, const std::string &bytes) {
    return gfs_write(i, position, (uint8_t *)bytes.data(), (int64_t)bytes.size());
}

// Reads n bytes: the status and, after a colon, the bytes, with a dot for each zero byte.
inline std::string read(int32_t i, int64_t position, int32_t n) {
    std::string b(n, '?');
    int32_t e = gfs_read(i, position, (uint8_t *)b.data(), n);
    for (char &c : b)
        if (!c)
            c = '.';
    return std::to_string(e) + ":" + b;
}

void bad_handles() {
    uint8_t b[4];
    CHECK_INT("gfs_close(-1)", gfs_close(-1), -2);
    CHECK_INT("gfs_lof(9999)", gfs_lof(9999), -2);
    CHECK_INT("gfs_setpos(9999)", gfs_setpos(9999, 0), -2);
    CHECK_INT("gfs_getpos(9999)", gfs_getpos(9999), -2);
    CHECK_INT("gfs_write(9999)", gfs_write(9999, 0, b, 1), -2);
    CHECK_INT("gfs_read(9999)", gfs_read(9999, 0, b, 1), -2);
    CHECK_INT("gfs_eof_reached(9999)", gfs_eof_reached(9999), -2);
    CHECK_INT("gfs_eof_passed(9999)", gfs_eof_passed(9999), -2);
    CHECK_INT("gfs_lock(9999)", gfs_lock(9999, 0, 1), -2);
    CHECK_INT("gfs_unlock(9999)", gfs_unlock(9999, 0, 1), -2);
}

void opened() {
    remove(file_name());
    CHECK_INT("a file that is not there", open(file_name(), 1, 0, 0), -5);
    CHECK_INT("a folder that is not there", open("no_such_folder/x.dat", 3, 0, 1), WINDOWS_OR(-6, -11));
    CHECK_INT("a file name with a question mark", open("a?b", 3, 0, 0) < 0, 1);

    int32_t i = open(file_name(), 3, 0, 1);
    CHECK_INT("made", i >= 0, 1);
    CHECK_INT("its length", gfs_lof(i), 0);
    CHECK_INT("at its end", gfs_eof_reached(i), 1);
    CHECK_INT("written", write(i, -1, "0123456789"), 0);
    CHECK_INT("the position after", gfs_getpos(i), 10);
    CHECK_INT("written at 4", write(i, 4, "ab"), 0);
    CHECK_INT("the position after", gfs_getpos(i), 6);
    CHECK_INT("nothing written", write(i, -1, ""), 0);
    CHECK_INT("-1 bytes written", gfs_write(i, -1, (uint8_t *)"x", -1), -4);
    CHECK_INT("written at -5", write(i, -5, "x"), -4);
    CHECK_TEXT("read from where it stands", read(i, -1, 2), "0:67");
    CHECK_INT("bytes read", gfs_read_bytes(), 2);
    CHECK_TEXT("read at 0", read(i, 0, 10), "0:0123ab6789");
    CHECK_INT("at its end", gfs_eof_reached(i), 1);
    CHECK_INT("not past it", gfs_eof_passed(i), 0);
    CHECK_TEXT("read past the end", read(i, 8, 5), "-10:89...");
    CHECK_INT("bytes read", gfs_read_bytes(), 2);
    CHECK_INT("past its end", gfs_eof_passed(i), 1);
    CHECK_TEXT("read with nothing left", read(i, -1, 3), "-10:...");
    CHECK_INT("back to 1", gfs_setpos(i, 1), 0);
    CHECK_INT("no longer past it", gfs_eof_passed(i), 0);
    CHECK_INT("not at its end", gfs_eof_reached(i), 0);
    CHECK_INT("to -1", gfs_setpos(i, -1), -4);
    CHECK_INT("-1 bytes read", gfs_read(i, -1, (uint8_t *)file_name(), -1), -4);
    CHECK_TEXT("read at -5", read(i, -5, 1), "-4:?");
    CHECK_INT("to 3,000,000,000", gfs_setpos(i, 3000000000LL), 0);
    CHECK_INT("the position after", gfs_getpos(i), 3000000000LL);
    CHECK_TEXT("read there", read(i, -1, 1), "-10:.");
    CHECK_INT("a part locked", gfs_lock(i, 2, 3), 0);
    int32_t other = open(file_name(), 3, 0, 0);
    CHECK_INT("opened twice", other >= 0 && other != i, 1);
    CHECK_INT("the locked part read by the other", gfs_read(other, 2, (uint8_t *)std::string(4, 0).data(), 1), WINDOWS_OR(-7, 0));
    CHECK_INT("the locked part written by the other", write(other, 2, "x"), WINDOWS_OR(-7, 0));
    CHECK_TEXT("read beside it", read(other, 4, 2), "0:ab");
    CHECK_INT("unlocked", gfs_unlock(i, 2, 3), 0);
    CHECK_TEXT("read by the other", read(other, 2, 1), WINDOWS_OR("0:2", "0:x"));
    CHECK_INT("closed", gfs_close(other), 0);
    CHECK_INT("closed twice", gfs_close(other), -2);
    CHECK_INT("closed", gfs_close(i), 0);
}

void access_kinds() {
    int32_t i = open(file_name(), 1, 0, 0);
    CHECK_INT("for reading: written", write(i, 0, "x"), -3);
    CHECK_TEXT("for reading: read", read(i, 0, 3), WINDOWS_OR("0:012", "0:01x"));
    gfs_close(i);
    i = open(file_name(), 2, 3, 2);
    CHECK_INT("cut to nothing", gfs_lof(i), 0);
    CHECK_TEXT("for writing: read", read(i, 0, 1), "-3:?");
    CHECK_INT("for writing: written", write(i, 0, "new"), 0);
    int32_t second = open(file_name(), 1, 0, 0);
    CHECK_INT("locked out", second < 0 ? second : 0, WINDOWS_OR(-7, 0));
    gfs_close(second);
    second = open(file_name(), 3, 0, 3);
    CHECK_INT("locked out with any access", second < 0 ? second : 0, WINDOWS_OR(-7, 0));
    gfs_close(second);
    gfs_close(i);
    i = open(file_name(), 1, 2, 0);
    int32_t other = open(file_name(), 3, 0, 3);
    CHECK_INT("any access there is: reading", gfs_get_file_struct(other)->read, 1);
    CHECK_INT("any access there is: no writing", gfs_get_file_struct(other)->write, WINDOWS_OR(0, 1));
    CHECK_TEXT("any access there is: read", read(other, 0, 3), "0:new");
    gfs_close(other);
    gfs_close(i);
    i = open(file_name(), 2, 1, 0);
    other = open(file_name(), 3, 0, 3);
    CHECK_INT("any access there is: writing", gfs_get_file_struct(other)->write, 1);
    CHECK_INT("any access there is: no reading", gfs_get_file_struct(other)->read, WINDOWS_OR(0, 1));
    CHECK_INT("any access there is: written", write(other, 0, "N"), 0);
    gfs_close(other);
    gfs_close(i);
    i = open(file_name(), 2, 0, 2);
    CHECK_INT("cut again", gfs_lof(i), 0);
    gfs_close(i);
    remove(file_name());
}

// A file open for writing alone is written at the place named, and keeps the rest.
void write_only_access() {
    int32_t i = open(file_name(), 2, 0, 2);
    write(i, 0, "0123456789");
    gfs_close(i);
    i = open(file_name(), 2, 0, 1);
    CHECK_INT("for writing, not cut: its length", gfs_lof(i), 10);
    CHECK_INT("for writing, not cut: written at 2", write(i, 2, "ab"), 0);
    CHECK_TEXT("for writing, not cut: read", read(i, 0, 1), "-3:?");
    gfs_close(i);
    i = open(file_name(), 1, 0, 0);
    CHECK_TEXT("what it then holds", read(i, 0, 11), "-10:01ab456789.");
    gfs_close(i);
    remove(file_name());
}

// Reads and writes in turn on one file, positions past its end, and a second handle that changes it. The values are
// from a run on Windows and on Linux while gfs.cpp still used C++'s streams (OpenSpec change libqb-without-streams).
void in_turn() {
    int32_t i = open(file_name(), 3, 0, 2);
    write(i, 0, "0123456789");
    CHECK_INT("written over", write(i, 0, "AB"), 0);
    CHECK_TEXT("read after a write", read(i, -1, 3), "0:234");
    CHECK_INT("written after a read", write(i, -1, "xy"), 0);
    CHECK_INT("the position after", gfs_getpos(i), 7);
    CHECK_TEXT("all of it", read(i, 0, 10), "0:AB234xy789");

    int32_t j = open(file_name(), 3, 0, 1);
    write(j, 0, "Z");
    gfs_close(j);
    CHECK_TEXT("changed by another handle", read(i, 0, 3), "0:ZB2");
    CHECK_TEXT("read past the end", read(i, 10, 1), "-10:.");
    j = open(file_name(), 3, 0, 1);
    write(j, 10, "+");
    gfs_close(j);
    CHECK_TEXT("read on after another handle made it longer", read(i, -1, 1), "0:+");
    CHECK_INT("its length", gfs_lof(i), 11);

    CHECK_INT("written past the end", write(i, 20, "e"), 0);
    CHECK_INT("its length", gfs_lof(i), 21);
    CHECK_TEXT("the gap", read(i, 9, 12), "0:9+.........e");
    CHECK_INT("a position over 2 GB", gfs_setpos(i, 3000000000), 0);
    CHECK_INT("the position after", gfs_getpos(i), 3000000000);
    CHECK_TEXT("read there", read(i, -1, 1), "-10:.");
    CHECK_INT("its length", gfs_lof(i), 21);
#ifndef QB64_WINDOWS
    // Windows would write the zeros of the gap to the disk.
    CHECK_INT("written over 2 GB", write(i, 3000000000, "far"), 0);
    CHECK_INT("its length", gfs_lof(i), 3000000003);
    CHECK_TEXT("read back", read(i, 2999999999, 4), "0:.far");
#endif
    gfs_close(i);
    remove(file_name());
}

#ifndef QB64_WINDOWS
// An appending handle writes at the end the file has then, not the end it had when it was opened.
void append_to_longer() {
    int32_t i = open(file_name(), 2, 0, 2);
    write(i, 0, "01");
    gfs_close(i);
    i = gfs_open(qbs_new_txt(file_name()), 2, 0, 1, true);
    int32_t j = open(file_name(), 3, 0, 1);
    write(j, 2, "23");
    gfs_close(j);
    CHECK_INT("appended", write(i, -1, "45"), 0);
    CHECK_INT("appended at a position", write(i, 0, "67"), 0);
    gfs_close(i);
    i = open(file_name(), 1, 0, 0);
    CHECK_TEXT("what it then holds", read(i, 0, 8), "0:01234567");
    gfs_close(i);
    remove(file_name());
}
#endif

#ifndef QB64_WINDOWS
// The access a file's permissions leave: how 3 takes what there is, and a file that cannot be opened keeps its bytes.
void permissions() {
    int32_t i = open(file_name(), 2, 0, 2);
    write(i, 0, "0123456789");
    gfs_close(i);
    chmod(file_name(), 0444);
    if (access(file_name(), W_OK) == 0) {
        printf("gfs_calls: file permissions skipped, since this user may write a read-only file\n");
        remove(file_name());
        return;
    }
    i = open(file_name(), 3, 0, 3);
    CHECK_INT("a read-only file, any access", i >= 0, 1);
    CHECK_TEXT("a read-only file: read", read(i, 2, 2), "0:23");
    CHECK_INT("a read-only file: written", write(i, 0, "x"), -3);
    gfs_close(i);
    CHECK_INT("a read-only file, to read and write", open(file_name(), 3, 0, 1), -11);
    chmod(file_name(), 0222);
    CHECK_INT("a write-only file, to read and write", open(file_name(), 3, 0, 1), -11);
    i = open(file_name(), 3, 0, 3);
    CHECK_INT("a write-only file, any access", i >= 0, 1);
    CHECK_TEXT("a write-only file: read", read(i, 0, 1), "-3:?");
    gfs_close(i);
    chmod(file_name(), 0644);
    i = open(file_name(), 1, 0, 0);
    CHECK_INT("neither lost a byte", gfs_lof(i), 10);
    gfs_close(i);
    CHECK_INT("a folder, any access", open(".", 3, 0, 3), -11);
    remove(file_name());
}
#endif

void special_names() {
    int32_t i = open("SCRN:", 2, 0, 2);
    CHECK_INT("SCRN:", i >= 0, 1);
    CHECK_INT("SCRN: is the screen", gfs_get_file_struct(i)->scrn, 1);
    CHECK_INT("SCRN: has no length", gfs_lof(i), -4);
    gfs_close(i);
    // A port that no PC has; the syntax of each kind of option is checked before the port is opened.
    CHECK_INT("COM255:", open("COM255:9600,N,8,1,RS,CD0,CS500,DS0,OP100,ASC,LF", 3, 0, 0), WINDOWS_OR(-8, -5));
    CHECK_INT("COM255: with no options", open("com255:", 3, 0, 0), WINDOWS_OR(-8, -5));
    CHECK_INT("COM255: with a bad parity", open("COM255:9600,X", 3, 0, 0), -11);
    CHECK_INT("COM999:", open("COM999:9600", 3, 0, 0), -11);
}

void numbers() {
    int32_t f = gfs_fileno_freefile();
    CHECK_INT("FREEFILE", f, 1);
    CHECK_INT("number 0", gfs_fileno_valid(0), -2);
    CHECK_INT("number 7, not used", gfs_fileno_valid(7), 0);
    int32_t i = open(file_name(), 3, 0, 1);
    gfs_fileno_use(3, i);
    CHECK_INT("number 3, used", gfs_fileno_valid(3), 1);
    CHECK_INT("its file", gfs_get_fileno(3), i);
    gfs_close_all_files();
    CHECK_INT("number 3, closed", gfs_fileno_valid(3), 0);
    remove(file_name());
}

} // namespace gfs_test

int32_t gfs_calls_tests() {
    gfs_test::bad_handles();
    gfs_test::opened();
    gfs_test::access_kinds();
    gfs_test::write_only_access();
    gfs_test::in_turn();
#ifndef QB64_WINDOWS
    gfs_test::append_to_longer();
    gfs_test::permissions();
#endif
    gfs_test::special_names();
    gfs_test::numbers();
    return libqb_test::finish("gfs_calls");
}
