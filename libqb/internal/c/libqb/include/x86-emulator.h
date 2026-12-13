// The x86 emulator behind CALL ABSOLUTE (libqb/src/x86-emulator.cpp): its CPU, and what libqb.cpp shares with it.

#pragma once

#include "qbs.h"
#include <cstdint>

struct cpu_struct {
    // al,ah,ax,eax (unsigned & signed)
    union {
        struct {
            union {
                uint8_t al;
                int8_t al_signed;
            };

            union {
                uint8_t ah;
                int8_t ah_signed;
            };
        };

        uint16_t ax;
        int16_t ax_signed;
        uint32_t eax;
        int32_t eax_signed;
    };

    // bl,bh,bx,ebx (unsigned & signed)
    union {
        struct {
            union {
                uint8_t bl;
                int8_t bl_signed;
            };

            union {
                uint8_t bh;
                int8_t bh_signed;
            };
        };

        uint16_t bx;
        int16_t bx_signed;
        uint32_t ebx;
        int32_t ebx_signed;
    };

    // cl,ch,cx,ecx (unsigned & signed)
    union {
        struct {
            union {
                uint8_t cl;
                int8_t cl_signed;
            };

            union {
                uint8_t ch;
                int8_t ch_signed;
            };
        };

        uint16_t cx;
        int16_t cx_signed;
        uint32_t ecx;
        int32_t ecx_signed;
    };

    // dl,dh,dx,edx (unsigned & signed)
    union {
        struct {
            union {
                uint8_t dl;
                int8_t dl_signed;
            };

            union {
                uint8_t dh;
                int8_t dh_signed;
            };
        };

        uint16_t dx;
        int16_t dx_signed;
        uint32_t edx;
        int32_t edx_signed;
    };

    // si,esi (unsigned & signed)
    union {
        uint16_t si;
        int16_t si_signed;
        uint32_t esi;
        int32_t esi_signed;
    };

    // di,edi (unsigned & signed)
    union {
        uint16_t di;
        int16_t di_signed;
        uint32_t edi;
        int32_t edi_signed;
    };

    // bp,ebp (unsigned & signed)
    union {
        uint16_t bp;
        int16_t bp_signed;
        uint32_t ebp;
        int32_t ebp_signed;
    };

    // sp,esp (unsigned & signed)
    union {
        uint16_t sp;
        int16_t sp_signed;
        uint32_t esp;
        int32_t esp_signed;
    };

    // cs,ss,ds,es,fs,gs (unsigned & signed)
    union {
        uint16_t cs;
        uint16_t cs_signed;
    };

    union {
        uint16_t ss;
        uint16_t ss_signed;
    };

    union {
        uint16_t ds;
        uint16_t ds_signed;
    };

    union {
        uint16_t es;
        uint16_t es_signed;
    };

    union {
        uint16_t fs;
        uint16_t fs_signed;
    };

    union {
        uint16_t gs;
        uint16_t gs_signed;
    };

    // ip,eip (unsigned & signed)
    union {
        uint16_t ip;
        uint16_t ip_signed;
        uint32_t eip;
        uint32_t eip_signed;
    };

    // flags
    uint8_t overflow_flag;
    uint8_t direction_flag;
    uint8_t interrupt_flag;
    uint8_t trap_flag;
    uint8_t sign_flag;
    uint8_t zero_flag;
    uint8_t auxiliary_flag;
    uint8_t parity_flag;
    uint8_t carry_flag;
};

extern cpu_struct cpu;

// The registers by their number in an instruction; libqb.cpp points them into `cpu` when the program starts.
extern uint8_t *reg8[8];
extern uint16_t *reg16[8];
extern uint32_t *reg32[8];
extern uint16_t *segreg[8];

// Runs the code at cpu.cs:cpu.ip until its far RET.
void cpu_call();

// libqb.cpp's, which the emulator calls: INT, and the text of the alert for an opcode it does not know.
void call_int(int32_t i);
extern qbs *unknown_opcode_mess;
