// Tests of memory blocks (libqb/internal/c/libqb/src/memblock.cpp): _MEM, _MEMNEW, _MEMFREE, _MEMEXISTS, _MEMGET,
// _MEMFILL and _MEMCOPY, called as generated code calls them. The values follow from the code's own rules and were
// confirmed by a run before its static variables became locals.

#include "check.h"

#include <string>

namespace memblock_test {
using namespace libqb_test;

void made_and_freed() {
    mem_block b = func__memnew(16);
    CHECK_INT("_MEMNEW(16): size", b.size, 16);
    CHECK_INT("_MEMNEW(16): type", b.type, 16384);
    CHECK_INT("_MEMNEW(16): element size", b.elementsize, 1);
    CHECK_INT("_MEMNEW(16): image", b.image, -1);
    CHECK_INT("_MEMNEW(16): sound", b.sound, 0);
    CHECK_INT("_MEMNEW(16): exists", func__memexists(&b), -1);
    sub__memfree(&b);
    CHECK_INT("_MEMFREE: exists", func__memexists(&b), 0);
    sub__memfree(&b);
    CHECK_INT("_MEMFREE twice", take_error(), 307);

    b = func__memnew(0);
    CHECK_INT("_MEMNEW(0): offset", b.offset, 1);
    CHECK_INT("_MEMNEW(0): size", b.size, 0);
    sub__memfree(&b);
    b = func__memnew(-1);
    CHECK_INT("_MEMNEW(-1): the error", take_error(), 5);
    CHECK_INT("_MEMNEW(-1): offset", b.offset, 0);
    CHECK_INT("_MEMNEW(-1): size", b.size, 0);
    new_error = 5;
    b = func__memnew(8);
    take_error();
    CHECK_INT("_MEMNEW with an error pending: type", b.type, 0);
    CHECK_INT("_MEMNEW with an error pending: size", b.size, 0);

    mem_block none = {};
    CHECK_INT("_MEMEXISTS of a block never set", func__memexists(&none), 0);

    char bytes[8] = {};
    b = func__mem_at_offset((intptr_t)bytes, 8);
    CHECK_INT("_MEM(offset, 8): offset", b.offset == (intptr_t)bytes, 1);
    CHECK_INT("_MEM(offset, 8): size", b.size, 8);
    CHECK_INT("_MEM(offset, 8): type", b.type, 16384);
    CHECK_INT("_MEM(offset, 8): image", b.image, -1);
    CHECK_INT("_MEM(offset, 8): sound", b.sound, 0);
    sub__memfree(&b);
    b = func__mem_at_offset((intptr_t)bytes, -1);
    CHECK_INT("_MEM(offset, -1): the error", take_error(), 301);
    CHECK_INT("_MEM(offset, -1): type", b.type, 0);

    new_mem_lock();
    mem_lock_tmp->type = 4;
    mem_block v = func__mem((intptr_t)bytes, 8, 130, 2, mem_lock_tmp);
    CHECK_INT("_MEM(variable): size", v.size, 8);
    CHECK_INT("_MEM(variable): type", v.type, 130);
    CHECK_INT("_MEM(variable): element size", v.elementsize, 2);
    CHECK_INT("_MEM(variable): image", v.image, -1);
    CHECK_INT("_MEM(variable): sound", v.sound, 0);
    CHECK_INT("_MEM(variable): exists", func__memexists(&v), -1);
    free_mem_lock(mem_lock_tmp);
}

void read_and_filled() {
    mem_block b = func__memnew(10);
    char *p = (char *)b.offset;
    sub__memfill_1(&b, b.offset, 10, 'a');
    CHECK_TEXT("_MEMFILL with a byte", std::string(p, 10), "aaaaaaaaaa");
    sub__memfill_2(&b, b.offset + 1, 5, 'x' + 'y' * 256);
    CHECK_TEXT("_MEMFILL with an INTEGER, cut", std::string(p, 10), "axyxyxaaaa");
    sub__memfill(&b, b.offset, 10, (intptr_t) "123", 3);
    CHECK_TEXT("_MEMFILL with 3 bytes", std::string(p, 10), "1231231231");
    sub__memfill_nochecks_4(b.offset, 6, 0x44434241);
    CHECK_TEXT("_MEMFILL with a LONG, unchecked", std::string(p, 10), "ABCDAB1231");
    sub__memfill_1(&b, b.offset + 5, 6, 'z');
    CHECK_INT("_MEMFILL past the end", take_error(), 300);
    sub__memfill_1(&b, b.offset, -1, 'z');
    CHECK_INT("_MEMFILL of -1 bytes", take_error(), 301);

    CHECK_INT("_MEMGET: inside", func__memget(&b, b.offset + 2, 4) == p + 2, 1);
    char *fail = (char *)func__memget(&b, b.offset + 8, 4);
    CHECK_INT("_MEMGET past the end: the error", take_error(), 300);
    CHECK_TEXT("_MEMGET past the end: zeros", std::string(fail, 4), std::string(4, 0));
    free(fail);
    mem_block none = {};
    fail = (char *)func__memget(&none, 0, 2);
    CHECK_INT("_MEMGET of a block never set", take_error(), 309);
    free(fail);

    mem_block c = func__memnew(4);
    sub__memcopy(&b, b.offset, 4, &c, c.offset);
    CHECK_TEXT("_MEMCOPY", std::string((char *)c.offset, 4), "ABCD");
    sub__memcopy(&b, b.offset, 5, &c, c.offset);
    CHECK_INT("_MEMCOPY into too little", take_error(), 303);
    mem_block freed = b;
    sub__memfree(&b);
    fail = (char *)func__memget(&freed, freed.offset, 1);
    CHECK_INT("_MEMGET of a freed block", take_error(), 308);
    free(fail);
    sub__memfree(&c);
}

} // namespace memblock_test

int32_t memblock_tests() {
    memblock_test::made_and_freed();
    memblock_test::read_and_filled();
    return libqb_test::finish("memblock");
}
