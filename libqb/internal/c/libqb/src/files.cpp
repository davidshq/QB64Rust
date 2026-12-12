// Files: OPEN (and its GW-BASIC form), CLOSE, PRINT # and WRITE # (sub_file_print), INPUT # and LINE INPUT #'s
// reading of items and numbers, READ's reading of DATA, and generic_get and generic_put. Generated code calls them
// (their declarations are in qbx.cpp), and libqb.cpp calls sub_close, generic_get, generic_put, file_input_chr and
// file_input_skip1310.

#include "libqb-common.h"

#include "connections.h"
#include "error_handle.h"
#include "font.h"
#include "gfs.h"
#include "graphics.h"
#include "qb_http.h"
#include "qblist.h"
#include "qbs.h"
#include "rounding.h"

#include <cinttypes>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int16 = int16_t;
using int32 = int32_t;
using int64 = int64_t;
using uint8 = uint8_t;
using uint16 = uint16_t;
using uint32 = uint32_t;
using uint64 = uint64_t;
using ptrszint = intptr_t;

// The flags of a variable's type, as common.h defines them for generated code.
#define ISFLOAT 536870912
#define ISUNSIGNED 268435456

extern int32 vwatch;                           // libqb.cpp: the debugger's watch
int64 build_int64(uint32 val2, uint32 val1);   // libqb.cpp
uint64 build_uint64(uint32 val2, uint32 val1); // libqb.cpp
void newline();                                // text-output.cpp
void tab();                                    // text-output.cpp

int32 generic_put(int32 i, int32 offset, uint8 *cp, int32 bytes) {
    // note: generic_put & generic_get have been made largely redundant by gfs_read & gfs_write
    //      offset is a byte-offset from base 0 (-1=current pos)
    //      generic_put has been kept 32-bit for compatibility
    //      the return value of generic_put is always 0
    //      though errors are handled, generic_put should only be called in error-less situations
    if (is_error_pending())
        return 0;
    if (gfs_fileno_valid(i) != 1) {
        error(52);
        return 0;
    } // Bad file name or number
    i = gfs_get_fileno(i); // convert fileno to gfs index
    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(i);
    if (!gfs->write) {
        error(75);
        return 0;
    } // Path/file access error
    static int32 e;
    e = gfs_write(i, offset, (uint8 *)cp, bytes);
    if (e) {
        if (e == -2) {
            error(258);
            return 0;
        } // invalid handle
        if (e == -3) {
            error(54);
            return 0;
        } // bad file mode
        if (e == -4) {
            error(5);
            return 0;
        } // illegal function call
        if (e == -7) {
            error(70);
            return 0;
        } // permission denied
        error(75);
        return 0; // assume[-9]: path/file access error
    }
    return 0;
}

int32 generic_get_bytes_read;

int32 generic_get(int32 i, int32 offset, uint8 *cp, int32 bytes) {
    // note: generic_put & generic_get have been made largely redundant by gfs_read & gfs_write
    //      offset is a byte-offset from base 0 (-1=current pos)
    //      generic_get has been kept 32-bit for compatibility
    //      the return value of generic_get is always 0
    //      though errors are handled, generic_get should only be called in error-less situations
    generic_get_bytes_read = 0;
    if (is_error_pending())
        return 0;
    if (gfs_fileno_valid(i) != 1) {
        error(52);
        return 0;
    } // Bad file name or number
    i = gfs_get_fileno(i); // convert fileno to gfs index
    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(i);
    if (!gfs->read) {
        error(75);
        return 0;
    } // Path/file access error
    static int32 e;
    e = gfs_read(i, offset, (uint8 *)cp, bytes);
    generic_get_bytes_read = gfs_read_bytes();
    if (e) {
        if (e != -10) { // note: on eof, unread buffer area becomes NULL
            if (e == -2) {
                error(258);
                return 0;
            } // invalid handle
            if (e == -3) {
                error(54);
                return 0;
            } // bad file mode
            if (e == -4) {
                error(5);
                return 0;
            } // illegal function call
            if (e == -7) {
                error(70);
                return 0;
            } // permission denied
            error(75);
            return 0; // assume[-9]: path/file access error
        }
    }
    return 0;
}

