// INPUT: qbs_input reads a line from the keyboard (or standard input on the console) into the variables generated code
// lists in qbs_input_variableoffsets and qbs_input_variabletypes, checking each value as it is typed; hexoct2uint64
// reads its &H, &O and &B numbers. Generated code calls both (their declarations are in qbx.cpp), and
// sub_randomize_prompt, at the end, for RANDOMIZE without a seed.

#include "libqb-common.h"

#include "datetime.h"
#include "error_handle.h"
#include "font.h"
#include "graphics.h"
#include "keyboard.h"
#include "qb64rust-utf8.h"
#include "qbs.h"

#include <atomic>
#include <cinttypes>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>

#ifdef QB64_WINDOWS
#    include <windows.h> // Sleep
#endif

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int32 = int32_t;
using int64 = int64_t;
using uint8 = uint8_t;
using uint32 = uint32_t;
using uint64 = uint64_t;

// The flags of a variable's type, as common.h defines them for generated code.
#define ISSTRING 1073741824
#define ISFLOAT 536870912
#define ISUNSIGNED 268435456
#define ISOFFSETINBITS 16777216

extern std::atomic<int32> autodisplay;
extern std::atomic<uint8> stop_program;
extern uint64 hexoct2uint64_value;                   // text-output.cpp
void pset(int32 x, int32 y, uint32 col);             // images.cpp
uint32 point(int32 x, int32 y);                      // drawing.cpp
void sub_pcopy(int32 src, int32 dst);                // screen.cpp

int32 hexoct2uint64(qbs *h) {
    // returns 0 = failed
    //         1 = HEX value (default if unspecified)
    //         2 = OCT value
    //         3 = BIN value
    int32 i, i2;
    uint64 result;
    result = 0;
    int32 type;
    type = 0;
    hexoct2uint64_value = 0;
    if (!h->len)
        return 1;
    if (h->chr[0] != 38)
        return 0; // not "&"
    if (h->len == 1)
        return 1; // "&" received, but awaiting further input
    i = h->chr[1];
    if ((i == 72) || (i == 104))
        type = 1; // "H" or "h"
    if ((i == 79) || (i == 111))
        type = 2; // "O" or "o"
    if ((i == 66) || (i == 98))
        type = 3; // "B" or "b"
    if (!type)
        return 0;
    if (h->len == 2)
        return type;

    // unsigned _int64 max = 18446744073709551615   (decimal, 20 chars)
    //                     = 1111111 etc., max. 64x (binary, 64 chars)
    //                     = 1777777777777777777777 (octal, 22 chars)
    //                     = FFFFFFFFFFFFFFFF       (hex, 16 chars)

    if (type == 1) {
        if (h->len > 18)
            return 0; // larger than int64
        for (i = 2; i < h->len; i++) {
            result <<= 4;
            i2 = h->chr[i];
            //           0      -      9       /       A      -      F       /       a      -      f
            if (((i2 >= 48) && (i2 <= 57)) || ((i2 >= 65) && (i2 <= 70)) || ((i2 >= 97) && (i2 <= 102))) {
                if (i2 >= 97)
                    i2 -= 32;
                if (i2 >= 65)
                    i2 -= 7;
                i2 -= 48;
                // i2 is now a values between 0 and 15
                result += i2;
            } else
                return 0; // invalid character
        } // i
        hexoct2uint64_value = result;
        return 1;
    } // type == 1

    if (type == 2) {
        if (h->len > 24)
            return 0; // larger than int64
        if (h->len == 24) {
            if ((h->chr[2] != 48) && (h->chr[2] != 49))
                return 0; // larger than int64
        }
        for (i = 2; i < h->len; i++) {
            result <<= 3;
            i2 = h->chr[i];
            if ((i2 >= 48) && (i2 <= 55)) { // 0-7
                i2 -= 48;
                result += i2;
            } else
                return 0; // invalid character
        } // i
        hexoct2uint64_value = result;
        return 2;
    } // type == 2

    if (type == 3) {
        if (h->len > 66)
            return 0; // larger than int64
        for (i = 2; i < h->len; i++) {
            result <<= 1;
            i2 = h->chr[i];
            if ((i2 >= 48) && (i2 <= 49)) { // 0-1
                i2 -= 48;
                result += i2;
            } else
                return 0; // invalid character
        } // i
        hexoct2uint64_value = result;
        return 3;
    } // type == 3

    return 0;
}

