// x86 Virtual CMEM emulation
// Note: x86 CPU emulation is still experimental and is not available in QB64 yet.

#include "libqb-common.h"

#include "x86-emulator.h"

#include "cmem.h"
#include "gui.h"
#include "qbs.h"

#include <cstdint>
#include <cstdlib>
#include <cstring>

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int8 = int8_t;
using int32 = int32_t;
using uint8 = uint8_t;
using uint16 = uint16_t;
using uint32 = uint32_t;

// libqb.cpp defines the CPU and its register tables (x86-emulator.h) and DEF SEG's segment; the program's qbx.cpp
// the argument offsets.
extern uint8 *defseg;
extern uint16 call_absolute_offsets[256];

uint8 *ip;
uint8 *seg;    // default segment (DS unless overridden)
uint8 *seg_bp; // the segment bp will be accessed from (SS unless overridden)

int32_t emu_a32;
int32_t emu_b32; // size of data to read/write in bits is 32

uint32 sib() {
    static uint32 i; // sib byte
    i = *ip++;
    switch (i >> 6) {
    case 0:
        return *reg32[i & 7] + *reg32[i >> 3 & 7];
        break;
    case 1:
        return *reg32[i & 7] + (*reg32[i >> 3 & 7] << 1);
        break;
    case 2:
        return *reg32[i & 7] + (*reg32[i >> 3 & 7] << 2);
        break;
    case 3:
        return *reg32[i & 7] + (*reg32[i >> 3 & 7] << 3);
        break;
    }

    return 0;
}

uint32 sib_mod0() {
    // Note: Called when top 2 bits of rm byte before sib byte were 0, base register is ignored
    //      and replaced with an int32 following the sib byte
    static uint32 i; // sib byte
    i = *ip++;
    if ((i & 7) == 5) {
        switch (i >> 6) {
        case 0:
            return (*(uint32 *)((ip += 4) - 4)) + *reg32[i >> 3 & 7];
            break;
        case 1:
            return (*(uint32 *)((ip += 4) - 4)) + (*reg32[i >> 3 & 7] << 1);
            break;
        case 2:
            return (*(uint32 *)((ip += 4) - 4)) + (*reg32[i >> 3 & 7] << 2);
            break;
        case 3:
            return (*(uint32 *)((ip += 4) - 4)) + (*reg32[i >> 3 & 7] << 3);
            break;
        }
    }
    switch (i >> 6) {
    case 0:
        return *reg32[i & 7] + *reg32[i >> 3 & 7];
        break;
    case 1:
        return *reg32[i & 7] + (*reg32[i >> 3 & 7] << 1);
        break;
    case 2:
        return *reg32[i & 7] + (*reg32[i >> 3 & 7] << 2);
        break;
    case 3:
        return *reg32[i & 7] + (*reg32[i >> 3 & 7] << 3);
        break;
    }

    return 0;
}

