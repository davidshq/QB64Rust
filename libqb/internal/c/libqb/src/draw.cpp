// DRAW: sub_draw runs a string of drawing commands, and draw_num reads one number of it.
// Generated code calls sub_draw (its declaration is in qbx.cpp).

#include "libqb-common.h"

#include "cmem.h"
#include "error_handle.h"
#include "graphics.h"
#include "qbs.h"
#include "rounding.h"

#include <cmath>
#include <cstdint>

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int8 = int8_t;
using int16 = int16_t;
using int32 = int32_t;
using int64 = int64_t;
using uint8 = uint8_t;
using uint16 = uint16_t;
using uint32 = uint32_t;
using uint64 = uint64_t;

// libqb.cpp's line and PAINT (libqb-cpp/drawing.cpp), which DRAW draws with.
void fast_line(int32 x1, int32 y1, int32 x2, int32 y2, uint32 col);
void sub_paint(float x, float y, uint32 fillcol, uint32 bordercol, qbs *backgroundstr, int32 passed);

// The string DRAW is reading and the position in it. A substring that X runs takes their place until it ends.
static int32 sub_draw_i;
static uint8 *sub_draw_cp;
static int32 sub_draw_len;

// What draw_num read: invalid after a sign or a misplaced point with no digit after it, or a variable it cannot
// read; undefined when it read no number at all.
static int32 draw_num_invalid;
static int32 draw_num_undefined;

// The value of the variable after "=": its type's byte and its offset in DBLOCK, as VARPTR$ gives them.
static double draw_num_variable() {
    if ((sub_draw_i + 2) >= sub_draw_len) {
        draw_num_invalid = 1;
        return 0;
    } // not enough data!
    int32 c = sub_draw_cp[sub_draw_i];
    int32 offset = sub_draw_cp[sub_draw_i + 2] * 256 + sub_draw_cp[sub_draw_i + 1];
    sub_draw_i += 3;
    uint8 *v = &cmem[1280 + offset];
    double d;
    // The type's byte, plus 128 when unsigned: BYTE=1, INTEGER=2, STRING=3 (unsupported), SINGLE=4, INT64=5,
    // FLOAT=6, DOUBLE=8, LONG=20, BIT=64+n (unsupported).
    switch (c) {
    case 1:
        d = *((int8 *)v);
        break;
    case 1 + 128:
        d = *((uint8 *)v);
        break;
    case 2:
        d = *((int16 *)v);
        break;
    case 2 + 128:
        d = *((uint16 *)v);
        break;
    case 4:
        d = *((float *)v);
        break;
    case 5:
        d = *((int64 *)v);
        break;
    case 5 + 128:
        d = *((uint64 *)v);
        break;
    case 6:
        d = *((long double *)v);
        break;
    case 8:
        d = *((double *)v);
        break;
    case 20:
        d = *((int32 *)v);
        break;
    case 20 + 128:
        d = *((uint32 *)v);
        break;
    default:
        // unknown/unsupported types(bit/string) return an error
        draw_num_invalid = 1;
        return 0;
    }
    draw_num_invalid = 0;
    draw_num_undefined = 0;
    return d;
}

double draw_num() {
    int32 c, dp;
    double d, dp_mult = 0, sgn; // dp_mult is read only once dp is set, which sets it

    draw_num_invalid = 0;
    draw_num_undefined = 1;
    d = 0;
    dp = 0;
    sgn = 1;

    for (; sub_draw_i < sub_draw_len; sub_draw_i++) {
        c = sub_draw_cp[sub_draw_i];

        if ((c == 32) || (c == 9))
            continue; // skip whitespace

        if ((c >= 48) && (c <= 57)) {
            c -= 48;
            if (dp) {
                d += (((double)c) * dp_mult);
                dp_mult /= 10.0;
            } else {
                d = (d * 10) + c;
            }
            draw_num_undefined = 0;
            draw_num_invalid = 0;
            continue;
        }

        if (c == 45) { //-
            if (dp || (!draw_num_undefined))
                return d * sgn;
            sgn = -sgn;
            draw_num_invalid = 1;
            continue;
        }

        if (c == 43) { //+
            if (dp || (!draw_num_undefined))
                return d * sgn;
            draw_num_invalid = 1;
            continue;
        }

        if (c == 46) { //.
            if (dp)
                return d * sgn;
            dp = 1;
            dp_mult = 0.1;
            if (!draw_num_undefined)
                draw_num_invalid = 1;
            continue;
        }

        if (c == 61) { //=
            if (draw_num_invalid || dp || (!draw_num_undefined)) {
                draw_num_invalid = 1;
                return 0;
            } // leading data invalid!
            sub_draw_i++;
            if (sub_draw_i >= sub_draw_len)
                return d * sgn; // "=" at the end reads no number
            return draw_num_variable();
        }

        return d * sgn;
    }
    return d * sgn;
}