// The largest values INPUT takes, as digits. For a SINGLE and a DOUBLE: the first digits of the largest value, and of
// the smallest above 0.
static const char *const uint64_max = "18446744073709551615";
static const char *const int64_max = "9223372036854775807";
static const char *const int64_max_neg = "9223372036854775808";
static const char *const single_max = "3402823";
static const char *const single_min = "1401298";
static const char *const double_max = "17976931";
static const char *const double_min = "4940656";
static uint8 significant_digits[8]; // a number's first digits: as many as double_max, the longest of the four
static int32 num_significant_digits;

extern void *qbs_input_variableoffsets[257];
extern int32 qbs_input_variabletypes[257];
static qbs *qbs_input_arguements[257];
static int32 cursor_show_last;

// The size in bits of INPUT's variable argn.
static int32 variable_bits(int32 argn) { return qbs_input_variabletypes[argn] & 511; }

// Adds a character 0 to the text typed for variable argn, so that sscanf can read it, and returns it.
static const char *terminated_argument(int32 argn) {
    qbs_set(qbs_input_arguements[argn], qbs_add(qbs_input_arguements[argn], qbs_new_txt_len("\0", 1)));
    return (const char *)qbs_input_arguements[argn]->chr;
}

// Splits the line typed so far at its commas into qbs_input_arguements, without the quotes around a string (LINE INPUT
// takes the line whole). Returns the number of the last argument, or 0 if the line cannot be right: more arguments
// than variables, or characters after a closing quote.
static int32 split_arguments(const qbs *line, int32 numvariables, bool lineinput) {
    enum { unquoted, in_quotes, after_quotes } quotes = unquoted;
    int32 argn = 1;
    bool firstchr = true;
    qbs_input_arguements[1]->len = 0;

    for (int32 i = 0; i < line->len; i++) {
        uint8 character = line->chr[i];
        if (character == ',' && quotes != in_quotes && !lineinput) {
            argn++;
            if (argn > numvariables)
                return 0;
            quotes = unquoted;
            firstchr = true;
            qbs_input_arguements[argn]->len = 0;
        } else if (character == '"' && firstchr && !lineinput) {
            quotes = in_quotes;
            firstchr = false;
        } else if (character == '"' && quotes == in_quotes) {
            quotes = after_quotes;
        } else if (quotes == after_quotes) {
            return 0;
        } else {
            // from a copy of the character: qbs_add may move the line's text
            qbs_set(qbs_input_arguements[argn],
                    qbs_add(qbs_input_arguements[argn], qbs_new_txt_len((const char *)&character, 1)));
            firstchr = false;
        }
    }
    return argn;
}

// The check_ functions below check the text typed so far for variable argn, and store its value in the variable. They
// return false if the text can be no value of the variable's type, nor the start of one.

static bool check_string(int32 argn) {
    qbs *variable = (qbs *)qbs_input_variableoffsets[argn];
    if (variable->fixed && qbs_input_arguements[argn]->len > variable->len)
        return false;
    qbs_set(variable, qbs_input_arguements[argn]);
    return true;
}

// Finds value, that of an integer of at most 32 bits.
static bool integer_value(int32 argn, int64 *value) {
    const uint8 *cp = qbs_input_arguements[argn]->chr;
    int32 l = qbs_input_arguements[argn]->len;
    bool is_unsigned = qbs_input_variabletypes[argn] & ISUNSIGNED;
    uint64 max = ((uint64)1 << variable_bits(argn)) - 1; // the largest unsigned value
    *value = 0;
    if (l == 0)
        return true;

    if (int32 base = hexoct2uint64(qbs_input_arguements[argn])) {
        if (hexoct2uint64_value > max)
            return false;
        // no more digits than the largest value has
        int32 bits_per_digit = base == 1 ? 4 : base == 2 ? 3 : 1;
        int32 digits = 0;
        for (uint64 rest = max; rest; rest >>= bits_per_digit)
            digits++;
        if (l > 2 + digits)
            return false;
        *value = hexoct2uint64_value;
        return true;
    }

    int32 first = 0;
    bool neg = false;
    if (!is_unsigned) {
        max >>= 1;
        if (cp[0] == '-') {
            if (l == 1)
                return true;
            first = 1;
            neg = true;
            max++;
        }
    }
    // no digit may follow a leading 0
    if (cp[first] == '0' && l > first + 1)
        return false;
    uint64 multiple = 1;
    uint64 total = 0;
    for (int32 i = l - 1; i >= first; i--) {
        if (cp[i] < '0' || cp[i] > '9')
            return false;
        total += multiple * (cp[i] - '0');
        if (total > max)
            return false;
        multiple *= 10;
    }
    *value = neg ? -total : total;
    return true;
}