uint8 *rm8() {
    static uint32 i; // r/m byte
    i = *ip++;
    switch (i >> 6) {
    case 3:
        return reg8[i & 7];
        break;
    case 0:
        if (emu_a32) {
            switch (i & 7) {
            case 0:
                return seg + cpu.ax;
                break;
            case 1:
                return seg + cpu.cx;
                break;
            case 2:
                return seg + cpu.dx;
                break;
            case 3:
                return seg + cpu.bx;
                break;
            case 4:
                return seg + (uint16)sib_mod0();
                break;
            case 5:
                return seg + (*(uint16 *)((ip += 4) - 4));
                break;
            case 6:
                return seg + cpu.si;
                break;
            case 7:
                return seg + cpu.di;
                break;
            }
        } else {
            switch (i & 7) {
            case 0:
                return seg + ((uint16)(cpu.bx + cpu.si));
                break;
            case 1:
                return seg + ((uint16)(cpu.bx + cpu.di));
                break;
            case 2:
                return seg_bp + ((uint16)(cpu.bp + cpu.si));
                break;
            case 3:
                return seg_bp + ((uint16)(cpu.bp + cpu.di));
                break;
            case 4:
                return seg + cpu.si;
                break;
            case 5:
                return seg + cpu.di;
                break;
            case 6:
                return seg + (*(uint16 *)((ip += 2) - 2));
                break;
            case 7:
                return seg + cpu.bx;
                break;
            }
        }
        break;
    case 1:
        if (emu_a32) {
            switch (i & 7) {
            case 0:
                return seg + ((uint16)(cpu.eax + *(int8 *)ip++));
                break;
            case 1:
                return seg + ((uint16)(cpu.ecx + *(int8 *)ip++));
                break;
            case 2:
                return seg + ((uint16)(cpu.edx + *(int8 *)ip++));
                break;
            case 3:
                return seg + ((uint16)(cpu.ebx + *(int8 *)ip++));
                break;
            case 4:
                i = sib();
                return seg + ((uint16)(i + *(int8 *)ip++));
                break;
            case 5:
                return seg_bp + ((uint16)(cpu.ebp + *(int8 *)ip++));
                break;
            case 6:
                return seg + ((uint16)(cpu.esi + *(int8 *)ip++));
                break;
            case 7:
                return seg + ((uint16)(cpu.edi + *(int8 *)ip++));
                break;
            }
        } else {
            switch (i & 7) {
            case 0:
                return seg + ((uint16)(cpu.bx + cpu.si + *(int8 *)ip++));
                break;
            case 1:
                return seg + ((uint16)(cpu.bx + cpu.di + *(int8 *)ip++));
                break;
            case 2:
                return seg_bp + ((uint16)(cpu.bp + cpu.si + *(int8 *)ip++));
                break;
            case 3:
                return seg_bp + ((uint16)(cpu.bp + cpu.di + *(int8 *)ip++));
                break;
            case 4:
                return seg + ((uint16)(cpu.si + *(int8 *)ip++));
                break;
            case 5:
                return seg + ((uint16)(cpu.di + *(int8 *)ip++));
                break;
            case 6:
                return seg_bp + ((uint16)(cpu.bp + *(int8 *)ip++));
                break;
            case 7:
                return seg + ((uint16)(cpu.bx + *(int8 *)ip++));
                break;
            }
        }
        break;
    case 2:
        if (emu_a32) {
            switch (i & 7) {
            case 0:
                return seg + ((uint16)(cpu.eax + *(uint32 *)((ip += 4) - 4)));
                break;
            case 1:
                return seg + ((uint16)(cpu.ecx + *(uint32 *)((ip += 4) - 4)));
                break;
            case 2:
                return seg + ((uint16)(cpu.edx + *(uint32 *)((ip += 4) - 4)));
                break;
            case 3:
                return seg + ((uint16)(cpu.ebx + *(uint32 *)((ip += 4) - 4)));
                break;
            case 4:
                i = sib();
                return seg + ((uint16)(i + *(uint32 *)((ip += 4) - 4)));
                break;
            case 5:
                return seg_bp + ((uint16)(cpu.ebp + *(uint32 *)((ip += 4) - 4)));
                break;
            case 6:
                return seg + ((uint16)(cpu.esi + *(uint32 *)((ip += 4) - 4)));
                break;
            case 7:
                return seg + ((uint16)(cpu.edi + *(uint32 *)((ip += 4) - 4)));
                break;
            }
        } else {
            switch (i & 7) {
            case 0:
                return seg + ((uint16)(cpu.bx + cpu.si + *(uint16 *)((ip += 2) - 2)));
                break;
            case 1:
                return seg + ((uint16)(cpu.bx + cpu.di + *(uint16 *)((ip += 2) - 2)));
                break;
            case 2:
                return seg_bp + ((uint16)(cpu.bp + cpu.si + *(uint16 *)((ip += 2) - 2)));
                break;
            case 3:
                return seg_bp + ((uint16)(cpu.bp + cpu.di + *(uint16 *)((ip += 2) - 2)));
                break;
            case 4:
                return seg + ((uint16)(cpu.si + *(uint16 *)((ip += 2) - 2)));
                break;
            case 5:
                return seg + ((uint16)(cpu.di + *(uint16 *)((ip += 2) - 2)));
                break;
            case 6:
                return seg_bp + ((uint16)(cpu.bp + *(uint16 *)((ip += 2) - 2)));
                break;
            case 7:
                return seg + ((uint16)(cpu.bx + *(uint16 *)((ip += 2) - 2)));
                break;
            }
        }
        break;
    }

    return nullptr;
}