void sub_open(qbs *name, int32 type, int32 access, int32 sharing, int32 i, int64 record_length, int32 passed) {
    if (is_error_pending())
        return;
    //?[{FOR RANDOM|FOR BINARY|FOR INPUT|FOR OUTPUT|FOR APPEND}]
    // 1 2
    //[{ACCESS READ WRITE|ACCESS READ|ACCESS WRITE}]
    //  3
    //[{SHARED|LOCK READ WRITE|LOCK READ|LOCK WRITE}]{AS}[#]?[{LEN =}?]
    //  4                                                   5        6[1]
    static int32 x;
    static int32 g_access, g_restrictions, g_how;

    if (type == 0)
        type = 1;
    if (passed)
        if ((record_length == 0) || (record_length < -1)) {
            error(5);
            return;
        } // Illegal function call
    // note: valid record_length values are allowable but ignored by QB for non-RANDOM modes too!

    x = gfs_fileno_valid(i);
    if (x == -2) {
        error(52);
        return;
    } // Bad file name or number
    if (x == 1) {
        error(55);
        return;
    } // File already open

    if (type <= 2) {
        g_access = 3;
        g_restrictions = 0;
        g_how = 3;
    }
    if (type == 3) {
        g_access = 1;
        g_restrictions = 0;
        g_how = 0;
    }
    if (type == 4) {
        g_access = 2;
        g_restrictions = 0;
        g_how = 2;
    }
    if (type == 5) {
        g_access = 2;
        g_restrictions = 0;
        g_how = 1;
    }

    if (access == 1)
        g_access = 3;
    if (access == 2)
        g_access = 1;
    if (access == 3)
        g_access = 2;
    if (access && (g_how == 3))
        g_how = 1; // undefined access not possible when ACCESS is explicitly specified

    if (sharing == 1)
        g_restrictions = 0;
    if (sharing == 2)
        g_restrictions = 3;
    if (sharing == 3)
        g_restrictions = 1;
    if (sharing == 4)
        g_restrictions = 2;
    // note: In QB, opening a file already open for OUTPUT/APPEND created the 'file already open' error.

    //      However, from a new cmd window (or a SHELLed QB program) it can be opened!
    //      So it is not a true OS restriction/lock, just a block applied internally by QB.
    //      This is currently unsupported by QB64.

    x = gfs_open(name, g_access, g_restrictions, g_how);
    if (x < 0) {
        if (x == -5) {
            error(53);
            return;
        }
        if (x == -6) {
            error(76);
            return;
        }
        if (x == -7) {
            error(70);
            return;
        }
        if (x == -8) {
            error(68);
            return;
        }
        if (x == -11) {
            error(64);
            return;
        }
        if (x == -12) {
            error(54);
            return;
        }
        error(53);
        return; // default assumption: 'file not found'
    }

    gfs_fileno_use(i, x);

    static gfs_file_struct *f;
    f = gfs_get_file_struct(x);

    f->type = type;
    if (type == 5)
        f->type = 4;

    f->column = 1;

    if (type == 1) { // set record length
        f->record_length = 128;
        if (passed)
            if (record_length != -1)
                f->record_length = record_length;
        f->field_buffer = (uint8 *)calloc(f->record_length, 1);
    }

    if (type == 5) { // seek eof
        static int64 x64;
        x64 = gfs_lof(x);
        if (x64 > 0)
            gfs_setpos(x, x64); // not an error and not null length
    }

    if (type == 3) { // check if eof character, CHR$(26), is the first byte and set EOF accordingly
        static int64 x64;
        x64 = gfs_lof(x);
        if (x64) {
            // read first byte
            static uint8 c;
            auto e = gfs_read(x, -1, &c, 1);
            if (e) {
                // if (e==-10) return -1;
                // if (e==-2){error(258); return -2;}//invalid handle
                // if (e==-3){error(54); return -2;}//bad file mode
                // if (e==-4){error(5); return -2;}//illegal function call
                if (e == -7) {
                    error(70);
                    return;
                } // permission denied
                error(75);
                return; // assume[-9]: path/file access error
            }
            if (c == 26) {
                gfs_get_file_struct(x)->eof_passed = 1; // set EOF flag
            }
            gfs_setpos(x, 0);
        }
    } // type==3
}

void sub_open_gwbasic(qbs *typestr, int32 i, qbs *name, int64 record_length, int32 passed) {
    if (is_error_pending())
        return;
    static int32 a, type;
    if (!typestr->len) {
        error(54);
        return;
    } // bad file mode
    a = typestr->chr[0] & 223;
    type = 0;
    if (a == 82)
        type = 1; // R
    if (a == 66)
        type = 2; // B
    if (a == 73)
        type = 3; // I
    if (a == 79)
        type = 4; // O
    if (a == 65)
        type = 5; // A
    if (!type) {
        error(54);
        return;
    } // bad file mode
    if (passed) {
        sub_open(name, type, NULL, NULL, i, record_length, 1);
    } else {
        sub_open(name, type, NULL, NULL, i, NULL, 0);
    }
}

void sub_close(int32 i2, int32 passed) {
    if (is_error_pending())
        return;
    int32 i, x; //<--RECURSIVE function - do not make this static

    if (passed) {

        if (i2 < 0) { // special handle
            // determine which close procedure to call
            x = -(i2 + 1);
            static stream_struct *st;
            static special_handle_struct *sh;
            sh = (special_handle_struct *)list_get(special_handles, x);
            if (!sh)
                return;

            switch (sh->type) {
            case special_handle_type::Stream:
                st = (stream_struct *)sh->index;

                if (st->type == stream_type::Tcp)
                    connection_close(x);

                break;

            case special_handle_type::Host:
                connection_close(x);
                break;

            case special_handle_type::Http:
                libqb_http_close(x);
                break;

            case special_handle_type::Invalid:
                // TODO: Check if anything needs to be done here
                break;
            }

            return;
        } // special handle

        if (gfs_fileno_valid(i2) == 1)
            gfs_close(gfs_get_fileno(i2));
        return;

    } // passed

    // special handles

    for (i = 1; i <= special_handles->indexes; i++) {
        if (vwatch > 0 && vwatch == i) {
            // keep connection to the IDE open for $DEBUG mode
        } else {
            sub_close(-i - 1, 1);
        }
    }

    gfs_close_all_files();
} // close

int32 file_input_chr(int32 i) {
    // returns the ASCII value of the character (0-255)
    // returns -1 if eof reached (error to be externally handled)
    // returns -2 for other errors (internally handled), the calling function should abort

    static uint8 c;
    auto e = gfs_read(i, -1, &c, 1);
    if (e) {
        if (e == -10)
            return -1;
        if (e == -2) {
            error(258);
            return -2;
        } // invalid handle
        if (e == -3) {
            error(54);
            return -2;
        } // bad file mode
        if (e == -4) {
            error(5);
            return -2;
        } // illegal function call
        if (e == -7) {
            error(70);
            return -2;
        } // permission denied
        error(75);
        return -2; // assume[-9]: path/file access error
    }
    if (c == 26) { // eof character (go back 1 byte so subsequent reads will re-encounter the eof character)
        gfs_setpos(i, gfs_getpos(i) - 1);
        gfs_get_file_struct(i)->eof_passed = 1; // also set EOF flag
        return -1;
    }
    return c;
}

void file_input_skip1310(int32 i, int32 c) {
    // assumes a character of value 13 or 10 has just been read (passed)
    // peeks next character and skips it too if it is a corresponding 13 or 10 pair
    static int32 nextc;
    nextc = file_input_chr(i);
    if (nextc == -2)
        return;
    if (nextc == -1)
        return;
    if (((c == 10) && (nextc != 13)) || ((c == 13) && (nextc != 10))) {
        gfs_setpos(i, gfs_getpos(i) - 1); // go back 1 character
    } else {
        // check next character for EOF CHR$(26)
        nextc = file_input_chr(i);
        if (nextc == -2)
            return;
        if (nextc == -1)
            return;
        gfs_setpos(i, gfs_getpos(i) - 1); // go back 1 character
    }
}