// An integer of at most 32 bits.
static bool check_integer(int32 argn) {
    int64 value;
    if (!integer_value(argn, &value))
        return false;
    if ((qbs_input_variabletypes[argn] & ISOFFSETINBITS) == 0) // reg. numeric variable
        memcpy(qbs_input_variableoffsets[argn], &value, variable_bits(argn) >> 3);
    return true;
}

// An _INTEGER64: -9223372036854775808 to 9223372036854775807, or 0 to 18446744073709551615 if unsigned.
static bool check_integer64(int32 argn) {
    const uint8 *cp = qbs_input_arguements[argn]->chr;
    int32 l = qbs_input_arguements[argn]->len;
    bool is_unsigned = qbs_input_variabletypes[argn] & ISUNSIGNED;
    if (l == 0) {
        *(int64 *)qbs_input_variableoffsets[argn] = 0;
        return true;
    }

    // QB64Rust: no limit is checked here, since hexoct2uint64 refuses more than 64 bits; QB64pe compared with a limit
    // that only the smaller integers set, so it was whatever the stack held.
    if (hexoct2uint64(qbs_input_arguements[argn])) {
        *(uint64 *)qbs_input_variableoffsets[argn] = hexoct2uint64_value;
        return true;
    }

    int32 first = 0;
    const char *max = is_unsigned ? uint64_max : int64_max;
    if (!is_unsigned && cp[0] == '-') {
        if (l == 1) {
            *(int64 *)qbs_input_variableoffsets[argn] = 0;
            return true;
        }
        first = 1;
        max = int64_max_neg;
    }
    // no digit may follow a leading 0
    if (cp[first] == '0' && l > first + 1)
        return false;
    for (int32 i = first; i < l; i++) {
        if (cp[i] < '0' || cp[i] > '9')
            return false;
    }
    int32 digits = l - first;
    int32 max_digits = (int32)strlen(max);
    if (digits > max_digits || (digits == max_digits && memcmp(cp + first, max, digits) > 0))
        return false;

    if (is_unsigned)
        sscanf(terminated_argument(argn), "%" SCNu64, (uint64_t *)qbs_input_variableoffsets[argn]);
    else
        sscanf(terminated_argument(argn), "%" SCNd64, (int64_t *)qbs_input_variableoffsets[argn]);
    return true;
}

// What a number typed for a floating-point variable is made of, with its first digits in significant_digits.
struct FloatParts {
    int32 digits_before_point; // 0 for 0.????
    int32 digits_after_point;
    int32 zeros_after_point;
    uint64 exponent; // a negative one wraps around; adding it to an int32 gives the right sum
};

static bool is_exponent_letter(uint8 character) {
    return character == 'd' || character == 'D' || character == 'e' || character == 'E';
}

// Reads the exponent, whose letter is at cp[i] and which ends the text (l characters). Makes a D an E, which sscanf
// needs.
static bool scan_exponent(uint8 *cp, int32 l, int32 i, bool is_single, FloatParts *parts) {
    if (cp[i] == 'd' || cp[i] == 'D') {
        if (is_single)
            return false;
        cp[i] = 'E';
    }
    i++;
    bool neg = i < l && cp[i] == '-';
    if (i < l && (cp[i] == '-' || cp[i] == '+'))
        i++;
    if (i == l)
        return true; // the digits are still to come
    // no digit may follow a leading 0
    if (cp[i] == '0' && l > i + 1)
        return false;
    uint64 multiple = 1;
    uint64 value = 0;
    for (int32 digit = l - 1; digit >= i; digit--) {
        if (cp[digit] < '0' || cp[digit] > '9')
            return false;
        value += multiple * (cp[digit] - '0');
        multiple *= 10;
    }
    parts->exponent = neg ? -value : value;
    return true;
}

// Keeps the number's next digit, if it is one of the first that compare_digits needs.
static void add_significant_digit(uint8 digit) {
    if (num_significant_digits < (int32)sizeof(significant_digits))
        significant_digits[num_significant_digits++] = digit;
}

