// Tests of the x86 emulator behind CALL ABSOLUTE (libqb/internal/c/libqb-cpp/x86-emulator.cpp, cpu_call, and
// call_absolute in libqb.cpp). Each test writes 16-bit 8086 machine code into cmem and runs it with call_absolute, as
// a program's CALL ABSOLUTE does, then reads what it wrote. The expected values are the 8086's own meaning of the
// instructions. The emulator knows only MOV, PUSH, POP, far RET and INT; any other opcode shows an alert and ends the
// program, so no test uses one.

#include "check.h"

#include <vector>

namespace x86_emulator_test {

using namespace libqb_test;

// Where the code goes: a segment of cmem that this program does not otherwise use (its static data starts at 66816
// and grows up, its dynamic data starts at 655360 and grows down, and it has neither).
const int32_t code_segment = 0x6000;
// Where the arguments go: an offset in DS, the segment 80 that call_absolute sets and a program's variables are in.
const uint16_t data = 0x8000;

uint8_t *ds(uint16_t offset) {
    return &cmem[1280 + offset];
}
uint16_t word_at(uint16_t offset) {
    uint16_t v;
    memcpy(&v, ds(offset), 2);
    return v;
}
uint32_t dword_at(uint16_t offset) {
    uint32_t v;
    memcpy(&v, ds(offset), 4);
    return v;
}
void set_word(uint16_t offset, uint16_t v) {
    memcpy(ds(offset), &v, 2);
}

// Writes the code at code_segment:0 and runs it with the arguments' offsets in DS, as
// CALL ABSOLUTE (args, VARPTR(code)) does after DEF SEG = code_segment.
void run(const std::vector<uint8_t> &code, const std::vector<uint16_t> &args = {}) {
    memcpy(&cmem[code_segment * 16], code.data(), code.size());
    sub_defseg(code_segment, 1);
    for (size_t i = 0; i < args.size(); i++)
        call_absolute_offsets[i] = args[i];
    call_absolute((int32_t)args.size(), 0);
    sub_defseg(0, 0);
}

void clear_data() {
    memset(ds(data), 0, 0x200);
}

// The reference page's example (tests/reference/examples/absolute_1.bas): the code stores 1234 through its argument.
void store_through_argument() {
    clear_data();
    set_word(data, 7);
    run({0x55,                   // push bp
         0x8B, 0xEC,             // mov bp,sp
         0x8B, 0x5E, 0x06,       // mov bx,[bp+6]
         0xC7, 0x07, 0xD2, 0x04, // mov word [bx],1234
         0x5D,                   // pop bp
         0xCA, 0x02, 0x00},      // retf 2
        {data});
    CHECK_INT("store through argument", word_at(data), 1234);
}

// Two arguments: the first is pushed first, so it is the deeper one, at [bp+8]; the last is at [bp+6].
void copy_first_argument_to_second() {
    clear_data();
    set_word(data, 0xBEEF);
    set_word(data + 2, 0);
    run({0x55, 0x8B, 0xEC,  // push bp; mov bp,sp
         0x8B, 0x5E, 0x08,  // mov bx,[bp+8]
         0x8B, 0x07,        // mov ax,[bx]
         0x8B, 0x5E, 0x06,  // mov bx,[bp+6]
         0x89, 0x07,        // mov [bx],ax
         0x5D,              // pop bp
         0xCA, 0x04, 0x00}, // retf 4
        {data, (uint16_t)(data + 2)});
    CHECK_INT("copy argument: second", word_at(data + 2), 0xBEEF);
    CHECK_INT("copy argument: first unchanged", word_at(data), 0xBEEF);
}

// What call_absolute pushes: the far return address FFFF:FFFF, above the code's own pushed BP.
void return_address_on_the_stack() {
    clear_data();
    run({0x55, 0x8B, 0xEC,       // push bp; mov bp,sp
         0x8B, 0x46, 0x02,       // mov ax,[bp+2]
         0xA3, 0x00, 0x80,       // mov [8000h],ax
         0x8B, 0x46, 0x04,       // mov ax,[bp+4]
         0xA3, 0x02, 0x80,       // mov [8002h],ax
         0x5D, 0xCB});           // pop bp; retf
    CHECK_INT("return offset", word_at(data), 0xFFFF);
    CHECK_INT("return segment", word_at(data + 2), 0xFFFF);
}

// MOV of an 8-bit immediate into AL and AH, and of each to memory, with and without a displacement.
void byte_registers() {
    clear_data();
    run({0xB0, 0x41,       // mov al,41h
         0xB4, 0x42,       // mov ah,42h
         0xBB, 0x00, 0x80, // mov bx,8000h
         0x88, 0x07,       // mov [bx],al
         0x88, 0x67, 0x01, // mov [bx+1],ah
         0xCB});           // retf
    CHECK_INT("mov [bx],al", ds(data)[0], 0x41);
    CHECK_INT("mov [bx+1],ah", ds(data)[1], 0x42);
}

// The operand-size prefix 66h: a 32-bit immediate into EAX, and EAX to memory.
void operand_size_prefix() {
    clear_data();
    run({0x66, 0xB8, 0x78, 0x56, 0x34, 0x12, // mov eax,12345678h
         0xBB, 0x00, 0x80,                   // mov bx,8000h
         0x66, 0x89, 0x07,                   // mov [bx],eax
         0x66, 0xA3, 0x04, 0x80,             // mov [8004h],eax
         0xCB});
    CHECK_INT("mov [bx],eax", dword_at(data), 0x12345678);
    CHECK_INT("mov [moffs],eax", dword_at(data + 4), 0x12345678);
}

// MOV between the accumulator and a direct address (A0h to A3h).
void direct_addresses() {
    clear_data();
    set_word(data, 0x1234);
    ds(data)[4] = 0x7F;
    run({0xA1, 0x00, 0x80, // mov ax,[8000h]
         0xA3, 0x02, 0x80, // mov [8002h],ax
         0xA0, 0x04, 0x80, // mov al,[8004h]
         0xA2, 0x05, 0x80, // mov [8005h],al
         0xCB});
    CHECK_INT("mov [moffs],ax", word_at(data + 2), 0x1234);
    CHECK_INT("mov [moffs],al", ds(data)[5], 0x7F);
}

// MOV of an immediate to memory (C6h, C7h), with an 8-bit and a 16-bit displacement.
void immediate_to_memory() {
    clear_data();
    run({0xBB, 0x00, 0x80,                   // mov bx,8000h
         0xC6, 0x47, 0x04, 0x99,             // mov byte [bx+4],99h
         0xC7, 0x87, 0x00, 0x01, 0xCD, 0xAB, // mov word [bx+100h],0ABCDh
         0xCB});
    CHECK_INT("mov byte [bx+4]", ds(data)[4], 0x99);
    CHECK_INT("mov word [bx+100h]", word_at(data + 0x100), 0xABCD);
}

// Register to register (mod 11), and the address [bx+si].
void register_operands_and_base_index() {
    clear_data();
    run({0xBB, 0x34, 0x12, // mov bx,1234h
         0x8B, 0xC3,       // mov ax,bx
         0xA3, 0x00, 0x80, // mov [8000h],ax
         0xBB, 0x00, 0x80, // mov bx,8000h
         0xBE, 0x10, 0x00, // mov si,10h
         0x89, 0x00,       // mov [bx+si],ax
         0xCB});
    CHECK_INT("mov ax,bx", word_at(data), 0x1234);
    CHECK_INT("mov [bx+si],ax", word_at(data + 0x10), 0x1234);
}

// PUSH of an immediate, sign-extended from 8 bits by 6Ah, and POP into registers; 32-bit PUSH and POP.
void push_and_pop() {
    clear_data();
    run({0x68, 0x34, 0x12,                   // push 1234h
         0x58,                               // pop ax
         0x6A, 0xFF,                         // push -1
         0x5B,                               // pop bx
         0xA3, 0x00, 0x80,                   // mov [8000h],ax
         0x89, 0x1E, 0x02, 0x80,             // mov [8002h],bx
         0x66, 0x68, 0xEF, 0xBE, 0xAD, 0xDE, // push dword 0DEADBEEFh
         0x66, 0x58,                         // pop eax
         0x66, 0xA3, 0x04, 0x80,             // mov [8004h],eax
         0xCB});
    CHECK_INT("push imm16; pop ax", word_at(data), 0x1234);
    CHECK_INT("push imm8 sign-extended; pop bx", word_at(data + 2), 0xFFFF);
    CHECK_INT("push imm32; pop eax", dword_at(data + 4), 0xDEADBEEF);
}

// PUSH and POP of memory (FF /6, 8F /0).
void push_and_pop_memory() {
    clear_data();
    set_word(data, 0x5151);
    run({0xBB, 0x00, 0x80, // mov bx,8000h
         0xFF, 0x37,       // push word [bx]
         0x8F, 0x47, 0x02, // pop word [bx+2]
         0xCB});
    CHECK_INT("push [bx]; pop [bx+2]", word_at(data + 2), 0x5151);
}

// MOV into ES, and an ES override that writes outside DS.
void segment_override() {
    const int32_t other = 0x7000;
    cmem[other * 16 + 0x10] = 0;
    run({0xB8, 0x00, 0x70, // mov ax,7000h
         0x8E, 0xC0,       // mov es,ax
         0xBF, 0x10, 0x00, // mov di,10h
         0xB0, 0x5A,       // mov al,5Ah
         0x26, 0x88, 0x05, // mov es:[di],al
         0xCB});
    CHECK_INT("mov es:[di],al", cmem[other * 16 + 0x10], 0x5A);
}

// The addressing forms. The registers the forms use, set by set_registers; the high halves of the 32-bit registers
// are 0, since call_absolute clears the CPU.
const uint16_t AX = 0x8100, CX = 0x8200, DX = 0x8300, BX = 0x8000, BP = 0x0100, SI = 0x0400, DI = 0x0600;
const uint16_t D8 = 0x04, D16 = 0x0200, DIRECT = 0x8800;
const int32_t ss_base = 0xFFFF * 16; // the stack segment call_absolute sets

void bytes(std::vector<uint8_t> &code, uint32_t v, int n) {
    for (int k = 0; k < n; k++)
        code.push_back((uint8_t)(v >> (8 * k)));
}

std::vector<uint8_t> set_registers() {
    std::vector<uint8_t> code;
    const uint8_t ops[] = {0xB8, 0xB9, 0xBA, 0xBB, 0xBD, 0xBE, 0xBF};
    const uint16_t values[] = {AX, CX, DX, BX, BP, SI, DI};
    for (int k = 0; k < 7; k++) {
        code.push_back(ops[k]);
        bytes(code, values[k], 2);
    }
    return code;
}

// MOV r/m,imm of `size` bits (C6h, C7h, 66h C7h), with the address prefix 67h when a32, then RETF; and the place in
// cmem it must write, given the form's offset and whether it is in the stack segment.
void store_and_check(const std::string &name, int size, bool a32, const std::vector<uint8_t> &modrm_and_disp,
                     uint16_t offset, bool in_ss) {
    const uint32_t value = size == 8 ? 0x5A : size == 16 ? 0xA55A : 0x12345678;
    uint8_t *at = in_ss ? &cmem[ss_base + offset] : ds(offset);
    memset(at, 0, 5);
    std::vector<uint8_t> code = set_registers();
    if (size == 32)
        code.push_back(0x66);
    if (a32)
        code.push_back(0x67);
    code.push_back(size == 8 ? 0xC6 : 0xC7);
    code.insert(code.end(), modrm_and_disp.begin(), modrm_and_disp.end());
    bytes(code, value, size / 8);
    code.push_back(0xCB);
    run(code);
    uint32_t got = 0;
    memcpy(&got, at, size / 8);
    CHECK_INT(name.c_str(), got, value);
    CHECK_INT((name + ": the byte after").c_str(), at[size / 8], 0);
    memset(at, 0, 5);
}

// Every 16-bit form (mod 0 to 2, r/m 0 to 7) for each operand size. [bp+...] is in the stack segment.
void addressing_forms_16() {
    for (int size : {8, 16, 32}) {
        for (int mod = 0; mod <= 2; mod++) {
            for (int rm = 0; rm <= 7; rm++) {
                const uint16_t base[] = {(uint16_t)(BX + SI), (uint16_t)(BX + DI), (uint16_t)(BP + SI),
                                         (uint16_t)(BP + DI), SI, DI, BP, BX};
                bool in_ss = rm == 2 || rm == 3 || (rm == 6 && mod != 0);
                std::vector<uint8_t> m = {(uint8_t)(mod << 6 | rm)};
                uint16_t offset = base[rm];
                if (mod == 0 && rm == 6) {
                    offset = DIRECT;
                    bytes(m, DIRECT, 2);
                } else if (mod == 1) {
                    offset += D8;
                    bytes(m, D8, 1);
                } else if (mod == 2) {
                    offset += D16;
                    bytes(m, D16, 2);
                }
                std::string name = "a16 mod " + std::to_string(mod) + " r/m " + std::to_string(rm) + ", " +
                                   std::to_string(size) + " bits";
                store_and_check(name, size, false, m, offset, in_ss);
            }
        }
    }
    // A negative 8-bit displacement is sign-extended: [bx-4].
    store_and_check("a16 [bx-4]", 16, false, {0x47, 0xFC}, BX - 4, false);
}

// The 32-bit forms (prefix 67h) without a SIB byte: [reg32], [disp32], [reg32+disp8], [reg32+disp32].
void addressing_forms_32() {
    const uint16_t reg[] = {AX, CX, DX, BX, 0, BP, SI, DI};
    for (int mod = 0; mod <= 2; mod++) {
        for (int rm = 0; rm <= 7; rm++) {
            if (rm == 4)
                continue; // a SIB byte follows: sib_forms
            bool in_ss = rm == 5 && mod != 0;
            std::vector<uint8_t> m = {(uint8_t)(mod << 6 | rm)};
            uint16_t offset = reg[rm];
            if (mod == 0 && rm == 5) {
                offset = DIRECT;
                bytes(m, DIRECT, 4);
            } else if (mod == 1) {
                offset += D8;
                bytes(m, D8, 1);
            } else if (mod == 2) {
                offset += D16;
                bytes(m, D16, 4);
            }
            std::string name = "a32 mod " + std::to_string(mod) + " r/m " + std::to_string(rm);
            store_and_check(name + ", 8 bits", 8, true, m, offset, in_ss);
            store_and_check(name + ", 16 bits", 16, true, m, offset, in_ss);
            store_and_check(name + ", 32 bits", 32, true, m, offset, in_ss);
        }
    }
}

// The SIB byte: base EBX, index ESI, each scale; base 5 with mod 0, which takes a disp32 and no base.
void sib_forms() {
    for (int scale = 0; scale <= 3; scale++) {
        uint8_t sib = (uint8_t)(scale << 6 | 6 << 3 | 3);         // [ebx+esi*2^scale]
        uint8_t sib_no_base = (uint8_t)(scale << 6 | 6 << 3 | 5); // [esi*2^scale+disp32]
        uint16_t index = (uint16_t)(SI << scale);
        std::string s = " scale " + std::to_string(1 << scale);
        for (int size : {8, 16, 32}) {
            std::string z = ", " + std::to_string(size) + " bits";
            store_and_check("sib mod 0" + s + z, size, true, {0x04, sib}, BX + index, false);
            std::vector<uint8_t> m = {0x04, sib_no_base};
            bytes(m, DIRECT, 4);
            store_and_check("sib mod 0 no base" + s + z, size, true, m, DIRECT + index, false);
            store_and_check("sib mod 1" + s + z, size, true, {0x44, sib, D8}, BX + index + D8, false);
            m = {0x84, sib};
            bytes(m, D16, 4);
            store_and_check("sib mod 2" + s + z, size, true, m, BX + index + D16, false);
        }
    }
}

// The segment prefixes: CS, SS, DS (which also moves [bp] to DS), FS and GS, after MOV into FS and GS.
void segment_prefixes() {
    uint8_t *cs_at = &cmem[code_segment * 16 + 0x100];
    *cs_at = 0;
    run({0x2E, 0xC6, 0x06, 0x00, 0x01, 0x11, 0xCB}); // mov byte cs:[100h],11h; retf
    CHECK_INT("cs:", *cs_at, 0x11);

    uint8_t *ss_at = &cmem[ss_base + BX];
    *ss_at = 0;
    std::vector<uint8_t> code = set_registers();
    code.insert(code.end(), {0x36, 0xC6, 0x07, 0x22, 0xCB}); // mov byte ss:[bx],22h
    run(code);
    CHECK_INT("ss:[bx]", *ss_at, 0x22);

    *ds(BP + D8) = 0;
    code = set_registers();
    code.insert(code.end(), {0x3E, 0xC6, 0x46, D8, 0x33, 0xCB}); // mov byte ds:[bp+4],33h
    run(code);
    CHECK_INT("ds:[bp+4]", *ds(BP + D8), 0x33);

    uint8_t *fs_at = &cmem[0x7100 * 16 + 0x10];
    uint8_t *gs_at = &cmem[0x7200 * 16 + 0x10];
    *fs_at = *gs_at = 0;
    run({0xB8, 0x00, 0x71, 0x8E, 0xE0,       // mov ax,7100h; mov fs,ax
         0xB8, 0x00, 0x72, 0x8E, 0xE8,       // mov ax,7200h; mov gs,ax
         0x64, 0xC6, 0x06, 0x10, 0x00, 0x44, // mov byte fs:[10h],44h
         0x65, 0xC6, 0x06, 0x10, 0x00, 0x55, // mov byte gs:[10h],55h
         0xCB});
    CHECK_INT("fs:", *fs_at, 0x44);
    CHECK_INT("gs:", *gs_at, 0x55);
}

// The segment registers: what PUSH of each gives, MOV from one, and POP into each (read back with PUSH).
void segment_registers() {
    clear_data();
    run({0x0E, 0x58, 0xA3, 0x00, 0x80,       // push cs; pop ax; mov [8000h],ax
         0x16, 0x58, 0xA3, 0x02, 0x80,       // push ss; pop ax; mov [8002h],ax
         0x1E, 0x58, 0xA3, 0x04, 0x80,       // push ds; pop ax; mov [8004h],ax
         0xB8, 0x00, 0x70, 0x8E, 0xC0,       // mov ax,7000h; mov es,ax
         0x06, 0x58, 0xA3, 0x06, 0x80,       // push es; pop ax; mov [8006h],ax
         0x8C, 0xC1, 0x89, 0x0E, 0x08, 0x80, // mov cx,es; mov [8008h],cx
         0xCB});
    CHECK_INT("push cs", word_at(data), code_segment);
    CHECK_INT("push ss", word_at(data + 2), 0xFFFF);
    CHECK_INT("push ds", word_at(data + 4), 80);
    CHECK_INT("push es", word_at(data + 6), 0x7000);
    CHECK_INT("mov cx,es", word_at(data + 8), 0x7000);

    clear_data();
    run({0x68, 0x11, 0x11, 0x07, 0x06, 0x58, 0xA3, 0x00, 0x80,             // push 1111h; pop es; push es; pop ax
         0x68, 0x22, 0x22, 0x0F, 0xA1, 0x0F, 0xA0, 0x58, 0xA3, 0x02, 0x80, // pop fs; push fs
         0x68, 0x33, 0x33, 0x0F, 0xA9, 0x0F, 0xA8, 0x58, 0xA3, 0x04, 0x80, // pop gs; push gs
         0x68, 0x44, 0x44, 0x17, 0x16, 0x58, 0xA3, 0x06, 0x80,             // pop ss; push ss
         0x68, 0x55, 0x55, 0x1F, 0x1E, 0x58,                               // pop ds; push ds; pop ax
         0x6A, 0x50, 0x1F, 0xA3, 0x08, 0x80,                               // push 80; pop ds; mov [8008h],ax
         0xCB});
    CHECK_INT("pop es", word_at(data), 0x1111);
    CHECK_INT("pop fs", word_at(data + 2), 0x2222);
    CHECK_INT("pop gs", word_at(data + 4), 0x3333);
    CHECK_INT("pop ss", word_at(data + 6), 0x4444);
    CHECK_INT("pop ds", word_at(data + 8), 0x5555);
}

// Loads from memory into registers (8Ah, 8Bh, 66h 8Bh, 66h A1h), and 32-bit PUSH and POP of memory.
void loads() {
    clear_data();
    ds(data)[0] = 0x77;
    set_word(data + 2, 0x6655);
    uint32_t d = 0xCAFEF00D;
    memcpy(ds(data + 4), &d, 4);
    run({0xBB, 0x00, 0x80,             // mov bx,8000h
         0x8A, 0x0F,                   // mov cl,[bx]
         0x88, 0x4F, 0x10,             // mov [bx+10h],cl
         0x8B, 0x57, 0x02,             // mov dx,[bx+2]
         0x89, 0x57, 0x12,             // mov [bx+12h],dx
         0x66, 0x8B, 0x77, 0x04,       // mov esi,[bx+4]
         0x66, 0x89, 0x77, 0x14,       // mov [bx+14h],esi
         0x66, 0xA1, 0x04, 0x80,       // mov eax,[8004h]
         0x66, 0xA3, 0x18, 0x80,       // mov [8018h],eax
         0x66, 0xFF, 0x77, 0x04,       // push dword [bx+4]
         0x66, 0x8F, 0x47, 0x1C,       // pop dword [bx+1Ch]
         0xCB});
    CHECK_INT("mov cl,[bx]", ds(data)[0x10], 0x77);
    CHECK_INT("mov dx,[bx+2]", word_at(data + 0x12), 0x6655);
    CHECK_INT("mov esi,[bx+4]", dword_at(data + 0x14), 0xCAFEF00D);
    CHECK_INT("mov eax,[moffs]", dword_at(data + 0x18), 0xCAFEF00D);
    CHECK_INT("push dword [bx+4]; pop dword [bx+1Ch]", dword_at(data + 0x1C), 0xCAFEF00D);
}

// Register operands of 8 and 32 bits (mod 11), PUSH of a 32-bit register, and INT 33h function 0 (reset the
// mouse), which call_int answers without touching the mouse: AX = FFFFh (a mouse is there), BX = 3 (buttons).
void registers_and_interrupt() {
    clear_data();
    run({0xB0, 0x5A, 0x88, 0xC3,                   // mov al,5Ah; mov bl,al
         0x88, 0x1E, 0x00, 0x80,                   // mov [8000h],bl
         0x66, 0xB8, 0x78, 0x56, 0x34, 0x12,       // mov eax,12345678h
         0x66, 0x89, 0xC1,                         // mov ecx,eax
         0x66, 0x89, 0x0E, 0x04, 0x80,             // mov [8004h],ecx
         0x66, 0x50, 0x66, 0x5A,                   // push eax; pop edx
         0x66, 0x89, 0x16, 0x08, 0x80,             // mov [8008h],edx
         0xB8, 0x00, 0x00, 0xCD, 0x33,             // mov ax,0; int 33h
         0xA3, 0x0C, 0x80, 0x89, 0x1E, 0x0E, 0x80, // mov [800Ch],ax; mov [800Eh],bx
         0xCB});
    CHECK_INT("mov bl,al", ds(data)[0], 0x5A);
    CHECK_INT("mov ecx,eax", dword_at(data + 4), 0x12345678);
    CHECK_INT("push eax; pop edx", dword_at(data + 8), 0x12345678);
    CHECK_INT("int 33h: ax", word_at(data + 0xC), 0xFFFF);
    CHECK_INT("int 33h: bx", word_at(data + 0xE), 3);
}

// MOV into DS moves where plain addresses go; MOV into SS moves where PUSH writes.
void mov_into_ds_and_ss() {
    uint8_t *ds_at = &cmem[0x7300 * 16 + 0x10];
    uint8_t *ss_at = &cmem[0x7400 * 16 + 0xFE];
    *ds_at = 0;
    ss_at[0] = ss_at[1] = 0;
    run({0xB8, 0x00, 0x73, 0x8E, 0xD8,       // mov ax,7300h; mov ds,ax
         0xC6, 0x06, 0x10, 0x00, 0x66,       // mov byte [10h],66h
         0xB8, 0x00, 0x74, 0x8E, 0xD0,       // mov ax,7400h; mov ss,ax
         0xBC, 0x00, 0x01, 0x68, 0x34, 0x12, // mov sp,100h; push 1234h
         0xCB});
    CHECK_INT("mov ds,ax", *ds_at, 0x66);
    uint16_t pushed;
    memcpy(&pushed, ss_at, 2);
    CHECK_INT("mov ss,ax; push", pushed, 0x1234);
}

// A second CALL ABSOLUTE starts from a clean CPU: registers set by the first are zero.
void each_call_starts_clean() {
    clear_data();
    run({0xBE, 0x34, 0x12, 0xCB}); // mov si,1234h; retf
    run({0x89, 0x36, 0x00, 0x80,   // mov [8000h],si
         0xCB});
    CHECK_INT("si after a new call", word_at(data), 0);
}

} // namespace x86_emulator_test

int32_t x86_emulator_tests() {
    using namespace x86_emulator_test;
    store_through_argument();
    copy_first_argument_to_second();
    return_address_on_the_stack();
    byte_registers();
    operand_size_prefix();
    direct_addresses();
    immediate_to_memory();
    register_operands_and_base_index();
    push_and_pop();
    push_and_pop_memory();
    segment_override();
    addressing_forms_16();
    addressing_forms_32();
    sib_forms();
    segment_prefixes();
    segment_registers();
    loads();
    registers_and_interrupt();
    mov_into_ds_and_ss();
    each_call_starts_clean();
    return libqb_test::finish("x86_emulator");
}