void file_input_nextitem(int32 i, int32 lastc) {
    if (i < 0)
        return;
    // this may require reversing a bit too!
    int32 c, nextc;
    c = lastc;
nextchr:
    if (c == -1)
        return;
    if (c == 32) {
        nextc = file_input_chr(i);
        if (nextc == -2)
            return;
        if (nextc == -1)
            return;
        if ((nextc != 32) && (nextc != 44) && (nextc != 10) && (nextc != 13)) {
            gfs_setpos(i, gfs_getpos(i) - 1);
            return;
        } else {
            c = nextc;
            goto nextchr;
        }
    }
    if (c == 44)
        return;                   //,
    if ((c == 10) || (c == 13)) { // lf cr
        file_input_skip1310(i, c);
        return;
    }
    c = file_input_chr(i);
    if (c == -2)
        return;
    goto nextchr;
}

uint8 sub_file_print_spaces[32];

void sub_file_print(int32 i, qbs *str, int32 extraspace, int32 tab, int32 newline) {
    if (is_error_pending())
        return;
    static int32 x, x2, x3, x4;
    static int32 e;

    // tcp/ip?
    // note: spacing considerations such as 'extraspace' & 'tab' are ignored
    if (i < 0) {

        return;
    }
    if (gfs_fileno_valid(i) != 1) {
        error(52);
        return;
    } // Bad file name or number
    i = gfs_get_fileno(i); // convert fileno to gfs index
    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(i);

    if (gfs->scrn == 1) {
        qbs_print(str, newline);
        return;
    };

    if (gfs->type != 4) {
        error(54);
        return;
    } // Bad file mode
    if (!gfs->write) {
        error(75);
        return;
    } // Path/file access error

    e = gfs_write(i, -1, str->chr, str->len);
    if (e) {
        if (e == -2) {
            error(258);
            return;
        } // invalid handle
        if (e == -3) {
            error(54);
            return;
        } // bad file mode
        if (e == -4) {
            error(5);
            return;
        } // illegal function call
        if (e == -7) {
            error(70);
            return;
        } // permission denied
        error(75);
        return; // assume[-9]: path/file access error
    }

    // move column if carriage return found in content
    static int32 stri, strl;
    static uint8 c;
    strl = str->len;
    for (stri = 0; stri < strl; stri++) {
        c = str->chr[stri];
        if ((c != 13) && (c != 10)) {
            gfs->column++;
        } else {
            if (c == 13)
                gfs->column = 1;
        }
    }

    // add extra spaces as needed
    static int32 nspaces;
    static int16 cr_lf = 13 + 10 * 256;
    nspaces = 0;
    if (extraspace) {
        nspaces++;
        gfs->column++;
    }
    if (tab) {
        // a space MUST be added
        nspaces++;
        gfs->column++;
        x = (gfs->column - 1) % 14;
        if (x != 0) {
            x = 14 - x;
            nspaces += x;
            gfs->column += x;
        }
    }
    if (nspaces) {

        e = gfs_write(i, -1, sub_file_print_spaces, nspaces);
        if (e) {
            if (e == -2) {
                error(258);
                return;
            } // invalid handle
            if (e == -3) {
                error(54);
                return;
            } // bad file mode
            if (e == -4) {
                error(5);
                return;
            } // illegal function call
            if (e == -7) {
                error(70);
                return;
            } // permission denied
            error(75);
            return; // assume[-9]: path/file access error
        }
    }
    if (newline) {

        e = gfs_write(i, -1, (uint8 *)&cr_lf, 2);
        if (e) {
            if (e == -2) {
                error(258);
                return;
            } // invalid handle
            if (e == -3) {
                error(54);
                return;
            } // bad file mode
            if (e == -4) {
                error(5);
                return;
            } // illegal function call
            if (e == -7) {
                error(70);
                return;
            } // permission denied
            error(75);
            return; // assume[-9]: path/file access error
        }

        gfs->column = 1;
    }
}

// number limits
const char *range_int64_max[] = {"9223372036854775807"};     // 19 digits
const char *range_int64_neg_max[] = {"9223372036854775808"}; // 19 digits
const char *range_uint64_max[] = {"18446744073709551615"};   // 20 digits
const char *range_float_max[] = {"17976931348623157"};       // 17 digits

// universal number representation
uint16 n_digits;
uint8 n_digit[256];
int64 n_exp; // if 0, there is one digit in front of the decimal place
uint8 n_neg; // if 1, the number is negative
uint8 n_hex; // if 1, the digits are in hexadecimal and n_exp should be ignored
             // if 2, the digits are in octal and n_exp should be ignored
             // if 3, the digits are in binary and n_exp should be ignored
             //(consider revising variable name n_hex)

int32 n_roundincrement() {
    static int32 i, i2, i3;
    if (n_digits == 0)
        return 0;
    if (n_digits > (n_exp + 1)) { // numbers exist after the decimal point
        i = n_digit[n_exp + 1] - 48;
        if (i >= 5)
            return 1;
    }
    return 0;
}

long double n_float_value;

