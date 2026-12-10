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
    if ((gfs->record_length - x2) < l) {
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

void sub_graphics_get(float x1f, float y1f, float x2f, float y2f, void *element, uint32 mask, int32 passed) {
    //"[{STEP}](?,?)-[{STEP}](?,?),?[,?]"
    //   &1            &2            &4
    if (is_error_pending())
        return;

    static int32 x1, y1, x2, y2, z, w, h, bits, x, y, bytes, sx, sy, x3, y3, z2;
    static uint32 col, off, col1, col2, col3, col4, byte;

    if (read_page->text) {
        error(5);
        return;
    }

    // change coordinates according to step
    if (passed & 1) {
        x1f = read_page->x + x1f;
        y1f = read_page->y + y1f;
    }
    read_page->x = x1f;
    read_page->y = y1f;
    if (passed & 2) {
        x2f = read_page->x + x2f;
        y2f = read_page->y + y2f;
    }
    read_page->x = x2f;
    read_page->y = y2f;

    // resolve coordinates
    if (read_page->clipping_or_scaling) {
        if (read_page->clipping_or_scaling == 2) {
            x1 = qbr_float_to_long(x1f * read_page->scaling_x + read_page->scaling_offset_x) + read_page->view_offset_x;
            y1 = qbr_float_to_long(y1f * read_page->scaling_y + read_page->scaling_offset_y) + read_page->view_offset_y;
            x2 = qbr_float_to_long(x2f * read_page->scaling_x + read_page->scaling_offset_x) + read_page->view_offset_x;
            y2 = qbr_float_to_long(y2f * read_page->scaling_y + read_page->scaling_offset_y) + read_page->view_offset_y;
        } else {
            x1 = qbr_float_to_long(x1f) + read_page->view_offset_x;
            y1 = qbr_float_to_long(y1f) + read_page->view_offset_y;
            x2 = qbr_float_to_long(x2f) + read_page->view_offset_x;
            y2 = qbr_float_to_long(y2f) + read_page->view_offset_y;
        }
    } else {
        x1 = qbr_float_to_long(x1f);
        y1 = qbr_float_to_long(y1f);
        x2 = qbr_float_to_long(x2f);
        y2 = qbr_float_to_long(y2f);
    }

    // swap coordinates if reversed
    if (x2 < x1) {
        z = x1;
        x1 = x2;
        x2 = z;
    }
    if (y2 < y1) {
        z = y1;
        y1 = y2;
        y2 = z;
    }

    sx = read_page->width;
    sy = read_page->height;

    // boundary checking (if no mask colour was passed)
    if (!(passed & 4)) {
        if ((x1 < 0) || (y1 < 0) || (x2 >= sx) || (y2 >= sy)) {
            error(5);
            return;
        }
    }

    static byte_element_struct *ele;
    ele = (byte_element_struct *)element;
    static uint16 *dimensions;
    dimensions = (uint16 *)(ele->offset);
    static uint8 *cp, *cp1, *cp2, *cp3, *cp4;
    cp = (uint8 *)(ele->offset + 4);
    static uint32 *lp;
    lp = (uint32 *)(ele->offset + 4);

    w = x2 - x1 + 1;
    h = y2 - y1 + 1;
    bits = read_page->bits_per_pixel;

    if (bits == 1) {
        mask &= 1;
        z = (w + 7) >> 3;
        bytes = z * h + 4;
        if (bytes > ele->length) {
            error(5);
            return;
        }
        dimensions[0] = w;
        dimensions[1] = h;
        for (y = y1; y <= y2; y++) {
            z2 = 128;
            col2 = 0;
            off = y * sx + x1;
            for (x = x1; x <= x2; x++) {
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy))
                    col = read_page->offset[off];
                else
                    col = mask;
                if (col)
                    col2 |= z2;
                z2 >>= 1;
                if (!z2) {
                    z2 = 128;
                    *cp++ = col2;
                    col2 = 0;
                }
                off++;
            }
            if (z2 != 128)
                *cp++ = col2;
        }
        return;
    } // 1

    if (bits == 2) {
        mask &= 3;
        z = (w + 7) >> 3;
        bytes = z * h + 4;
        if (bytes > ele->length) {
            error(5);
            return;
        }
        dimensions[0] = w * 2;
        dimensions[1] = h;
        for (y = y1; y <= y2; y++) {
            byte = 0;
            x3 = 0;
            off = y * sx + x1;
            for (x = x1; x <= x2; x++) {
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy))
                    col = read_page->offset[off];
                else
                    col = mask;
                byte <<= 2;
                byte |= col;
                if ((x3 & 3) == 3) {
                    *cp++ = byte;
                    byte = 0;
                }
                x3++;
                off++;
            }
            if (x3 & 3)
                *cp++ = col2;
        }
        return;
    } // 2

    if (bits == 4) {
        mask &= 15;
        z = (w + 7) >> 3;
        bytes = z * 4 * h + 4;
        if (bytes > ele->length) {
            error(5);
            return;
        }
        dimensions[0] = w;
        dimensions[1] = h;
        y3 = 0;
        for (y = y1; y <= y2; y++) {
            z2 = 128;
            off = y * sx + x1;
            cp1 = cp + y3 * z * 4;
            cp2 = cp + y3 * z * 4 + z;
            cp3 = cp + y3 * z * 4 + z * 2;
            cp4 = cp + y3 * z * 4 + z * 3;
            col1 = 0;
            col2 = 0;
            col3 = 0;
            col4 = 0;
            for (x = x1; x <= x2; x++) {
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy))
                    col = read_page->offset[off];
                else
                    col = mask;
                if (col & 1)
                    col1 |= z2;
                if (col & 2)
                    col2 |= z2;
                if (col & 4)
                    col3 |= z2;
                if (col & 8)
                    col4 |= z2;
                z2 >>= 1;
                if (!z2) {
                    z2 = 128;
                    *cp1++ = col1;
                    *cp2++ = col2;
                    *cp3++ = col3;
                    *cp4++ = col4;
                    col1 = 0;
                    col2 = 0;
                    col3 = 0;
                    col4 = 0;
                }
                off++;
            }
            if (z2 != 128) {
                *cp1 = col1;
                *cp2 = col2;
                *cp3 = col3;
                *cp4 = col4;
            }
            y3++;
        }
        return;
    } // 4

    if (bits == 8) {
        mask &= 255;
        bytes = w * h + 4;
        if (bytes > ele->length) {
            error(5);
            return;
        }
        dimensions[0] = w * 8;
        dimensions[1] = h;
        for (y = y1; y <= y2; y++) {
            off = y * sx + x1;
            for (x = x1; x <= x2; x++) {
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy))
                    col = read_page->offset[off];
                else
                    col = mask;
                *cp++ = col;
                off++;
            }
        }
        return;
    } // 8

    if (bits == 32) {
        bytes = w * h * 4 + 4;
        if (bytes > ele->length) {
            error(5);
            return;
        }
        dimensions[0] = w;
        dimensions[1] = h; // note: width is left unmultiplied
        for (y = y1; y <= y2; y++) {
            off = y * sx + x1;
            for (x = x1; x <= x2; x++) {
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy))
                    col = read_page->offset32[off];
                else
                    col = mask;
                *lp++ = col;
                off++;
            }
        }
        return;
    } // 32

} // sub_graphics_get