// Reads the number at cp[first], l characters with what is before it: 9999[.]9999[E/D][+/-]99999
static bool scan_float(uint8 *cp, int32 l, int32 first, bool is_single, FloatParts *parts) {
    int32 i;
    for (i = first; i < l && cp[i] != '.'; i++) {
        if (is_exponent_letter(cp[i]))
            return i > first && scan_exponent(cp, l, i, is_single, parts);
        if (cp[i] < '0' || cp[i] > '9')
            return false;
        parts->digits_before_point++;
        // nb. because leading 0 is handled differently, all digits are significant
        add_significant_digit(cp[i]);
    }
    if (i == l)
        return true;

    int32 after_point = i + 1;
    bool only_zeros = true;
    for (i = after_point; i < l; i++) {
        if (is_exponent_letter(cp[i]) && num_significant_digits)
            return i > after_point && scan_exponent(cp, l, i, is_single, parts);
        if (cp[i] < '0' || cp[i] > '9')
            return false;
        if (cp[i] != '0')
            only_zeros = false;
        if (only_zeros)
            parts->zeros_after_point++;
        parts->digits_after_point++;
        if (num_significant_digits || cp[i] != '0')
            add_significant_digit(cp[i]);
    }
    return true;
}

// The range and precision of SINGLE or DOUBLE. A position is that of a number's first digit other than 0: 1 for 1.0,
// 2 for 12.0, 0 for 0.1, -1 for 0.01.
struct FloatLimits {
    int32 max_position;
    const char *max_digits; // a number at max_position may not start with more than these
    int32 min_position;
    const char *min_digits; // a number at min_position may not start with less than these
    int32 precision;        // the most digits a number with digits after its point may have
};

// QB:           +-3.402823 E+38 to +-1.401298 E-45
// WIKIPEDIA:    +-3.4028234 E+38 to ?
// OTHER SOURCE: +-3.402823466 E+38 to +-1.175494351 E-38
static const FloatLimits single_limits = {39, single_max, -44, single_min, 8};

// QB: Double (15-digit) precision +-1.7976931 D+308 to +-4.940656 D-324
// WIKIPEDIA:    +-1.7976931348623157 D+308 to ???
// OTHER SOURCE: +-1.7976931348623157 D+308 to +-2.2250738585072014E-308
static const FloatLimits double_limits = {309, double_max, -323, double_min, 16};

// Compares the number's first digits with those given, as memcmp does; only as many as both have.
static int compare_digits(const char *digits) {
    int32 count = (int32)strlen(digits);
    if (count > num_significant_digits)
        count = num_significant_digits;
    return memcmp(significant_digits, digits, count);
}

static bool within_limits(FloatParts parts, const FloatLimits &limits) {
    // special case->single 0 after point
    if (parts.zeros_after_point == 1 && parts.digits_after_point == 1) {
        parts.digits_after_point = 0;
        parts.zeros_after_point = 0;
    }
    // QB64pe's limits: 43 zeros for a SINGLE, 322 for a DOUBLE
    if (parts.zeros_after_point > -limits.min_position - 1)
        return false; // cannot go any further without reversal by exponent
    if (parts.digits_before_point == 0 && parts.digits_after_point == parts.zeros_after_point)
        return true; // only 0's

    // nb. this blocks typing a long number and then a negative exponent to validate it
    int32 position = parts.digits_before_point ? parts.digits_before_point : -parts.zeros_after_point;
    position = position + parts.exponent;
    if (position > limits.max_position)
        return false;
    if (position == limits.max_position && compare_digits(limits.max_digits) > 0)
        return false;

    // check for pointless levels of precision (eg. 1.21351273512653625116212!)
    if (parts.digits_after_point) {
        int32 digits = parts.digits_before_point ? parts.digits_before_point + parts.digits_after_point
                                                 : parts.digits_after_point - parts.zeros_after_point;
        if (digits > limits.precision)
            return false;
    }

    if (position < limits.min_position)
        return false;
    return position != limits.min_position || compare_digits(limits.min_digits) >= 0;
}