int32 n_float() {
    // return value: Bit 0=successful
    // data
    static uint8 built[256];
    static int64 value;
    uint64 uvalue;
    static int32 i, i2, i3;
    static uint8 *max;
    max = (uint8 *)range_float_max[0];
    n_float_value = 0;
    value = 0;
    uvalue = 0;
    if (n_digits == 0)
        return 1;
    // hex?
    if (n_hex == 1) {
        if (n_digits > 16)
            return 0;
        for (i = 0; i < n_digits; i++) {
            i2 = n_digit[i];
            if ((i2 >= 48) && (i2 <= 57))
                i2 -= 48;
            if ((i2 >= 65) && (i2 <= 70))
                i2 -= 55;
            if ((i2 >= 97) && (i2 <= 102))
                i2 -= 87;
            value <<= 4;
            value |= i2;
        }
        n_float_value = value;
        return 1;
    }
    // oct?
    if (n_hex == 2) {
        if (n_digits >= 22) {
            if ((n_digits > 22) || (n_digit[0] > 49))
                return 0;
        }
        for (i = 0; i < n_digits; i++) {
            i2 = n_digit[i] - 48;
            value <<= 3;
            value |= i2;
        }
        n_float_value = value;
        return 1;
    }
    // bin?
    if (n_hex == 3) {
        if (n_digits > 64)
            return 0;
        for (i = 0; i < n_digits; i++) {
            i2 = n_digit[i] - 48;
            value <<= 1;
            value |= i2;
        }
        n_float_value = value;
        return 1;
    }

    // max range check (+-1.7976931348623157E308)
    if (n_exp > 308)
        return 0; // overflow
    if (n_exp == 308) {
        i2 = n_digits;
        if (i2 > 17)
            i2 = 17;
        for (i = 0; i < i2; i++) {
            if (n_digit[i] > max[i])
                return 0; // overflow
            if (n_digit[i] < max[i])
                break;
        }
    }
    // too close to 0?
    if (n_exp < -324)
        return 1;
    // read & return value (via C++ function)
    // build number
    i = 0;
    if (n_neg) {
        built[i] = 45;
        i++;
    } //-
    built[i] = n_digit[0];
    i++;
    built[i] = 46;
    i++; //.
    if (n_digits == 1) {
        built[i] = 48;
        i++; // 0
    } else {
        i3 = n_digits;
        if (i3 > 17)
            i3 = 17;
        for (i2 = 1; i2 < i3; i2++) {
            built[i] = n_digit[i2];
            i++;
        }
    }
    built[i] = 69;
    i++; // E
    i2 = sprintf((char *)&built[i], "%" PRId64, n_exp);
    i = i + i2;
    built[i] = 0; // NULL terminate for sscanf

    static double sscanf_fix;
    sscanf((char *)&built[0], "%lf", &sscanf_fix);
    n_float_value = sscanf_fix;

    return 1;
}

int64 n_int64_value;

int32 n_int64() {
    // return value: Bit 0=successful
    // data
    static int64 value;
    uint64 uvalue;
    static int32 i, i2;
    static uint8 *max;
    static uint8 *neg_max;
    static int64 v0 = build_int64(0x80000000, 0x00000000);
    static int64 v1 = build_int64(0x7FFFFFFF, 0xFFFFFFFF);
    max = (uint8 *)range_int64_max[0];
    neg_max = (uint8 *)range_int64_neg_max[0];
    n_int64_value = 0;
    value = 0;
    uvalue = 0;
    if (n_digits == 0)
        return 1;
    // hex
    if (n_hex == 1) {
        if (n_digits > 16)
            return 0;
        for (i = 0; i < n_digits; i++) {
            i2 = n_digit[i];
            if ((i2 >= 48) && (i2 <= 57))
                i2 -= 48;
            if ((i2 >= 65) && (i2 <= 70))
                i2 -= 55;
            if ((i2 >= 97) && (i2 <= 102))
                i2 -= 87;
            value <<= 4;
            value |= i2;
        }
        n_int64_value = value;
        return 1;
    }
    // oct
    if (n_hex == 2) {
        if (n_digits >= 22) {

            if ((n_digits > 22) || (n_digit[0] > 49))
                return 0;
        }
        for (i = 0; i < n_digits; i++) {
            i2 = n_digit[i] - 48;
            value <<= 3;
            value |= i2;
        }
        n_int64_value = value;
        return 1;
    }
    // bin
    if (n_hex == 3) {
        if (n_digits > 64)
            return 0;
        for (i = 0; i < n_digits; i++) {
            i2 = n_digit[i] - 48;
            value <<= 1;
            value |= i2;
        }
        n_int64_value = value;
        return 1;
    }

    // range check: int64 (-9,223,372,036,854,775,808 to 9,223,372,036,854,775,807)
    if (n_exp > 18)
        return 0; // overflow
    if (n_exp == 18) {
        i2 = n_digits;
        if (i2 > 19)
            i2 = 19; // only scan integeral digits
        for (i = 0; i < i2; i++) {
            if (n_neg) {
                if (n_digit[i] > neg_max[i])
                    return 0; // overflow
                if (n_digit[i] < neg_max[i])
                    break;
            } else {
                if (n_digit[i] > max[i])
                    return 0; // overflow
                if (n_digit[i] < max[i])
                    break;
            }
        }
    }
    // calculate integeral value
    i2 = n_digits;
    if (i2 > (n_exp + 1))
        i2 = n_exp + 1;
    for (i = 0; i < (n_exp + 1); i++) {
        uvalue *= 10;
        if (i < i2)
            uvalue = uvalue + (n_digit[i] - 48);
    }
    if (n_neg) {
        value = -uvalue;
    } else {
        value = uvalue;
    }
    // apply rounding
    if (n_roundincrement()) {
        if (n_neg) {
            if (value == v0)
                return 0;
            value--;
        } else {
            if (value == v1)
                return 0;
            value++;
        }
    }
    // return value
    n_int64_value = value;
    return 1;
}

uint64 n_uint64_value;

int32 n_uint64() {
    // return value: Bit 0=successful
    // data
    static int64 value;
    uint64 uvalue;
    static int32 i, i2;
    static uint8 *max;
    static int64 v0 = build_uint64(0xFFFFFFFF, 0xFFFFFFFF);
    max = (uint8 *)range_uint64_max[0];
    n_uint64_value = 0;
    value = 0;
    uvalue = 0;
    if (n_digits == 0)
        return 1;
    // hex
    if (n_hex == 1) {
        if (n_digits > 16)
            return 0;
        for (i = 0; i < n_digits; i++) {
            i2 = n_digit[i];
            if ((i2 >= 48) && (i2 <= 57))
                i2 -= 48;
            if ((i2 >= 65) && (i2 <= 70))
                i2 -= 55;
            if ((i2 >= 97) && (i2 <= 102))
                i2 -= 87;
            uvalue <<= 4;
            uvalue |= i2;
        }
        n_uint64_value = uvalue;
        return 1;
    }
    // oct
    if (n_hex == 2) {
        if (n_digits >= 22) {
            if ((n_digits > 22) || (n_digit[0] > 49))
                return 0;
        }
        for (i = 0; i < n_digits; i++) {
            i2 = n_digit[i] - 48;
            uvalue <<= 3;
            uvalue |= i2;
        }
        n_uint64_value = uvalue;
        return 1;
    }
    // bin
    if (n_hex == 3) {
        if (n_digits > 64)
            return 0;
        for (i = 0; i < n_digits; i++) {
            i2 = n_digit[i] - 48;
            uvalue <<= 1;
            uvalue |= i2;
        }
        n_uint64_value = uvalue;
        return 1;
    }

    // negative?
    if (n_neg) {
        if (n_exp >= 0)
            return 0; // cannot return a negative number!
    }
    // range check: int64 (0 to 18446744073709551615)
    if (n_exp > 19)
        return 0; // overflow
    if (n_exp == 19) {
        i2 = n_digits;
        if (i2 > 20)
            i2 = 20; // only scan integeral digits
        for (i = 0; i < i2; i++) {
            if (n_digit[i] > max[i])
                return 0; // overflow
            if (n_digit[i] < max[i])
                break;
        }
    }
    // calculate integeral value
    i2 = n_digits;
    if (i2 > (n_exp + 1))
        i2 = n_exp + 1;
    for (i = 0; i < (n_exp + 1); i++) {
        uvalue *= 10;
        if (i < i2)
            uvalue = uvalue + (n_digit[i] - 48);
    }
    // apply rounding
    if (n_roundincrement()) {
        if (n_neg) {
            return 0;
        } else {
            if (uvalue == v0)
                return 0;
            uvalue++;
        }
    }
    // return value
    n_uint64_value = uvalue;

    return 1;
}