uint16 *rm16() {
    static int32 i; // r/m byte
    i = *ip;
    switch (i >> 6) {
    case 3:
        ip++;
        return reg16[i & 7];
        break;
    case 0:
        ip++;
        if (emu_a32) {
            switch (i & 7) {
            case 0:
                return (uint16 *)(seg + cpu.ax);
                break;
            case 1:
                return (uint16 *)(seg + cpu.cx);
                break;
            case 2:
                return (uint16 *)(seg + cpu.dx);
                break;
            case 3:
                return (uint16 *)(seg + cpu.bx);
                break;
            case 4:
                return (uint16 *)(seg + (uint16)sib_mod0());
                break;
            case 5:
                return (uint16 *)(seg + (*(uint16 *)((ip += 4) - 4)));
                break;
            case 6:
                return (uint16 *)(seg + cpu.si);
                break;
            case 7:
                return (uint16 *)(seg + cpu.di);
                break;
            }
        } else {
            switch (i & 7) {
            case 0:
                return (uint16 *)(seg + ((uint16)(cpu.bx + cpu.si)));
                break;
            case 1:
                return (uint16 *)(seg + ((uint16)(cpu.bx + cpu.di)));
                break;
            case 2:
                return (uint16 *)(seg_bp + ((uint16)(cpu.bp + cpu.si)));
                break;
            case 3:
                return (uint16 *)(seg_bp + ((uint16)(cpu.bp + cpu.di)));
                break;
            case 4:
                return (uint16 *)(seg + cpu.si);
                break;
            case 5:
                return (uint16 *)(seg + cpu.di);
                break;
            case 6:
                return (uint16 *)(seg + (*(uint16 *)((ip += 2) - 2)));
                break;
            case 7:
                return (uint16 *)(seg + cpu.bx);
                break;
            }
        }
        break;
    case 1:
        ip++;
        if (emu_a32) {
            switch (i & 7) {
            case 0:
                return (uint16 *)(seg + ((uint16)(cpu.eax + *(int8 *)ip++)));
                break;
            case 1:
                return (uint16 *)(seg + ((uint16)(cpu.ecx + *(int8 *)ip++)));
                break;
            case 2:
                return (uint16 *)(seg + ((uint16)(cpu.edx + *(int8 *)ip++)));
                break;
            case 3:
                return (uint16 *)(seg + ((uint16)(cpu.ebx + *(int8 *)ip++)));
                break;
            case 4:
                i = sib();
                return (uint16 *)(seg + ((uint16)(i + *(int8 *)ip++)));
                break;
            case 5:
                return (uint16 *)(seg_bp + ((uint16)(cpu.ebp + *(int8 *)ip++)));
                break;
            case 6:
                return (uint16 *)(seg + ((uint16)(cpu.esi + *(int8 *)ip++)));
                break;
            case 7:
                return (uint16 *)(seg + ((uint16)(cpu.edi + *(int8 *)ip++)));
                break;
            }
        } else {
            switch (i & 7) {
            case 0:
                return (uint16 *)(seg + ((uint16)(cpu.bx + cpu.si + *(int8 *)ip++)));
                break;
            case 1:
                return (uint16 *)(seg + ((uint16)(cpu.bx + cpu.di + *(int8 *)ip++)));
                break;
            case 2:
                return (uint16 *)(seg_bp + ((uint16)(cpu.bp + cpu.si + *(int8 *)ip++)));
                break;
            case 3:
                return (uint16 *)(seg_bp + ((uint16)(cpu.bp + cpu.di + *(int8 *)ip++)));
                break;
            case 4:
                return (uint16 *)(seg + ((uint16)(cpu.si + *(int8 *)ip++)));
                break;
            case 5:
                return (uint16 *)(seg + ((uint16)(cpu.di + *(int8 *)ip++)));
                break;
            case 6:
                return (uint16 *)(seg_bp + ((uint16)(cpu.bp + *(int8 *)ip++)));
                break;
            case 7:
                return (uint16 *)(seg + ((uint16)(cpu.bx + *(int8 *)ip++)));
                break;
            }
        }
        break;
    case 2:
        ip++;
        if (emu_a32) {
            switch (i & 7) {
            case 0:
                return (uint16 *)(seg + ((uint16)(cpu.eax + *(uint32 *)((ip += 4) - 4))));
                break;
            case 1:
                return (uint16 *)(seg + ((uint16)(cpu.ecx + *(uint32 *)((ip += 4) - 4))));
                break;
            case 2:
                return (uint16 *)(seg + ((uint16)(cpu.edx + *(uint32 *)((ip += 4) - 4))));
                break;
            case 3:
                return (uint16 *)(seg + ((uint16)(cpu.ebx + *(uint32 *)((ip += 4) - 4))));
                break;
            case 4:
                i = sib();
                return (uint16 *)(seg + ((uint16)(i + *(uint32 *)((ip += 4) - 4))));
                break;
            case 5:
                return (uint16 *)(seg_bp + ((uint16)(cpu.ebp + *(uint32 *)((ip += 4) - 4))));
                break;
            case 6:
                return (uint16 *)(seg + ((uint16)(cpu.esi + *(uint32 *)((ip += 4) - 4))));
                break;
            case 7:
                return (uint16 *)(seg + ((uint16)(cpu.edi + *(uint32 *)((ip += 4) - 4))));
                break;
            }
        } else {
            switch (i & 7) {
            case 0:
                return (uint16 *)(seg + ((uint16)(cpu.bx + cpu.si + *(uint16 *)((ip += 2) - 2))));
                break;
            case 1:
                return (uint16 *)(seg + ((uint16)(cpu.bx + cpu.di + *(uint16 *)((ip += 2) - 2))));
                break;
            case 2:
                return (uint16 *)(seg_bp + ((uint16)(cpu.bp + cpu.si + *(uint16 *)((ip += 2) - 2))));
                break;
            case 3:
                return (uint16 *)(seg_bp + ((uint16)(cpu.bp + cpu.di + *(uint16 *)((ip += 2) - 2))));
                break;
            case 4:
                return (uint16 *)(seg + ((uint16)(cpu.si + *(uint16 *)((ip += 2) - 2))));
                break;
            case 5:
                return (uint16 *)(seg + ((uint16)(cpu.di + *(uint16 *)((ip += 2) - 2))));
                break;
            case 6:
                return (uint16 *)(seg_bp + ((uint16)(cpu.bp + *(uint16 *)((ip += 2) - 2))));
                break;
            case 7:
                return (uint16 *)(seg + ((uint16)(cpu.bx + *(uint16 *)((ip += 2) - 2))));
                break;
            }
        }
        break;
    }

    return nullptr;
}