// Adds value to the floating-point variable argn.
static void add_to_float(int32 argn, int64 value) {
    if (variable_bits(argn) == 32)
        *(float *)qbs_input_variableoffsets[argn] += value;
    if (variable_bits(argn) == 64)
        *(double *)qbs_input_variableoffsets[argn] += value;
    if (variable_bits(argn) == 256)
        *(long double *)qbs_input_variableoffsets[argn] += value;
}

// A SINGLE, DOUBLE or _FLOAT.
static bool check_float(int32 argn) {
    uint8 *cp = qbs_input_arguements[argn]->chr;
    int32 l = qbs_input_arguements[argn]->len;
    int32 bits = variable_bits(argn);
    if (bits == 32)
        *(float *)qbs_input_variableoffsets[argn] = 0;
    if (bits == 64)
        *(double *)qbs_input_variableoffsets[argn] = 0;
    if (bits == 256)
        *(long double *)qbs_input_variableoffsets[argn] = 0;
    if (l == 0)
        return true;

    if (hexoct2uint64(qbs_input_arguements[argn])) {
        // added in parts that a signed integer holds
        uint64 rest = hexoct2uint64_value;
        for (; rest > INT64_MAX; rest -= INT64_MAX)
            add_to_float(argn, INT64_MAX);
        add_to_float(argn, rest);
        return true;
    }

    int32 first = cp[0] == '-' ? 1 : 0;
    if (first == l)
        return true;
    // after a leading 0 only a decimal point is possible
    // nb. of course, user could have typed D or E BUT there is no point
    //    calculating 0 to the power of anything!
    if (cp[first] == '0') {
        first++;
        if (first == l)
            return true;
        if (cp[first] != '.')
            return false;
    }

    FloatParts parts = {};
    num_significant_digits = 0;
    if (!scan_float(cp, l, first, bits == 32, &parts))
        return false;

    if (bits == 32) {
        if (!within_limits(parts, single_limits))
            return false;
        sscanf(terminated_argument(argn), "%f", (float *)qbs_input_variableoffsets[argn]);
    }
    if (bits == 64) {
        if (!within_limits(parts, double_limits))
            return false;
        sscanf(terminated_argument(argn), "%lf", (double *)qbs_input_variableoffsets[argn]);
    }
    if (bits == 256) {
        // at present, there is no defined limit for FLOAT type numbers, so no restrictions
        // are applied!
        static double sscanf_fix; // sscanf leaves it as it was when nothing parses: kept, as in QB64pe
        sscanf(terminated_argument(argn), "%lf", &sscanf_fix);
        *(long double *)qbs_input_variableoffsets[argn] = sscanf_fix;
    }
    return true;
}

// Checks the line typed so far, and stores the value of its last argument. Returns false if its last character must go.
static bool check_line(const qbs *line, int32 numvariables, bool lineinput) {
    int32 argn = split_arguments(line, numvariables, lineinput);
    if (!argn)
        return false;
    // ASSUME LEADING & TRAILING SPACES REMOVED!
    if (qbs_input_variabletypes[argn] & ISSTRING)
        return check_string(argn);
    if (qbs_input_variabletypes[argn] & ISFLOAT)
        return check_float(argn);
    if (variable_bits(argn) <= 32)
        return check_integer(argn);
    if (variable_bits(argn) == 64)
        return check_integer64(argn);
    return true; // uncheckable types are valid
}

// Draws the box cursor of a graphics page, or removes it: both invert its pixels.
static void toggle_box_cursor() {
    int32 alpha = write_page->alpha_disabled;
    write_page->alpha_disabled = 1;
    int32 fy = fontheight[write_page->font];
    int32 fx = fontwidth[write_page->font];
    if (!fx)
        fx = 1;
    int32 cw = fx;
    if ((write_page->font >= 32) || (write_page->compatible_mode == 256) || (write_page->compatible_mode == 32))
        cw = 1;
    int32 y2 = (write_page->cursor_y - 1) * fy;
    for (int32 y = 0; y < fy; y++) {
        int32 x2 = (write_page->cursor_x - 1) * fx;
        for (int32 x = 0; x < cw; x++) {
            pset(x2, y2, point(x2, y2) ^ write_page->color);
            x2++;
        }
        y2++;
    }
    write_page->alpha_disabled = alpha;
}

// What qbs_input holds while the user types.
struct InputState {
    qbs *line;     // the characters accepted so far
    qbs *key;      // the key last pressed
    int32 spaces;  // how many spaces of a tab are still to be added
    uint32 qbs_tmp_base;
    // a copy of the image INPUT began on, with its cursor, and one to draw on
    int32 dest_image, dest_image_temp;
    int32 cursor_x, cursor_y, holding_cursor;
};