int32 n_inputnumberfromdata(uint8 *data, ptrszint *data_offset, ptrszint data_size) {
    // return values:
    // 0=success!
    // 1=Overflow
    // 2=Out of DATA
    // 3=Syntax error
    // note: when read fails the data_offset MUST be restored to its old position

    // data
    static int32 i, i2;
    static int32 step, c;
    static int32 exponent_digits;
    static uint8 negate_exponent;
    static int64 exponent_value;
    static int32 return_value;

    return_value = 1; // overflow (default)
    step = 0;
    negate_exponent = 0;
    exponent_value = 0;
    exponent_digits = 0;

    // prepare universal number representation
    n_digits = 0;
    n_exp = 0;
    n_neg = 0;
    n_hex = 0;

    // Out of DATA?
    if (*data_offset >= data_size)
        return 2;

    // read character
    c = data[*data_offset];

    // hex/oct/bin
    if (c == 38) { // "&"
        (*data_offset)++;
        if (*data_offset >= data_size)
            return 3; // Syntax error (missing H/O/B after &)
        c = data[*data_offset];
        if (c == 44) {
            (*data_offset)++;
            return 3; // Syntax error (missing H/O/B after &)
        }
        if ((c == 72) || (c == 104)) { // "H" or "h"
        nexthexchr:
            (*data_offset)++;
            if (*data_offset >= data_size)
                goto gotnumber;
            c = data[*data_offset];
            if (c == 44) {
                (*data_offset)++;
                goto gotnumber;
            }
            if (((c >= 48) && (c <= 57)) || ((c >= 65) && (c <= 70)) || ((c >= 97) && (c <= 102))) { // 0-9 or A-F or a-f
                if (step == 5)
                    return 3; // Syntax error (digits after type suffix)
                if (n_digits == 256)
                    return 1; // Overflow
                n_digit[n_digits] = c;
                n_digits++;
                n_hex = 1;
                goto nexthexchr;
            }
            if ((c == 33) || (c == 35) || (c == 36) || (c == 37) || (c == 38) || (c == 96) || (c == 126)) { // type suffix
                if (step <= 5) {
                    step = 5;
                    goto nexthexchr;
                }
            }
            return 3; // Syntax error (invalid HEX char)
        }
        if ((c == 79) || (c == 111)) { // "O" or "o"
        nexthexchr2:
            (*data_offset)++;
            if (*data_offset >= data_size)
                goto gotnumber;
            c = data[*data_offset];
            if (c == 44) {
                (*data_offset)++;
                goto gotnumber;
            }
            if ((c >= 48) && (c <= 55)) { // 0-7
                if (step == 5)
                    return 3; // Syntax error (digits after type suffix)
                if (n_digits == 256)
                    return 1; // Overflow
                n_digit[n_digits] = c;
                n_digits++;
                n_hex = 2;
                goto nexthexchr2;
            }
            if ((c == 33) || (c == 35) || (c == 36) || (c == 37) || (c == 38) || (c == 96) || (c == 126)) { // type suffix
                if (step <= 5) {
                    step = 5;
                    goto nexthexchr2;
                }
            }
            return 3; // Syntax error (invalid OCT char)
        }
        if ((c == 66) || (c == 98)) { // "B" or "b"
        nexthexchr3:
            (*data_offset)++;
            if (*data_offset >= data_size)
                goto gotnumber;
            c = data[*data_offset];
            if (c == 44) {
                (*data_offset)++;
                goto gotnumber;
            }
            if ((c >= 48) && (c <= 49)) { // 0-1
                if (step == 5)
                    return 3; // Syntax error (digits after type suffix)
                if (n_digits == 256)
                    return 1; // Overflow
                n_digit[n_digits] = c;
                n_digits++;
                n_hex = 3;
                goto nexthexchr3;
            }
            if ((c == 33) || (c == 35) || (c == 36) || (c == 37) || (c == 38) || (c == 96) || (c == 126)) { // type suffix
                if (step <= 5) {
                    step = 5;
                    goto nexthexchr3;
                }
            }
            return 3; // Syntax error (invalid BIN char)
        }
        return 3; // Syntax error (missing H/O/B after &)
    } // "&"

readnextchr:
    if (c == 44) {
        (*data_offset)++;
        goto gotnumber;
    }

    if (c == 45) { //-
        if (step == 0) {
            n_neg = 1;
            step = 1;
            goto nextchr;
        } // sign before integer part
        if (step == 3) {
            negate_exponent = 1;
            step = 4;
            goto nextchr;
        } // exponent sign
        return 3; // Syntax error (no - allowed in fraction part of number or after type suffix)
    }

    if (c == 43) { //+
        if (step == 0) {
            step = 1;
            goto nextchr;
        } // sign before integer part
        if (step == 3) {
            step = 4;
            goto nextchr;
        } // exponent sign
        return 3; // Syntax error (no + allowed in fraction part of number or after type suffix)
    }

    if ((c >= 48) && (c <= 57)) { // 0-9
        if (step == 5)
            return 3; // Syntax error (digit after type suffix)

        if (step <= 1) { // before decimal point
            step = 1;
            if (n_digits || (c > 48)) {
                if (n_digits)
                    n_exp++;
                if (n_digits == 256)
                    return 1; // Overflow
                n_digit[n_digits] = c;
                n_digits++;
            }
        }

        if (step == 2) { // after decimal point
            if ((n_digits == 0) && (c == 48))
                n_exp--;
            if ((n_digits) || (c > 48)) {
                if (n_digits == 256)
                    return 1; // Overflow
                n_digit[n_digits] = c;
                n_digits++;
            }
        }

        if (step >= 3) { // exponent
            step = 4;
            if ((exponent_digits) || (c > 48)) {
                if (exponent_digits == 18)
                    return 1; // Overflow
                exponent_value *= 10;
                exponent_value = exponent_value + (c - 48);
                exponent_digits++;
            }
        }

        goto nextchr;
    }

    if (c == 46) { //.
        if (step > 1)
            return 3; // Syntax error (multiple . or after type suffix)
        if (n_digits == 0)
            n_exp = -1;
        step = 2;
        goto nextchr;
    }

    if ((c == 68) || (c == 69) || (c == 70) || (c == 100) || (c == 101) || (c == 102)) { // D,E,F,d,e,f
        if (step > 2)
            return 3; // Syntax error (multiple exponents or after type suffix)
        step = 3;
        goto nextchr;
    }

    if ((c == 33) || (c == 35) || (c == 36) || (c == 37) || (c == 38) || (c == 96) || (c == 126)) { // type suffix
        if (step <= 5) {
            step = 5;
            goto nextchr;
        }
    }
    return 3; // Syntax error (invalid number char)
nextchr:
    (*data_offset)++;
    if (*data_offset >= data_size)
        goto gotnumber;
    c = data[*data_offset];
    goto readnextchr;

gotnumber:;
    if (negate_exponent)
        n_exp -= exponent_value;
    else
        n_exp += exponent_value; // complete exponent
    if (n_digits == 0) {
        n_exp = 0;
        n_neg = 0;
    } // clarify number
    return 0; // success
}