// The steps of U (v), R (h), E (e) and F (f). D, L, G and H step the other way.
struct draw_vectors {
    double vx, vy, hx, hy, ex, ey, fx, fy;
};

// Turns the step (x, y) by the angle whose sine and cosine are given.
static void draw_turn(double &x, double &y, double sin_ta, double cos_ta) {
    double px2 = x, py2 = y;
    x = px2 * cos_ta + py2 * sin_ta;
    y = py2 * cos_ta - px2 * sin_ta;
}

// The steps for the aspect ratio r, turned by ta degrees. Turning by 0 degrees would leave every value as it is, so
// it is skipped.
static draw_vectors draw_turned_vectors(double r, double ta) {
    draw_vectors v;
    v.vx = 0;
    v.vy = -1;
    v.ex = r;
    v.ey = -1;
    v.hx = r;
    v.hy = 0;
    v.fx = r;
    v.fy = 1;
    if (ta) {
        double d = ta * 0.0174532925199433;
        double sin_ta = std::sin(d);
        double cos_ta = std::cos(d);
        draw_turn(v.vx, v.vy, sin_ta, cos_ta);
        draw_turn(v.hx, v.hy, sin_ta, cos_ta);
        draw_turn(v.ex, v.ey, sin_ta, cos_ta);
        draw_turn(v.fx, v.fy, sin_ta, cos_ta);
    }
    return v;
}

