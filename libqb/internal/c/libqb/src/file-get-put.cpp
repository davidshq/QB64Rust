// File GET and PUT: sub_get and sub_put read and write a variable's bytes in a RANDOM or BINARY file or a special
// handle; sub_get2 and sub_put2 do the same for a variable-length string, with its length before it in a RANDOM file.
// Generated code calls them (their declarations are in qbx.cpp), and libqb.cpp calls sub_get2.

#include "libqb-common.h"

#include "connections.h"
#include "error_handle.h"
#include "gfs.h"
#include "qb_http.h"
#include "qblist.h"
#include "qbs.h"

#include <cstdint>
#include <cstdlib>
#include <cstring>

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int32 = int32_t;
using int64 = int64_t;
using uint8 = uint8_t;
using uint16 = uint16_t;
using uint64 = uint64_t;

// libqb.cpp's view of an array element (common.h), which generated code passes as `element`.
struct byte_element_struct {
    uint64 offset;
    int32 length;
};

void *byte_element(uint64 offset, int32 length, byte_element_struct *info); // libqb.cpp

void sub_get(int32 i, int64 offset, void *element, int32 passed) {
    if (is_error_pending())
        return;
    static byte_element_struct *ele;
    static int32 x, x2;

    if (i < 0) { // special handle?
        stream_struct *st;
        special_handle_struct *sh;

        x = -(i + 1);

        sh = (special_handle_struct *)list_get(special_handles, x);
        if (!sh) {
            error(52);
            return;
        }

        switch (sh->type) {
        case special_handle_type::Stream:
            st = (stream_struct *)sh->index;

            stream_update(st);
            ele = (byte_element_struct *)element;
            if (st->in_size < ele->length) {
                st->eof = 1;
                return;
            }

            st->eof = 0;
            memcpy((void *)(ele->offset), st->in, ele->length);
            x2 = st->in_size - ele->length;
            if (x2)
                memmove(st->in, st->in + ele->length, x2);
            st->in_size -= ele->length;
            break;

        case special_handle_type::Http:
            ele = (byte_element_struct *)element;

            // If there's not enough data in the internal buffer to fill this
            // fixed length request, then report EOF
            if (libqb_http_get_fixed(x, (char *)ele->offset, ele->length) == -1)
                sh->index = 1;
            else
                sh->index = 2; // Force EOF to report we're not at the end

            break;

        default:
            error(52);
            break;
        }

        return;
    } // special handle

    if (gfs_fileno_valid(i) != 1) {
        error(52);
        return;
    } // Bad file name or number
    i = gfs_get_fileno(i); // convert fileno to gfs index
    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(i);
    if (gfs->type > 2) {
        error(54);
        return;
    } // Bad file mode
    if (!gfs->read) {
        error(75);
        return;
    } // Path/file access error

    ele = (byte_element_struct *)element;

    if (gfs->type == 1) { // RANDOM
        if (ele->length > gfs->record_length) {
            error(59);
            return;
        } // Bad record length
        if (passed) {
            offset--;
            if (offset < 0) {
                error(63);
                return;
            } // Bad record number
            offset *= gfs->record_length;
        } else {
            offset = -1;
        }
    } else { // BINARY
        if (passed) {
            offset--;
            if (offset < 0) {
                error(63);
                return;
            } // Bad record number
        } else {
            offset = -1;
        }
    }

    static int32 e;

    e = gfs_read(i, offset, (uint8 *)ele->offset, ele->length);
    if (e) {
        if (e != -10) { // note: on eof, unread buffer area becomes NULL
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

    // seek to beginning of next field
    if (gfs->type == 1) {
        if (e != -10) { // note: seek index not advanced if record did not exist
            if (ele->length < gfs->record_length) {
                if (offset != -1) {
                    e = gfs_setpos(i, offset + gfs->record_length);
                } else {
                    e = gfs_setpos(i, gfs_getpos(i) - ele->length + gfs->record_length);
                }
                if (e) {
                    error(54);
                    return;
                } // assume[-3]: bad file mode
            }
        } // e!=-10
    }

} // get

void sub_get2(int32 i, int64 offset, qbs *str, int32 passed) {
    if (is_error_pending())
        return;
    static int32 x, x2, x3, x4;

    if (i < 0) {          // special handle?
        if (str->fixed) { // following method is only for variable length strings
            static byte_element_struct tbyte_element_struct;
            sub_get(i, offset, byte_element((uint64)str->chr, str->len, &tbyte_element_struct), passed);
            return;
        }
        x = -(i + 1);
        static stream_struct *st;
        static qbs *tqbs;
        static special_handle_struct *sh;
        sh = (special_handle_struct *)list_get(special_handles, x);
        if (!sh) {
            error(52);
            return;
        }

        size_t length = 0;

        switch (sh->type) {
        case special_handle_type::Stream:
            st = (stream_struct *)sh->index;
            stream_update(st);

            tqbs = qbs_new(st->in_size, 1);
            if (st->in_size)
                memcpy(tqbs->chr, st->in, st->in_size);

            st->in_size = 0;
            st->eof = 0;
            qbs_set(str, tqbs);
            break;

        case special_handle_type::Http:
            sh->index = 0; // Reset EOF flag, this allows EOF to be calculated as normal

            libqb_http_get_length(x, &length);

            tqbs = qbs_new(length, 1);
            if (length)
                length = libqb_http_get(x, (char *)tqbs->chr, &length);

            qbs_set(str, tqbs);
            break;

        default:
            error(52);
            break;
        }

        return;
    } // special handle

    if (gfs_fileno_valid(i) != 1) {
        error(52);
        return;
    } // Bad file name or number
    i = gfs_get_fileno(i); // convert fileno to gfs index
    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(i);
    if (gfs->type > 2) {
        error(54);
        return;
    } // Bad file mode
    if (!gfs->read) {
        error(75);
        return;
    } // Path/file access error

    if (gfs->type == 2) { // BINARY (use normal sub_get)
        static byte_element_struct tbyte_element_struct;
        sub_get(gfs->fileno, offset, byte_element((uint64)str->chr, str->len, &tbyte_element_struct), passed);
        return;
    }

    if (gfs->record_length < 2) {
        error(59);
        return;
    } // Bad record length

    if (passed) {
        offset--;
        if (offset < 0) {
            error(63);
            return;
        } // Bad record number
        offset *= gfs->record_length;
    } else {
        offset = -1;
    }

    static int32 e;

    static uint8 *data;
    static uint64 l, bytes;
    data = (uint8 *)malloc(gfs->record_length);
    e = gfs_read(i, offset, data, gfs->record_length); // read the whole record (including header & data)
    if (e) {
        if (e != -10) { // note: on eof, unread buffer area becomes NULL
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

    bytes = gfs_read_bytes(); // note: any unread part of the buffer is set to NULL (by gfs_read) and is treated as valid record data
    if (!bytes) {
        qbs_set(str, qbs_new(0, 1));
        free(data);
        return;
    } // as in QB when 0 bytes read, NULL string returned and (as no bytes read) no seek advancement

    // seek to beginning of next field
    // note: advancement occurs even if e==-10 (eof reached)
    if (bytes < gfs->record_length) {
        if (offset != -1) {
            e = gfs_setpos(i, offset + gfs->record_length);
        } else {
            e = gfs_setpos(i, gfs_getpos(i) - bytes + gfs->record_length);
        }
        if (e) {
            error(54);
            free(data);
            return;
        } // assume[-3]: bad file mode
    }

    x = 2; // offset where string data will be read from
    l = ((uint16 *)data)[0];
    if (l & 32768) {
        if (gfs->record_length < 8) { // record length is too small to read the length!
            // restore seek to original location
            if (offset != -1) {
                e = gfs_setpos(i, offset);
            } else {
                e = gfs_setpos(i, gfs_getpos(i) - gfs->record_length);
            }
            error(59);
            free(data);
            return; // Bad record length
        }
        x = 8;
        l = (l & 0x7FFF) + (((((uint64 *)data)[0]) >> 16) << 15);
    }

    // can record_length cannot fit the required string data?
    // QB64Rust: the room left is after the length's x bytes; QB64pe subtracted x2, which is never set, so it read
    // up to 2 bytes (8 for a long string) past the record.
    if ((gfs->record_length - x) < l) {
        // restore seek to original location
        if (offset != -1) {
            e = gfs_setpos(i, offset);
        } else {
            e = gfs_setpos(i, gfs_getpos(i) - gfs->record_length);
        }
        error(59);
        free(data);
        return; // Bad record length
    }

    qbs_set(str, qbs_new_txt_len((char *)(data + x), l));
    free(data);
}

void sub_put(int32 i, int64 offset, void *element, int32 passed) {
    if (is_error_pending())
        return;
    static byte_element_struct *ele;
    static int32 x, x2;

    if (i < 0) { // special handle?
        x = -(i + 1);
        static special_handle_struct *sh;
        sh = (special_handle_struct *)list_get(special_handles, x);
        if (!sh) {
            error(52);
            return;
        }

        static stream_struct *st;

        switch (sh->type) {
        case special_handle_type::Stream:
            st = (stream_struct *)sh->index;
            ele = (byte_element_struct *)element;
            stream_out(st, (void *)ele->offset, ele->length);
            break;

        default:
            error(52);
            break;
        }

        return;
    } // special handle

    if (gfs_fileno_valid(i) != 1) {
        error(52);
        return;
    } // Bad file name or number
    i = gfs_get_fileno(i); // convert fileno to gfs index
    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(i);
    if (gfs->type > 2) {
        error(54);
        return;
    } // Bad file mode
    if (!gfs->write) {
        error(75);
        return;
    } // Path/file access error

    ele = (byte_element_struct *)element;

    if (gfs->type == 1) { // RANDOM
        if (ele->length > gfs->record_length) {
            error(59);
            return;
        } // Bad record length
        if (passed) {
            offset--;
            if (offset < 0) {
                error(63);
                return;
            } // Bad record number
            offset *= gfs->record_length;
        } else {
            offset = -1;
        }
    } else { // BINARY
        if (passed) {
            offset--;
            if (offset < 0) {
                error(63);
                return;
            } // Bad record number
        } else {
            offset = -1;
        }
    }

    static int32 e;

    e = gfs_write(i, offset, (uint8 *)ele->offset, ele->length);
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

    // seek to beginning of next field
    if (gfs->type == 1) {
        if (ele->length < gfs->record_length) {
            if (offset != -1) {
                e = gfs_setpos(i, offset + gfs->record_length);
            } else {
                e = gfs_setpos(i, gfs_getpos(i) - ele->length + gfs->record_length);
            }
            if (e)
                error(54);
            return; // assume[-3]: bad file mode
        }
    }
}

// put2 adds a 2-4 byte length descriptor to the data
//(used to PUT variable length strings in RANDOM mode)
void sub_put2(int32 i, int64 offset, void *element, int32 passed) {
    if (is_error_pending())
        return;
    static byte_element_struct *ele;
    static int32 x;
    static uint8 *data;

    if (i < 0) {                             // special handle?
        sub_put(i, offset, element, passed); //(use standard put call)
        return;
    }

    if (gfs_fileno_valid(i) != 1) {
        error(52);
        return;
    } // Bad file name or number
    i = gfs_get_fileno(i); // convert fileno to gfs index
    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(i);
    if (gfs->type > 2) {
        error(54);
        return;
    } // Bad file mode
    if (!gfs->write) {
        error(75);
        return;
    } // Path/file access error

    if (gfs->type == 2) { // BINARY (use normal sub_put)
        sub_put(gfs->fileno, offset, element, passed);
        return;
    }

    // RANDOM
    static uint64 l;
    static int64 lmask;
    lmask = -1;
    lmask >>= 16;
    ele = (byte_element_struct *)element;
    l = ele->length; // note: ele->length is currently 32-bit, but sub_put2 is 64-bit compliant
    //{15}{1}[{48}]
    if (l > 32767) {
        data = (uint8 *)malloc(l + 8);
        memcpy(&data[8], (void *)(ele->offset), l);
        ((uint64 *)data)[0] = 0;
        ((uint16 *)data)[0] = (l & 32767) + 32768;
        l = ((l >> 15) & lmask);
        ((uint64 *)(data + 2))[0] |= l;
        ele->length += 8;
    } else {
        data = (uint8 *)malloc(l + 2);
        memcpy(&data[2], (void *)(ele->offset), l);
        ((uint16 *)data)[0] = l;
        ele->length += 2;
    }
    ele->offset = (uint64)&data[0];
    sub_put(gfs->fileno, offset, element, passed);
    free(data);

} // put2