int32 n_inputnumberfromfile(int32 fileno) {
    // return values:
    // 0=success
    // 1=overflow
    // 2=eof
    // 3=failed (no further errors)

    // data
    static int32 i, i2;
    static int32 step, c;
    static int32 exponent_digits;
    static uint8 negate_exponent;
    static int64 exponent_value;
    static int32 return_value;

    // tcp/ip specific data
    static qbs *str, *character;
    int32 nextc, x, x2, x3, x4;
    int32 i1;
    int32 inspeechmarks;
    static uint8 *ucbuf;
    static uint32 ucbufsiz;
    static int32 info;

    if (fileno >= 0) {
        if (gfs_fileno_valid(fileno) != 1) {
            error(52);
            return 3;
        } // Bad file name or number
        fileno = gfs_get_fileno(fileno); // convert fileno to gfs index
        static gfs_file_struct *gfs;
        gfs = gfs_get_file_struct(fileno);
        if (gfs->type != 3) {
            error(54);
            return 3;
        } // Bad file mode
        if (!gfs->read) {
            error(75);
            return 3;
        } // Path/file access error
    }

    return_value = 1; // overflow (default)
    step = 0;
    negate_exponent = 0;
    exponent_value = 0;
    exponent_digits = 0;

    // prepare universal number representation
    n_digits = 0;
    n_exp = 0;
    n_neg = 0;
    n_hex = 0;

    // skip any leading spaces
    do {
        c = file_input_chr(fileno);
        if (c == -2)
            return 3;
        if (c == -1) {
            return_value = 2;
            goto error;
        } // input past end of file
    } while (c == 32);

    // hex/oct/bin
    if (c == 38) { // "&"
        c = file_input_chr(fileno);
        if (c == -2)
            return 3;
        if (c == -1)
            goto gotnumber;
        if ((c == 72) || (c == 104)) { // "H" or "h"
        nexthexchr:
            c = file_input_chr(fileno);
            if (c == -2)
                return 3;
            if (((c >= 48) && (c <= 57)) || ((c >= 65) && (c <= 70)) || ((c >= 97) && (c <= 102))) { // 0-9 or A-F or a-f
                if (n_digits == 256)
                    goto error; // overflow
                n_digit[n_digits] = c;
                n_digits++;
                n_hex = 1;
                goto nexthexchr;
            }
            goto gotnumber;
        }
        if ((c == 79) || (c == 111)) { // "O" or "o"
        nexthexchr2:
            c = file_input_chr(fileno);
            if (c == -2)
                return 3;
            if ((c >= 48) && (c <= 55)) { // 0-7
                if (n_digits == 256)
                    goto error; // overflow
                n_digit[n_digits] = c;
                n_digits++;
                n_hex = 2;
                goto nexthexchr2;
            }
            goto gotnumber;
        }
        if ((c == 66) || (c == 98)) { // "B" or "b"
        nexthexchr3:
            c = file_input_chr(fileno);
            if (c == -2)
                return 3;
            if ((c >= 48) && (c <= 49)) { // 0-1
                if (n_digits == 256)
                    goto error; // overflow
                n_digit[n_digits] = c;
                n_digits++;
                n_hex = 3;
                goto nexthexchr3;
            }
            goto gotnumber;
        }
        goto gotnumber;
    } // "&"

readnextchr:
    if (c == -1)
        goto gotnumber;

    if (c == 45) { //-
        if (step == 0) {
            n_neg = 1;
            step = 1;
            goto nextchr;
        }
        if (step == 3) {
            negate_exponent = 1;
            step = 4;
            goto nextchr;
        }
        goto gotnumber;
    }

    if (c == 43) { //+
        if (step == 0) {
            step = 1;
            goto nextchr;
        }
        if (step == 3) {
            step = 4;
            goto nextchr;
        }
        goto gotnumber;
    }

    if ((c >= 48) && (c <= 57)) { // 0-9

        if (step <= 1) { // before decimal point
            step = 1;
            if (n_digits || (c > 48)) {
                if (n_digits)
                    n_exp++;
                if (n_digits == 256)
                    goto error; // overflow
                n_digit[n_digits] = c;
                n_digits++;
            }
        }

        if (step == 2) { // after decimal point
            if ((n_digits == 0) && (c == 48))
                n_exp--;
            if ((n_digits) || (c > 48)) {
                if (n_digits == 256)
                    goto error; // overflow
                n_digit[n_digits] = c;
                n_digits++;
            }
        }

        if (step >= 3) { // exponent
            step = 4;
            if ((exponent_digits) || (c > 48)) {
                if (exponent_digits == 18)
                    goto error; // overflow
                exponent_value *= 10;
                exponent_value = exponent_value + (c - 48);
                exponent_digits++;
            }
        }

        goto nextchr;
    }

    if (c == 46) { //.
        if (step > 1)
            goto gotnumber;
        if (n_digits == 0)
            n_exp = -1;
        step = 2;
        goto nextchr;
    }

    if ((c == 68) || (c == 69) || (c == 70) || (c == 100) || (c == 101) || (c == 102)) { // D,E,F,d,e,f
        if (step > 2)
            goto gotnumber;
        step = 3;
        goto nextchr;
    }

    goto gotnumber; // invalid character
nextchr:
    c = file_input_chr(fileno);
    if (c == -2)
        return 3;
    goto readnextchr;

gotnumber:;
    if (negate_exponent)
        n_exp -= exponent_value;
    else
        n_exp += exponent_value; // complete exponent
    if (n_digits == 0) {
        n_exp = 0;
        n_neg = 0;
    } // clarify number
    file_input_nextitem(fileno, c);
    return 0; // success

error:
    file_input_nextitem(fileno, c);
    if (fileno < 0) {
    }
    return return_value;
}