void sub_draw(qbs *s) {
    if (is_error_pending())
        return;

    /*

        Aspect ratio determination:
        32/256 modes always assume 1:1 ratio
        All other modes (1-13) determine their aspect ratio from the destination surface's dimensions (presuming it is stretched onto a 4:3 ratio monitor)

        Reference:
        Line-drawing and cursor-movement commands:
        D[n%]            Moves cursor down n% units.
        E[n%]            Moves cursor up and right n% units.
        F[n%]            Moves cursor down and right n% units.
        G[n%]            Moves cursor down and left n% units.
        H[n%]            Moves cursor up and left n% units.
        L[n%]            Moves cursor left n% units.
        M[{+|-}]x%,y%    Moves cursor to point x%,y%. If x% is preceded
        by + or -, moves relative to the current point.
        -+/- relative ONLY if after the M, after comma doesn't affect method
        -nothing to do with VIEW/WINDOW coordinates (but still clipped)
        R[n%]            Moves cursor right n% units.
        U[n%]            Moves cursor up n% units.
        [B]              Optional prefix that moves cursor without drawing.
        [N]              Optional prefix that draws and returns cursor to
        its original position.
        *Prefixes B&N can be used anywhere. They set (not toggle) their respective states. They are only cleared if they are used in a statement. They are
       forgotten when a new DRAW statement is called. Color, rotation, and scale commands: An%              Rotates an object n% * 90 degrees (n% can be 0, 1,
        2, or 3).
        Cn%              Sets the drawing color (n% is a color attribute).

        Pn1%,n2%         Sets the paint fill and border colors of an object
        (n1% is the fill-color attribute, n2% is the
        border-color attribute).
        Sn%              Determines the drawing scale by setting the length
        of a unit of cursor movement. The default n% is 4,
        which is equivalent to 1 pixel.
        TAn%             Turns an angle n% degrees (-360 through 360).

        -If you omit n% from line-drawing and cursor-movement commands, the
        cursor moves 1 unit.
        -To execute a DRAW command substring from a DRAW command string, use
        the "X" command:
        DRAW "X"+ VARPTR$(commandstring$)
    */

    // r is 1 for a mode below 14 that has no ratio of its own; no page has one (modes 3 to 6 do not exist).
    double r = 1, ir, xx, yy, px, py, px2, py2, d;
    draw_vectors v;
    int64 c64, c64c;
    uint32 col;
    int32 x, c, prefix_b, prefix_n, offset;
    // The strings that X left, to go on with when its substring ends. The length and position are 32-bit, as the
    // first string may be longer than 65,535 characters; QB64pe's 16 bits lost its end (D-112).
    static uint8 *stack_s[8192];
    static int32 stack_len[8192];
    static int32 stack_i[8192];
    int32 stacksize;
    double draw_ta;
    double draw_scale;

    if (write_page->text) {
        error(5);
        return;
    }

    draw_ta = write_page->draw_ta;
    draw_scale = write_page->draw_scale;

    if (write_page->compatible_mode <= 13) {
        if (write_page->compatible_mode == 1)
            r = 4.0 / ((3.0 / 200.0) * 320.0);
        if (write_page->compatible_mode == 2)
            r = 4.0 / ((3.0 / 200.0) * 640.0);
        if (write_page->compatible_mode == 7)
            r = 4.0 / ((3.0 / 200.0) * 320.0);
        if (write_page->compatible_mode == 8)
            r = 4.0 / ((3.0 / 200.0) * 640.0);
        if (write_page->compatible_mode == 9)
            r = 4.0 / ((3.0 / 350.0) * 640.0);
        if (write_page->compatible_mode == 10)
            r = 4.0 / ((3.0 / 350.0) * 640.0);
        if (write_page->compatible_mode == 11)
            r = 4.0 / ((3.0 / 480.0) * 640.0);
        if (write_page->compatible_mode == 12)
            r = 4.0 / ((3.0 / 480.0) * 640.0);
        if (write_page->compatible_mode == 13)
            r = 4.0 / ((3.0 / 200.0) * 320.0);
        // Old method: r=4.0 /( (3.0/((double)write_page->height)) * ((double)write_page->width) ); //calculate aspect ratio of image
        ir = 1 / r; // note: all drawing must multiply the x offset by ir (inverse ratio)
    } else {
        r = 1;
        ir = 1;
    }

    v = draw_turned_vectors(r, draw_ta);

    // convert x,y image position into a pixel coordinate
    if (write_page->clipping_or_scaling) {
        if (write_page->clipping_or_scaling == 2) {
            px = write_page->x * write_page->scaling_x + write_page->scaling_offset_x + write_page->view_offset_x;
            py = write_page->y * write_page->scaling_y + write_page->scaling_offset_y + write_page->view_offset_y;
        } else {
            px = write_page->x + write_page->view_offset_x;
            py = write_page->y + write_page->view_offset_y;
        }
    } else {
        px = write_page->x;
        py = write_page->y;
    }

    col = write_page->draw_color;
    prefix_b = 0;
    prefix_n = 0;

    stacksize = 0;

    sub_draw_cp = s->chr;
    sub_draw_len = s->len;
    sub_draw_i = 0;

    for (;;) {
        if (sub_draw_i >= sub_draw_len) {
            if (!stacksize)
                break;
            // revert from X-stack
            stacksize--;
            sub_draw_cp = stack_s[stacksize];
            sub_draw_len = stack_len[stacksize];
            sub_draw_i = stack_i[stacksize]; // restore state
            continue;
        }
        c = sub_draw_cp[sub_draw_i];

        if ((c >= 97) && (c <= 122))
            c -= 32; // ucase c

        if (c == 77) { // M
            do {
                sub_draw_i++;
                if (sub_draw_i >= sub_draw_len) {
                    error(5);
                    return;
                }
                c = sub_draw_cp[sub_draw_i];
            } while ((c == 32) || (c == 9)); // skip whitespace
            // check for absolute/relative positioning
            if ((c == 43) || (c == 45))
                x = 1;
            else
                x = 0;
            px2 = draw_num();
            if (draw_num_invalid || draw_num_undefined) {
                error(5);
                return;
            }
            c = sub_draw_cp[sub_draw_i];
            if (c != 44) {
                error(5);
                return;
            } // expected ,
            sub_draw_i++;
            py2 = draw_num();
            if (draw_num_invalid || draw_num_undefined) {
                error(5);
                return;
            }
            if (x) { // relative positioning
                xx = (px2 * ir) * v.hx - (py2 * ir) * v.vx;
                yy = px2 * v.hy - py2 * v.vy;
                px2 = px + xx * draw_scale;
                py2 = py + yy * draw_scale;
            }
            if (!prefix_b)
                fast_line(qbr(px), qbr(py), qbr(px2), qbr(py2), col);
            if (!prefix_n) {
                px = px2;
                py = py2;
            } // update position
            prefix_b = 0;
            prefix_n = 0;
            continue;
        }

        if (c == 84) { // T(A)
            do {
                sub_draw_i++;
                if (sub_draw_i >= sub_draw_len) {
                    error(5);
                    return;
                }
                c = sub_draw_cp[sub_draw_i];
            } while ((c == 32) || (c == 9)); // skip whitespace
            if ((c != 65) && (c != 97)) {
                error(5);
                return;
            } // not TA
            sub_draw_i++;
            d = draw_num();
            if (draw_num_invalid || draw_num_undefined) {
                error(5);
                return;
            }
            draw_ta = d;
            write_page->draw_ta = draw_ta;
            v = draw_turned_vectors(r, draw_ta); // note: ta rotation is not relative to previous angle
            continue;
        }

        if ((c == 85) || (c == 68) || (c == 76) || (c == 82) || (c == 69) || (c == 70) || (c == 71) || (c == 72)) {
            switch (c) {
            case 85: // U
                xx = v.vx;
                yy = v.vy;
                break;
            case 68: // D
                xx = -v.vx;
                yy = -v.vy;
                break;
            case 76: // L
                xx = -v.hx;
                yy = -v.hy;
                break;
            case 82: // R
                xx = v.hx;
                yy = v.hy;
                break;
            case 69: // E
                xx = v.ex;
                yy = v.ey;
                break;
            case 70: // F
                xx = v.fx;
                yy = v.fy;
                break;
            case 71: // G
                xx = -v.ex;
                yy = -v.ey;
                break;
            default: // H
                xx = -v.fx;
                yy = -v.fy;
                break;
            }
            sub_draw_i++;
            d = draw_num();
            if (draw_num_invalid) {
                error(5);
                return;
            }
            if (draw_num_undefined)
                d = 1;
            xx *= d;
            yy *= d;
            //***apply scaling here***
            xx = xx * ir;
            px2 = px + xx * draw_scale;
            py2 = py + yy * draw_scale;
            if (!prefix_b)
                fast_line(qbr(px), qbr(py), qbr(px2), qbr(py2), col);
            if (!prefix_n) {
                px = px2;
                py = py2;
            } // update position
            prefix_b = 0;
            prefix_n = 0;
            continue;
        }

        if (c == 67) { // C
            sub_draw_i++;
            d = draw_num();
            if (draw_num_invalid || draw_num_undefined) {
                error(5);
                return;
            }
            c64 = d;
            xx = c64;
            if (xx != d) {
                error(5);
                return;
            } // non-integer
            col = c64;
            write_page->draw_color = col;
            continue;
        }

        if (c == 66) { // B (move without drawing prefix)
            prefix_b = 1;
            sub_draw_i++;
            continue;
        }

        if (c == 78) { // N (draw without moving)
            prefix_n = 1;
            sub_draw_i++;
            continue;
        }

        if (c == 83) { // S
            sub_draw_i++;
            d = draw_num();
            if (draw_num_invalid || draw_num_undefined) {
                error(5);
                return;
            }
            if (d < 0) {
                error(5);
                return;
            }
            draw_scale = d / 4.0;
            write_page->draw_scale = draw_scale;
            continue;
        }

        if (c == 80) { // P
            sub_draw_i++;
            d = draw_num();
            if (draw_num_invalid || draw_num_undefined) {
                error(5);
                return;
            }
            c64 = d;
            xx = c64;
            if (xx != d) {
                error(5);
                return;
            } // non-integer
            c64c = c64;
            c = sub_draw_cp[sub_draw_i];
            if (c != 44) {
                error(5);
                return;
            } // expected ,
            sub_draw_i++;
            d = draw_num();
            if (draw_num_invalid || draw_num_undefined) {
                error(5);
                return;
            }
            c64 = d;
            xx = c64;
            if (xx != d) {
                error(5);
                return;
            } // non-integer
            // revert px,py to x,y offsets
            if (write_page->clipping_or_scaling) {
                if (write_page->clipping_or_scaling == 2) {
                    xx = (px - write_page->view_offset_x - write_page->scaling_offset_x) / write_page->scaling_x;
                    yy = (py - write_page->view_offset_y - write_page->scaling_offset_y) / write_page->scaling_y;
                } else {
                    xx = px - write_page->view_offset_x;
                    yy = py - write_page->view_offset_y;
                }
            } else {
                xx = px;
                yy = py;
            }
            sub_paint(xx, yy, c64c, c64, NULL, 2 + 4);
            col = c64c;
            continue;
        }

        if (c == 65) { // A
            sub_draw_i++;
            d = draw_num();
            if (draw_num_invalid || draw_num_undefined) {
                error(5);
                return;
            }
            if (d == 0)
                draw_ta = 0;
            else if (d == 1)
                draw_ta = 90;
            else if (d == 2)
                draw_ta = 180;
            else if (d == 3)
                draw_ta = 270;
            else {
                error(5);
                return; // invalid value
            }
            write_page->draw_ta = draw_ta;
            v = draw_turned_vectors(r, draw_ta);
            continue;
        }

        if (c == 88) { // X
            sub_draw_i++;
            if ((sub_draw_i + 2) >= sub_draw_len) {
                error(5);
                return;
            }
            if (sub_draw_cp[sub_draw_i] != 3) {
                error(5);
                return;
            }
            offset = sub_draw_cp[sub_draw_i + 2] * 256 + sub_draw_cp[sub_draw_i + 1]; // offset of string descriptor in DBLOCK
            sub_draw_i += 3;
            if (stacksize == 8192) {
                error(6);
                return;
            } // X-stack "OVERFLOW" (should never occur because DBLOCK will overflow first)
            stack_s[stacksize] = sub_draw_cp;
            stack_len[stacksize] = sub_draw_len;
            stack_i[stacksize] = sub_draw_i;
            stacksize++; // backup state
            // set new state
            sub_draw_i = 0;
            x = cmem[1280 + offset + 3] * 256 + cmem[1280 + offset + 2];
            sub_draw_cp = &cmem[1280] + x;
            sub_draw_len = cmem[1280 + offset + 1] * 256 + cmem[1280 + offset + 0];
            continue;
        }

        if ((c == 32) || (c == 9) || (c == 59)) {
            sub_draw_i++;
            continue;
        } // skip whitespace/semicolons

        error(5);
        return; // unknown command encountered!
    }

    // revert px,py to image->x,y offsets
    if (write_page->clipping_or_scaling) {
        if (write_page->clipping_or_scaling == 2) {
            px = (px - write_page->view_offset_x - write_page->scaling_offset_x) / write_page->scaling_x;
            py = (py - write_page->view_offset_y - write_page->scaling_offset_y) / write_page->scaling_y;
        } else {
            px = px - write_page->view_offset_x;
            py = py - write_page->view_offset_y;
        }
    }
    write_page->x = px;
    write_page->y = py;
}