enum class KeyWait { pressed, input_ended, program_stopped };

// Waits for a key that is one character, with the box cursor flashing on a graphics page, and leaves it in state.key.
static KeyWait wait_for_key(InputState &state) {
    bool showing_cursor = false;
    do {
        if (!write_page->text) {
            bool show = true;
            if ((write_page->font >= 32) || (write_page->compatible_mode == 256) || (write_page->compatible_mode == 32))
                show = !(GetTicks() & 512);
            if (show != showing_cursor) {
                showing_cursor = show;
                toggle_box_cursor();
            }
        }

        if (state.spaces) {
            state.spaces--;
            qbs_set(state.key, qbs_new_txt(" "));
        } else {
            if (write_page->console) {
                int32 chr = qb64rust_stdin_getc(); // QB64Rust: UTF-8 from a Windows console (utf8-input, design D4)
                if (chr == EOF && !state.line->len)
                    return KeyWait::input_ended;
                if (chr == '\n' || chr == EOF) // a last line without a newline is taken as ended
                    chr = 13;
                qbs_set(state.key, qbs_new_txt(" "));
                state.key->chr[0] = chr;
            } else {
                Sleep(10);
                qbs_set(state.key, qbs_inkey());
            }
            qbs_cleanup(state.qbs_tmp_base, 0);
        }
        if (stop_program)
            return KeyWait::program_stopped;
        // QB64Rust: a UTF-8 program's typed character is a key of 2 to 4 bytes (utf8-input, design D2)
    } while (state.key->len != 1 && !(qb64rust_strings_utf8 && state.key->len > 1 && state.key->chr[0] >= 192));

    if (!write_page->text && showing_cursor)
        toggle_box_cursor();
    return KeyWait::pressed;
}

// Takes the last character off the line, which has one, and draws the line again on the image INPUT began on.
static void remove_last_character(InputState &state) {
    qbs *line = state.line;
    int32 i;
    line->len--;
    // QB64Rust: in a window, a UTF-8 program's backspace removes the whole last character (utf8-input, design D2)
    if (qb64rust_strings_utf8 && !write_page->console) {
        i = line->len;
        while (i > 0 && (line->chr[i] & 0xC0) == 0x80 && line->len - i < 3)
            i--;
        if (line->chr[i] >= 192)
            line->len = i;
    }
    int32 dest = func__dest();                          // backup current dest
    sub_pcopy(state.dest_image, state.dest_image_temp); // copy original background to temp
    // write characters to temp
    sub__dest(state.dest_image_temp);
    write_page->cursor_x = state.cursor_x;
    write_page->cursor_y = state.cursor_y;
    write_page->holding_cursor = state.holding_cursor;
    if (qb64rust_strings_utf8) {
        // one character at a time, as the loop below prints one byte at a time
        int32 length;
        for (i = 0; i < line->len; i += length) {
            qb64rust_utf8_next(line->chr, line->len, i, &length);
            qbs_print(qbs_new_txt_len((char *)line->chr + i, length), 0);
        }
    } else {
        for (i = 0; i < line->len; i++) {
            state.key->chr[0] = line->chr[i];
            qbs_print(state.key, 0);
        }
    }
    sub__dest(dest);
    // copy temp to dest
    sub_pcopy(state.dest_image_temp, dest);
    // update cursor
    write_page->cursor_x = img[-state.dest_image_temp].cursor_x;
    write_page->cursor_y = img[-state.dest_image_temp].cursor_y;
}

// Lets the user type the line, until Enter.
static KeyWait edit_line(InputState &state, int32 numvariables, bool lineinput) {
    for (;;) {
        while (!check_line(state.line, numvariables, lineinput))
            remove_last_character(state);

        KeyWait result = wait_for_key(state);
        if (result != KeyWait::pressed)
            return result;

        switch (state.key->chr[0]) {
        case 13:
            return KeyWait::pressed;
        case 7: // beep!
            qbs_print(state.key, 0);
            break;
        case 8: // backspace
            if (state.line->len)
                remove_last_character(state);
            break;
        case 9: // tab
            state.spaces = 8 - (state.line->len & 7);
            break;
        case 10: // linefeed
        // other ASCII chars that cannot be printed
        case 11:
        case 12:
        case 28:
        case 29:
        case 30:
        case 31:
            break;
        default:
            if (!write_page->console)
                qbs_print(state.key, 0);
            qbs_set(state.line, qbs_add(state.line, state.key));
        }
    }
}