void sub_graphics_put(float x1f, float y1f, void *element, int32 option, uint32 mask, int32 passed) {
    //"[{STEP}](?,?),?[,[{_CLIP}][{PSET|PRESET|AND|OR|XOR}][,?]]"
    // step->passed&1
    // clip->passed&2
    // mask->passed&4

    if (is_error_pending())
        return;

    static int32 step, clip;
    step = 0;
    clip = 0;
    if (passed & 1) {
        step = 1;
        passed -= 1;
    }
    if (passed & 2) {
        clip = 1;
        passed -= 2;
    }

    static int32 x1, y1, x2, y2, z, w, h, bits, x, y, bytes, sx, sy, x3, y3, z2;
    static uint32 col, off, col1, col2, col3, col4, byte, pixelmask;

    if (write_page->text) {
        error(5);
        return;
    }

    // change coordinates according to step
    if (step) {
        x1f += write_page->x;
        y1f += write_page->y;
        write_page->x = x1f;
        write_page->y = y1f;
    }

    // resolve coordinates
    if (write_page->clipping_or_scaling) {
        if (write_page->clipping_or_scaling == 2) {
            x1 = qbr_float_to_long(x1f * write_page->scaling_x + write_page->scaling_offset_x) + write_page->view_offset_x;
            y1 = qbr_float_to_long(y1f * write_page->scaling_y + write_page->scaling_offset_y) + write_page->view_offset_y;
        } else {
            x1 = qbr_float_to_long(x1f) + write_page->view_offset_x;
            y1 = qbr_float_to_long(y1f) + write_page->view_offset_y;
        }
    } else {
        x1 = qbr_float_to_long(x1f);
        y1 = qbr_float_to_long(y1f);
    }

    sx = write_page->width;
    sy = write_page->height;
    bits = write_page->bits_per_pixel;

    static byte_element_struct *ele;
    ele = (byte_element_struct *)element;
    static uint16 *dimensions;
    dimensions = (uint16 *)(ele->offset);
    static uint8 *cp, *cp1, *cp2, *cp3, *cp4;
    cp = (uint8 *)(ele->offset + 4);
    static uint32 *lp;
    lp = (uint32 *)(ele->offset + 4);

    static uint8 *offp;
    static uint32 *off32p;

    if (4 > ele->length) {
        error(5);
        return;
    }

    // get dimensions
    w = dimensions[0];
    h = dimensions[1];
    z = w; //(used below)
    if (bits == 2) {
        if (w & 1) {
            error(5);
            return;
        } else
            w >>= 1;
    }
    if (bits == 8) {
        if (w & 7) {
            error(5);
            return;
        } else
            w >>= 3;
    }
    x2 = x1 + w - 1;
    y2 = y1 + h - 1;

    // boundary checking (if CLIP option was not used)
    if (!clip) {
        if ((x1 < 0) || (y1 < 0) || (x2 >= sx) || (y2 >= sy)) {
            error(5);
            return;
        }
    }

    // array size check (avoid reading unallocated memory)
    if (bits == 32)
        z *= 32;
    z = (z + 7) >> 3; // bits per row->bytes per row
    bytes = h * z;
    if (bits == 4)
        bytes *= 4;
    if ((bytes + 4) > ele->length) {
        error(5);
        return;
    }

    pixelmask = write_page->mask;

    if (bits == 1) {
        mask &= 1;
        y3 = 0;
        for (y = y1; y <= y2; y++) {
            offp = (uint8 *)write_page->offset + (y * sx + x1);
            x3 = 0;
            for (x = x1; x <= x2; x++) {
                if (!(x3--)) {
                    x3 = 7;
                    col2 = *cp++;
                }
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy)) {
                    col = (col2 >> x3) & 1;
                    if ((!passed) || (col != mask)) {
                        switch (option) {
                        case 0:
                            *offp ^= col;
                            break;
                        case 1:
                            *offp = col;
                            break;
                        case 2:
                            *offp = (~col) & pixelmask;
                            break;
                        case 3:
                            *offp &= col;
                            break;
                        case 4:
                            *offp |= col;
                            break;
                        case 5:
                            *offp ^= col;
                            break;
                        }
                    } // mask
                } // bounds
                offp++;
            }
            y3++;
        }
        return;
    } // 1

    if (bits == 2) {
        mask &= 3;
        y3 = 0;
        for (y = y1; y <= y2; y++) {
            offp = (uint8 *)write_page->offset + (y * sx + x1);
            x3 = 0;
            for (x = x1; x <= x2; x++) {
                if (!(x3--)) {
                    x3 = 3;
                    col2 = *cp++;
                }
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy)) {
                    col = (col2 >> (x3 << 1)) & 3;
                    if ((!passed) || (col != mask)) {
                        switch (option) {
                        case 0:
                            *offp ^= col;
                            break;
                        case 1:
                            *offp = col;
                            break;
                        case 2:
                            *offp = (~col) & pixelmask;
                            break;
                        case 3:
                            *offp &= col;
                            break;
                        case 4:
                            *offp |= col;
                            break;
                        case 5:
                            *offp ^= col;
                            break;
                        }
                    } // mask
                } // bounds
                offp++;
            }
            y3++;
        }
        return;
    } // 2

    if (bits == 4) {
        mask &= 15;
        y3 = 0;
        for (y = y1; y <= y2; y++) {
            offp = (uint8 *)write_page->offset + (y * sx + x1);
            cp1 = cp + y3 * z * 4;
            cp2 = cp + y3 * z * 4 + z;
            cp3 = cp + y3 * z * 4 + z * 2;

            cp4 = cp + y3 * z * 4 + z * 3;
            x3 = 0;
            for (x = x1; x <= x2; x++) {
                if (!(x3--)) {
                    x3 = 7;
                    col1 = *cp1++;
                    col2 = (*cp2++) << 1;
                    col3 = (*cp3++) << 2;
                    col4 = (*cp4++) << 3;
                }
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy)) {
                    col = ((col1 >> x3) & 1) | ((col2 >> x3) & 2) | ((col3 >> x3) & 4) | ((col4 >> x3) & 8);
                    if ((!passed) || (col != mask)) {
                        switch (option) {
                        case 0:
                            *offp ^= col;
                            break;
                        case 1:
                            *offp = col;
                            break;
                        case 2:
                            *offp = (~col) & pixelmask;
                            break;
                        case 3:
                            *offp &= col;
                            break;
                        case 4:
                            *offp |= col;
                            break;
                        case 5:
                            *offp ^= col;
                            break;
                        }
                    } // mask
                } // bounds
                offp++;
            }
            y3++;
        }
        return;
    } // 4

    if (bits == 8) {
        mask &= 255;
        for (y = y1; y <= y2; y++) {
            offp = (uint8 *)write_page->offset + (y * sx + x1);
            for (x = x1; x <= x2; x++) {
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy)) {
                    col = *cp;
                    if ((!passed) || (col != mask)) {
                        switch (option) {
                        case 0:
                            *offp ^= col;
                            break;
                        case 1:
                            *offp = col;
                            break;
                        case 2:
                            *offp = (~col) & pixelmask;
                            break;
                        case 3:
                            *offp &= col;
                            break;
                        case 4:
                            *offp |= col;
                            break;
                        case 5:
                            *offp ^= col;
                            break;
                        }
                    } // mask
                } // bounds
                offp++;
                cp++;
            }
        }
        return;
    } // 8

    if (bits == 32) {
        for (y = y1; y <= y2; y++) {
            off32p = (uint32 *)write_page->offset32 + (y * sx + x1);
            for (x = x1; x <= x2; x++) {
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy)) {
                    col = *lp;
                    if ((!passed) || (col != mask)) {
                        switch (option) {
                        case 0:
                            *off32p ^= col;
                            break;
                        case 1:
                            *off32p = col;
                            break;
                        case 2:
                            *off32p = (~col) & pixelmask;
                            break;
                        case 3:
                            *off32p &= col;
                            break;
                        case 4:
                            *off32p |= col;
                            break;
                        case 5:
                            *off32p ^= col;
                            break;
                        }
                    } // mask
                } // bounds
                off32p++;
                lp++;
            }
        }
        return;
    } // 32

}