uint32 *rm32() {
    static int32 i; // r/m byte
    i = *ip;
    switch (i >> 6) {
    case 3:
        ip++;
        return reg32[i & 7];
        break;
    case 0:
        ip++;
        if (emu_a32) {
            switch (i & 7) {
            case 0:
                return (uint32 *)(seg + cpu.ax);
                break;
            case 1:
                return (uint32 *)(seg + cpu.cx);
                break;
            case 2:
                return (uint32 *)(seg + cpu.dx);
                break;
            case 3:
                return (uint32 *)(seg + cpu.bx);
                break;
            case 4:
                return (uint32 *)(seg + (uint16)sib_mod0());
                break;
            case 5:
                return (uint32 *)(seg + (*(uint16 *)((ip += 4) - 4)));
                break;
            case 6:
                return (uint32 *)(seg + cpu.si);
                break;
            case 7:
                return (uint32 *)(seg + cpu.di);
                break;
            }
        } else {
            switch (i & 7) {
            case 0:
                return (uint32 *)(seg + ((uint16)(cpu.bx + cpu.si)));
                break;
            case 1:
                return (uint32 *)(seg + ((uint16)(cpu.bx + cpu.di)));
                break;
            case 2:
                return (uint32 *)(seg_bp + ((uint16)(cpu.bp + cpu.si)));
                break;
            case 3:
                return (uint32 *)(seg_bp + ((uint16)(cpu.bp + cpu.di)));
                break;
            case 4:
                return (uint32 *)(seg + cpu.si);
                break;
            case 5:
                return (uint32 *)(seg + cpu.di);
                break;
            case 6:
                return (uint32 *)(seg + (*(uint16 *)((ip += 2) - 2)));
                break;
            case 7:
                return (uint32 *)(seg + cpu.bx);
                break;
            }
        }
        break;
    case 1:
        ip++;
        if (emu_a32) {
            switch (i & 7) {
            case 0:
                return (uint32 *)(seg + ((uint16)(cpu.eax + *(int8 *)ip++)));
                break;
            case 1:
                return (uint32 *)(seg + ((uint16)(cpu.ecx + *(int8 *)ip++)));
                break;
            case 2:
                return (uint32 *)(seg + ((uint16)(cpu.edx + *(int8 *)ip++)));
                break;
            case 3:
                return (uint32 *)(seg + ((uint16)(cpu.ebx + *(int8 *)ip++)));
                break;
            case 4:
                i = sib();
                return (uint32 *)(seg + ((uint16)(i + *(int8 *)ip++)));
                break;
            case 5:
                return (uint32 *)(seg_bp + ((uint16)(cpu.ebp + *(int8 *)ip++)));
                break;
            case 6:
                return (uint32 *)(seg + ((uint16)(cpu.esi + *(int8 *)ip++)));
                break;
            case 7:
                return (uint32 *)(seg + ((uint16)(cpu.edi + *(int8 *)ip++)));
                break;
            }
        } else {
            switch (i & 7) {
            case 0:
                return (uint32 *)(seg + ((uint16)(cpu.bx + cpu.si + *(int8 *)ip++)));
                break;
            case 1:
                return (uint32 *)(seg + ((uint16)(cpu.bx + cpu.di + *(int8 *)ip++)));
                break;
            case 2:
                return (uint32 *)(seg_bp + ((uint16)(cpu.bp + cpu.si + *(int8 *)ip++)));
                break;
            case 3:
                return (uint32 *)(seg_bp + ((uint16)(cpu.bp + cpu.di + *(int8 *)ip++)));
                break;
            case 4:
                return (uint32 *)(seg + ((uint16)(cpu.si + *(int8 *)ip++)));
                break;
            case 5:
                return (uint32 *)(seg + ((uint16)(cpu.di + *(int8 *)ip++)));
                break;
            case 6:
                return (uint32 *)(seg_bp + ((uint16)(cpu.bp + *(int8 *)ip++)));
                break;
            case 7:
                return (uint32 *)(seg + ((uint16)(cpu.bx + *(int8 *)ip++)));
                break;
            }
        }
        break;
    case 2:
        ip++;
        if (emu_a32) {
            switch (i & 7) {
            case 0:
                return (uint32 *)(seg + ((uint16)(cpu.eax + *(uint32 *)((ip += 4) - 4))));
                break;
            case 1:
                return (uint32 *)(seg + ((uint16)(cpu.ecx + *(uint32 *)((ip += 4) - 4))));
                break;
            case 2:
                return (uint32 *)(seg + ((uint16)(cpu.edx + *(uint32 *)((ip += 4) - 4))));
                break;
            case 3:
                return (uint32 *)(seg + ((uint16)(cpu.ebx + *(uint32 *)((ip += 4) - 4))));
                break;
            case 4:
                i = sib();
                return (uint32 *)(seg + ((uint16)(i + *(uint32 *)((ip += 4) - 4))));
                break;
            case 5:
                return (uint32 *)(seg_bp + ((uint16)(cpu.ebp + *(uint32 *)((ip += 4) - 4))));
                break;
            case 6:
                return (uint32 *)(seg + ((uint16)(cpu.esi + *(uint32 *)((ip += 4) - 4))));
                break;
            case 7:
                return (uint32 *)(seg + ((uint16)(cpu.edi + *(uint32 *)((ip += 4) - 4))));
                break;
            }
        } else {
            switch (i & 7) {
            case 0:
                return (uint32 *)(seg + ((uint16)(cpu.bx + cpu.si + *(uint16 *)((ip += 2) - 2))));
                break;
            case 1:
                return (uint32 *)(seg + ((uint16)(cpu.bx + cpu.di + *(uint16 *)((ip += 2) - 2))));
                break;
            case 2:
                return (uint32 *)(seg_bp + ((uint16)(cpu.bp + cpu.si + *(uint16 *)((ip += 2) - 2))));
                break;
            case 3:
                return (uint32 *)(seg_bp + ((uint16)(cpu.bp + cpu.di + *(uint16 *)((ip += 2) - 2))));
                break;
            case 4:
                return (uint32 *)(seg + ((uint16)(cpu.si + *(uint16 *)((ip += 2) - 2))));
                break;
            case 5:
                return (uint32 *)(seg + ((uint16)(cpu.di + *(uint16 *)((ip += 2) - 2))));
                break;
            case 6:
                return (uint32 *)(seg_bp + ((uint16)(cpu.bp + *(uint16 *)((ip += 2) - 2))));
                break;
            case 7:
                return (uint32 *)(seg + ((uint16)(cpu.bx + *(uint16 *)((ip += 2) - 2))));
                break;
            }
        }
        break;
    }

    return nullptr;
}