// input method (complex, calls other qbs functions)
void qbs_input(int32 numvariables, uint8 newline) {
    if (is_error_pending())
        return;
    int32 i;

    int32 autodisplay_backup;
    autodisplay_backup = autodisplay;
    autodisplay = 1;

    int32 source_backup;
    source_backup = func__source();
    sub__source(func__dest());

    // duplicate dest image so any changes can be reverted
    InputState state = {};
    state.dest_image = func__copyimage(func__dest(), NULL, NULL);
    if (state.dest_image == -1)
        error(516); // out of memory
    state.dest_image_temp = func__copyimage(func__dest(), NULL, NULL);
    if (state.dest_image_temp == -1)
        error(517); // out of memory
    state.cursor_x = write_page->cursor_x;
    state.cursor_y = write_page->cursor_y;
    state.holding_cursor = write_page->holding_cursor;

    state.qbs_tmp_base = qbs_tmp_list_nexti;

    bool lineinput = false;
    if (qbs_input_variabletypes[1] & ISSTRING) {
        if (qbs_input_variabletypes[1] & 512) {
            qbs_input_variabletypes[1] = -512;
            lineinput = true;
        }
    }

    cursor_show_last = write_page->cursor_show;
    write_page->cursor_show = 1;

    state.line = qbs_new(0, 0); // not temp so must be freed
    state.key = qbs_new(0, 0);  // not temp so must be freed

    for (i = 1; i <= numvariables; i++)
        qbs_input_arguements[i] = qbs_new(0, 0);

    // init all passed variables to 0 or ""
    for (i = 1; i <= numvariables; i++) {

        if (qbs_input_variabletypes[i] & ISSTRING) { // STRING
            if (((qbs *)qbs_input_variableoffsets[i])->fixed) {
                memset(((qbs *)qbs_input_variableoffsets[i])->chr, 32, ((qbs *)qbs_input_variableoffsets[i])->len);
            } else {
                ((qbs *)qbs_input_variableoffsets[i])->len = 0;
            }
        }

        if ((qbs_input_variabletypes[i] & ISOFFSETINBITS) == 0) { // reg. numeric variable
            memset(qbs_input_variableoffsets[i], 0, (qbs_input_variabletypes[i] & 511) >> 3);
        }

        // bit referenced?

    } // i

    KeyWait result = edit_line(state, numvariables, lineinput);
    if (result == KeyWait::program_stopped)
        return;
    if (result == KeyWait::input_ended)
        error(62); // Input past end of file
    else if (newline && !write_page->console)
        qbs_print(qbs_new_txt(""), 1);

    for (i = 1; i <= numvariables; i++)
        qbs_free(qbs_input_arguements[i]);
    qbs_free(state.line);
    qbs_free(state.key);

    write_page->cursor_show = cursor_show_last;

    sub__freeimage(state.dest_image, 1);
    sub__freeimage(state.dest_image_temp, 1);

    if (autodisplay_backup == 0) {
        autodisplay = -1; // toggle request
        while (autodisplay)
            Sleep(1);
    }

    sub__source(source_backup);
}

// RANDOMIZE without a seed: asks for one on the screen and seeds RND with it (QB64Rust: moved here from libqb.cpp's
// sub_randomize, so that a program without INPUT or such a RANDOMIZE links none of this file). Generated code calls
// it in place of sub_randomize(NULL,0).
extern uint32 rnd_seed; // libqb.cpp

void sub_randomize_prompt() {
    if (is_error_pending())
        return;

    qbs_print(qbs_new_txt("Random-number seed (-32768 to 32767)? "), 0);
    int16_t integerseed;
    qbs_input_variabletypes[1] = 16; // id.t=16 'a signed 16 bit integer
    qbs_input_variableoffsets[1] = &integerseed;
    qbs_input(1, 1);
    // rnd_seed = (m And &hffff) Shl 8 Or (rnd_seed And &hff) 'nb. as in sub_randomize
    rnd_seed = ((integerseed & 0xffff) << 8) | (rnd_seed & 0xff);
}