void revert_input_check() {}

void sub_file_input_string(int32 fileno, qbs *deststr) {
    if (is_error_pending())
        return;
    static qbs *str, *character;
    int32 c, nextc, x, x2, x3, x4;
    int32 i, i1;
    int32 inspeechmarks;
    static uint8 *ucbuf;
    static uint32 ucbufsiz;
    static int32 info;

    // tcp/ip?
    // note: spacing considerations are ignored
    if (fileno < 0) {
        return;
    }

    if (gfs_fileno_valid(fileno) != 1) {
        error(52);
        return;
    } // Bad file name or number
    fileno = gfs_get_fileno(fileno); // convert fileno to gfs index

    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(fileno);
    if (gfs->type != 3) {
        error(54);
        return;
    } // Bad file mode
    if (!gfs->read) {
        error(75);
        return;
    } // Path/file access error

    str = qbs_new(0, 0);
    // skip whitespace (spaces & tabs)
    do {
        c = file_input_chr(fileno);
        if (c == -2)
            return;
        if (c == -1) {
            qbs_set(deststr, str);
            qbs_free(str);
            error(62); // input past end of file
            return;
        }
    } while ((c == 32) || (c == 9));
    // quoted string?
    inspeechmarks = 0;
    if (c == 34) { //"
        inspeechmarks = 1;
        c = file_input_chr(fileno);
    }
    // read string
    character = qbs_new(1, 0);
nextchr:
    if (c == -2)
        return;
    if (c == -1)
        goto gotstr;
    if (inspeechmarks) {
        if (c == 34)
            goto gotstr; //"
    } else {
        if (c == 44)
            goto gotstr; //,
        if (c == 10)
            goto gotstr;
        if (c == 13)
            goto gotstr;
    }
    character->chr[0] = c;
    qbs_set(str, qbs_add(str, character));
    c = file_input_chr(fileno);
    goto nextchr;
gotstr:
    // cull trailing whitespace
    if (!inspeechmarks) {
    cullstr:
        if (str->len) {
            if ((str->chr[str->len - 1] == 32) || (str->chr[str->len - 1] == 9)) {
                str->len--;
                goto cullstr;
            }
        }
    }
nextstr:
    // scan until next item (or eof) reached
    if (c == -2)
        return;
    if (c == -1)
        goto returnstr;
    if (c == 44)
        goto returnstr;
    if ((c == 10) || (c == 13)) { // lf cr
        file_input_skip1310(fileno, c);
        goto returnstr;
    }
    c = file_input_chr(fileno);
    goto nextstr;
// return string
returnstr:
    qbs_set(deststr, str);
    qbs_free(str);
    qbs_free(character);
    return;
}

int64 func_file_input_int64(int32 fileno) {
    if (is_error_pending())
        return 0;
    static int32 i;
    i = n_inputnumberfromfile(fileno);
    if (i == 1) {
        error(6);
        return 0;
    } // overflow
    if (i == 2) {
        error(62);
        return 0;
    } // input past end of file
    if (i == 3)
        return 0; // failed
    if (n_int64())
        return n_int64_value;
    error(6); // overflow
    return 0;
}

uint64 func_file_input_uint64(int32 fileno) {
    if (is_error_pending())
        return 0;
    static int32 i;
    i = n_inputnumberfromfile(fileno);
    if (i == 1) {
        error(6);
        return 0;
    } // overflow
    if (i == 2) {
        error(62);
        return 0;
    } // input past end of file
    if (i == 3)
        return 0; // failed
    if (n_uint64())
        return n_uint64_value;
    error(6); // overflow
    return 0;
}

void sub_read_string(uint8 *data, ptrszint *data_offset, ptrszint data_size, qbs *deststr) {
    if (is_error_pending())
        return;
    static qbs *str, *character;
    static int32 c, inspeechmarks;
    str = qbs_new(0, 0);
    character = qbs_new(1, 0);
    inspeechmarks = 0;

    if (*data_offset >= data_size) {
        error(4);
        goto gotstr;
    } // Out of DATA

    c = data[*data_offset];
nextchr:

    if (c == 44) { //,
        if (inspeechmarks != 1) {
            (*data_offset)++;
            goto gotstr;
        }
    }
    if (inspeechmarks == 2) {
        error(4);
        str->len = 0;
        goto gotstr;
    } // syntax error (expected , after closing " unless at end of data in which " is assumed by QB)

    if (c == 34) { //"
        if (inspeechmarks) {
            inspeechmarks = 2;
            goto skipchr;
        }
        if (!str->len) {
            inspeechmarks = 1;
            goto skipchr;
        }
    }

    character->chr[0] = c;
    qbs_set(str, qbs_add(str, character));
skipchr:

    (*data_offset)++;
    if (*data_offset >= data_size)
        goto gotstr;
    c = data[*data_offset];
    goto nextchr;

gotstr:
    qbs_set(deststr, str);
    qbs_free(str);
    qbs_free(character);
    return;
}