uint8 *seg_es_ptr;
uint8 *seg_cs_ptr;
uint8 *seg_ss_ptr;
uint8 *seg_ds_ptr;
uint8 *seg_fs_ptr;
uint8 *seg_gs_ptr;

#define seg_es 0
#define seg_cs 1
#define seg_ss 2
#define seg_ds 3
#define seg_fs 4
#define seg_gs 5

#define op_r i & 7

void cpu_call() {

    static int32 i, i2, i3, x, x2, x3, y, y2, y3;
    static uint8 b, b2, b3;
    static uint8 *uint8p;
    static uint16 *uint16p;
    static uint32 *uint32p;
    static uint8 *dseg;
    static int32 r;
    ip = (uint8 *)&cmem[cpu.cs * 16 + cpu.ip];

    seg_es_ptr = (uint8 *)cmem + cpu.es * 16;
    seg_cs_ptr = (uint8 *)cmem + cpu.cs * 16;
    seg_ss_ptr = (uint8 *)cmem + cpu.ss * 16;
    seg_ds_ptr = (uint8 *)cmem + cpu.ds * 16;
    seg_fs_ptr = (uint8 *)cmem + cpu.fs * 16;
    seg_gs_ptr = (uint8 *)cmem + cpu.gs * 16;

next_opcode:
    emu_b32 = 0;
    emu_a32 = 0;
    seg = seg_ds_ptr;
    seg_bp = seg_ss_ptr;

    i = *ip++;

    // read any prefixes
    if (i == 0x66) {
        emu_b32 = 1;
        i = *ip++;
    }
    if (i == 0x26) {
        seg_bp = seg = seg_es_ptr;
        i = *ip++;
    }
    if (i == 0x2E) {
        seg_bp = seg = seg_cs_ptr;
        i = *ip++;
    }
    if (i == 0x36) {
        seg = seg_ss_ptr;
        i = *ip++;
    }
    if (i == 0x3E) {
        seg_bp = seg_ds_ptr;
        i = *ip++;
    }
    if (i == 0x64) {
        seg_bp = seg = seg_fs_ptr;
        i = *ip++;
    }
    if (i == 0x65) {
        seg_bp = seg = seg_gs_ptr;
        i = *ip++;
    }
    if (i == 0x67) {
        emu_a32 = 1;
        i = *ip++;
    }

    if (i == 0x0F)
        goto opcode_0F;

    r = *ip >> 3 & 7;

    // mov
    if (i != 0x8D) {
        if (i >= 0x88 && i <= 0x8E) {
            switch (i) {
            case 0x88: // /r r/m8,r8
                *rm8() = *reg8[r];
                break;
            case 0x89: // /r r/m16(32),r16(32)
                if (emu_b32)
                    *rm32() = *reg32[r];
                else
                    *rm16() = *reg16[r];
                break;
            case 0x8A: // /r r8,r/m8
                *reg8[r] = *rm8();
                break;
            case 0x8B: // /r r16(32),r/m16(32)
                if (emu_b32)
                    *reg32[r] = *rm32();
                else
                    *reg16[r] = *rm16();
                break;
            case 0x8C: // /r r/m16,Sreg
                *rm16() = *segreg[r];
                break;
            case 0x8E: // /r Sreg,r/m16
                *segreg[r] = *rm16();
                if (r == 0)
                    seg_es_ptr = (uint8 *)cmem + *segreg[r] * 16;
                // CS (r==1) cannot be set
                if (r == 2)
                    seg_ss_ptr = (uint8 *)cmem + *segreg[r] * 16;
                if (r == 3)
                    seg_ds_ptr = (uint8 *)cmem + *segreg[r] * 16;
                if (r == 4)
                    seg_fs_ptr = (uint8 *)cmem + *segreg[r] * 16;
                if (r == 5)
                    seg_gs_ptr = (uint8 *)cmem + *segreg[r] * 16;
                break;
            }
            goto done;
        }
    }
    if (i >= 0xA0 && i <= 0xA3) {
        switch (i) {
        case 0xA0: // al,moffs8
            cpu.al = *(seg + *(uint16 *)ip);
            ip += 2;
            break;
        case 0xA1: // (e)ax,moffs16(32)
            if (emu_b32) {
                cpu.eax = *(uint32 *)(seg + *(uint16 *)ip);
                ip += 2;
            } else {
                cpu.ax = *(uint16 *)(seg + *(uint16 *)ip);
                ip += 2;
            }
            break;
        case 0xA2: // moffs8,al
            *(seg + *(uint16 *)ip) = cpu.al;
            ip += 2;
            break;
        case 0xA3: // moffs16(32),(e)ax
            if (emu_b32) {
                *(uint32 *)(seg + *(uint16 *)ip) = cpu.eax;
                ip += 2;
            } else {
                *(uint16 *)(seg + *(uint16 *)ip) = cpu.ax;
                ip += 2;
            }
            break;
        }
        goto done;
    }
    if (i >= 0xB0 && i <= 0xB7) { // +rb reg8,imm8
        *reg8[op_r] = *ip++;
        goto done;
    }
    if (i >= 0xB8 && i <= 0xBF) { // +rw(rd) reg16(32),imm16(32)
        if (emu_b32) {
            *reg32[op_r] = *(uint32 *)ip;
            ip += 4;
        } else {
            *reg16[op_r] = *(uint16 *)ip;
            ip += 2;
        }
        goto done;
    }
    if (i == 0xC6) { // r/m8,imm8
        uint8p = rm8();
        *uint8p = *ip++;
        goto done;
    }
    if (i == 0xC7) { // r/m16(32),imm16(32)
        if (emu_b32) {
            uint32p = rm32();
            *uint32p = *(uint32 *)ip;
            ip += 4;
        } else {
            uint16p = rm16();
            *uint16p = *(uint16 *)ip;
            ip += 2;
        }
        goto done;
    }

    // ret (todo)
    if (i == 0xCB) { //(far)
        // assume return control (revise later)
        return;
    }
    if (i == 0xCA) { // imm16 (far)
        // assume return control (revise later)
        return;
    }

    // int (todo)
    if (i == 0xCD) {
        call_int(*ip++); // assume interrupt table is 0xFFFF
        goto done;
    }

    // push
    if (i == 0xFF) {
        if (emu_b32) {
            *((uint32 *)(seg_ss_ptr + (cpu.sp -= 4))) = *rm32();
        } else {
            *((uint16 *)(seg_ss_ptr + (cpu.sp -= 2))) = *rm16();
        }
        goto done;
    }
    if (i >= 0x50 && i <= 0x57) { //+ /r r16(32)
        if (emu_b32) {
            *((uint32 *)(seg_ss_ptr + (cpu.sp -= 4))) = *reg32[op_r];
        } else {
            *((uint16 *)(seg_ss_ptr + (cpu.sp -= 2))) = *reg16[op_r];
        }
        goto done;
    }
    if (i == 0x6A) { // imm8 (sign extended to 16 bits)
        *((uint16 *)(seg_ss_ptr + (cpu.sp -= 2))) = ((int8)*ip++);
        goto done;
    }
    if (i == 0x68) { // imm16(32)
        if (emu_b32) {
            *((uint32 *)(seg_ss_ptr + (cpu.sp -= 4))) = *(uint32 *)ip;
            ip += 4;
        } else {
            *((uint16 *)(seg_ss_ptr + (cpu.sp -= 2))) = *(uint16 *)ip;
            ip += 2;
        }
        goto done;
    }
    if (i == 0x0E) { // CS
        *((uint16 *)(seg_ss_ptr + (cpu.sp -= 2))) = *segreg[seg_cs];
        goto done;
    }
    if (i == 0x16) { // SS
        *((uint16 *)(seg_ss_ptr + (cpu.sp -= 2))) = *segreg[seg_ss];
        goto done;
    }
    if (i == 0x1E) { // DS
        *((uint16 *)(seg_ss_ptr + (cpu.sp -= 2))) = *segreg[seg_ds];
        goto done;
    }
    if (i == 0x06) { // ES
        *((uint16 *)(seg_ss_ptr + (cpu.sp -= 2))) = *segreg[seg_es];
        goto done;
    }

    // pop
    if (i == 0x8F) {
        if (emu_b32) {
            *rm32() = *((uint32 *)(seg_ss_ptr - 4 + (cpu.sp += 4)));
        } else {
            *rm16() = *((uint16 *)(seg_ss_ptr - 2 + (cpu.sp += 2)));
        }
        goto done;
    }
    if (i >= 0x58 && i <= 0x5F) { //+rw(d) r16(32)
        if (emu_b32) {
            *reg32[op_r] = *((uint32 *)(seg_ss_ptr - 4 + (cpu.sp += 4)));
        } else {
            *reg16[op_r] = *((uint16 *)(seg_ss_ptr - 2 + (cpu.sp += 2)));
        }
        goto done;
    }
    if (i == 0x1F) { // DS
        *segreg[seg_ds] = *((uint16 *)(seg_ss_ptr - 2 + (cpu.sp += 2)));
        goto done;
    }
    if (i == 0x07) { // ES

        *segreg[seg_es] = *((uint16 *)(seg_ss_ptr - 2 + (cpu.sp += 2)));
        goto done;
    }
    if (i == 0x17) { // SS
        *segreg[seg_ss] = *((uint16 *)(seg_ss_ptr - 2 + (cpu.sp += 2)));
        goto done;
    }

    goto skip_0F_opcodes;
opcode_0F:
    i = *ip++;
    r = *ip >> 3 & 7; // required???

    // push
    if (i == 0xA0) {
        *((uint16 *)(seg_ss_ptr + (cpu.sp -= 2))) = *segreg[seg_fs];
        goto done;
    }
    if (i == 0xA8) {
        *((uint16 *)(seg_ss_ptr + (cpu.sp -= 2))) = *segreg[seg_gs];
        goto done;
    }

    // pop
    if (i == 0xA1) { // FS
        *segreg[seg_fs] = *((uint16 *)(seg_ss_ptr - 2 + (cpu.sp += 2)));
        goto done;
    }
    if (i == 0xA9) { // GS
        *segreg[seg_gs] = *((uint16 *)(seg_ss_ptr - 2 + (cpu.sp += 2)));
        goto done;
    }

skip_0F_opcodes:

    i2 = ((i >> 4) & 15);
    if (i2 <= 9)
        i2 += 48;
    else
        i2 = i2 - 10 + 65;
    unknown_opcode_mess->chr[16] = i2;
    i2 = i & 15;
    if (i2 <= 9)
        i2 += 48;
    else
        i2 = i2 - 10 + 65;
    unknown_opcode_mess->chr[17] = i2;
    gui_alert((const char *)unknown_opcode_mess->chr, "X86 Error", "ok");
    exit(86);
done:
    if (*ip)
        goto next_opcode;

    exit(cmem[0]);
}

// CALL ABSOLUTE (moved from libqb.cpp, unchanged): the only caller of cpu_call, so a program links this unit only
// when it has a CALL ABSOLUTE (DEP_CALL_ABSOLUTE).
void call_absolute(int32 args, uint16 offset) {
    memset(&cpu, 0, sizeof(cpu_struct)); // flush cpu
    cpu.cs = ((defseg - cmem) >> 4);
    cpu.ip = offset;
    cpu.ss = 0xFFFF;
    cpu.sp = 0; // sp "loops" to <65536 after first push
    cpu.ds = 80;
    // push (near) arg offsets
    static int32 i;
    for (i = 0; i < args; i++) {
        cpu.sp -= 2;
        *(uint16 *)(cmem + cpu.ss * 16 + cpu.sp) = call_absolute_offsets[i];
    }
    // push ret segment, then push ret offset (both 0xFFFF to return control to QB64)
    cpu.sp -= 4;
    *(uint32 *)(cmem + cpu.ss * 16 + cpu.sp) = 0xFFFFFFFF;
    cpu_call();
}