long double func_read_float(uint8 *data, ptrszint *data_offset, ptrszint data_size, int32 typ) {
    if (is_error_pending())
        return 0;
    static int32 i;
    static int64 maxval, minval;
    static int64 value;
    static ptrszint old_data_offset;
    old_data_offset = *data_offset;
    i = n_inputnumberfromdata(data, data_offset, data_size);

    // return values:
    // 0=success!
    // 1=Overflow
    // 2=Out of DATA
    // 3=Syntax error
    // note: when read fails the data_offset MUST be restored to its old position
    if (i == 1) { // Overflow
        goto overflow;
    }
    if (i == 2) { // Out of DATA
        error(4);
        return 0;
    }
    if (i == 3) { // Syntax error
        *data_offset = old_data_offset;
        error(2);
        return 0;
    }

    if (!n_float())
        goto overflow; // returns n_float_value

    // range test & return value
    if (typ & ISFLOAT) {
        if ((typ & 511) >= 64)
            return n_float_value;
        if (n_float_value > 3.402823466E+38)
            goto overflow;
        return n_float_value;
    } else {
        if (n_float_value < (-(9.2233720368547758E+18)))
            goto overflow; // too low to store!
        if (n_float_value > 9.2233720368547758E+18)
            goto overflow; // too high to store!
        value = qbr(n_float_value);
        if ((typ & ISUNSIGNED) || n_hex) {
            maxval = (((int64)1) << (typ & 511)) - 1;
            minval = 0;
        } else {
            maxval = (((int64)1) << ((typ & 511) - 1)) - 1;
            minval = -(((int64)1) << ((typ & 511) - 1));
        }
        if ((value > maxval) || (value < minval))
            goto overflow;

        if (((typ & ISUNSIGNED) == 0) && n_hex) {            // signed hex/oct/bin/...
            if ((((int64)1) << ((typ & 511) - 1)) & value) { // if top bit is set, set all bits above it to form a negative value
                value = (maxval ^ ((int64)-1)) + value;
            }
        }

        return value;
    }

overflow:
    *data_offset = old_data_offset;
    error(6);
    return 0;
}

int64 func_read_int64(uint8 *data, ptrszint *data_offset, ptrszint data_size) {
    if (is_error_pending())
        return 0;
    static int32 i;
    static ptrszint old_data_offset;
    old_data_offset = *data_offset;
    i = n_inputnumberfromdata(data, data_offset, data_size);
    // return values:
    // 0=success!
    // 1=Overflow
    // 2=Out of DATA
    // 3=Syntax error
    // note: when read fails the data_offset MUST be restored to its old position
    if (i == 1) { // Overflow
        goto overflow;
    }
    if (i == 2) { // Out of DATA
        error(4);
        return 0;
    }
    if (i == 3) { // Syntax error
        *data_offset = old_data_offset;
        error(2);
        return 0;
    }
    if (n_int64())
        return n_int64_value;
overflow:
    *data_offset = old_data_offset;
    error(6);
    return 0;
}

uint64 func_read_uint64(uint8 *data, ptrszint *data_offset, ptrszint data_size) {
    if (is_error_pending())
        return 0;
    static int32 i;
    static ptrszint old_data_offset;
    old_data_offset = *data_offset;
    i = n_inputnumberfromdata(data, data_offset, data_size);
    // return values:
    // 0=success!
    // 1=Overflow
    // 2=Out of DATA
    // 3=Syntax error
    // note: when read fails the data_offset MUST be restored to its old position
    if (i == 1) { // Overflow
        goto overflow;
    }
    if (i == 2) { // Out of DATA
        error(4);
        return 0;
    }
    if (i == 3) { // Syntax error
        *data_offset = old_data_offset;
        error(2);
        return 0;
    }
    if (n_uint64())
        return n_uint64_value;
overflow:
    *data_offset = old_data_offset;
    error(6);
    return 0;
}

long double func_file_input_float(int32 fileno, int32 typ) {
    if (is_error_pending())
        return 0;
    static int32 i;
    static int64 maxval, minval;
    static int64 value;
    i = n_inputnumberfromfile(fileno);
    if (i == 1) {
        error(6);
        return 0;
    } // overflow
    if (i == 2) {
        error(62);
        return 0;
    } // input past end of file
    if (i == 3)
        return 0; // failed
    if (!n_float()) {
        error(6);
        return 0;
    } // returns n_float_value
    // range test & return value
    if (typ & ISFLOAT) {
        if ((typ & 511) >= 64)
            return n_float_value;
        if (n_float_value > 3.402823466E+38) {
            error(6);
            return 0;
        }
        return n_float_value;
    } else {
        if (n_float_value < (-(9.2233720368547758E+18))) {
            error(6);
            return 0;
        } // too low to store!
        if (n_float_value > 9.2233720368547758E+18) {
            error(6);
            return 0;
        } // too high to store!
        value = qbr(n_float_value);
        if (typ & ISUNSIGNED) {
            maxval = (((int64)1) << (typ & 511)) - 1;
            minval = 0;
        } else {
            maxval = (((int64)1) << ((typ & 511) - 1)) - 1;
            minval = -(((int64)1) << ((typ & 511) - 1));
        }
        if ((value > maxval) || (value < minval)) {
            error(6);
            return 0;
        }

        if (((typ & ISUNSIGNED) == 0) && n_hex) {            // signed hex/oct/bin/...
            if ((((int64)1) << ((typ & 511) - 1)) & value) { // if top bit is set, set all bits above it to form a negative value
                value = (maxval ^ ((int64)-1)) + value;
            }
        }

        return value;
    }
} // func_file_input_float
