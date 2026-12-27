// COMMON and CHAIN, written into a program that has a COMMON statement (chain.rs). A program that chains to another
// one writes its COMMON values to the file sub_chain opens (qbx.cpp), and the other reads them in chain_input. The
// bytes are those QB64pe writes (qb64pe.bas 9429 to 9520 and 13146 to 13446), so a program built by either compiler
// may chain to one built by the other. Each value starts with a command:
//   1  a variable: its size in bits (int64), its bytes
//   2  an array, followed by 3 or 4 when it has elements:
//   3  the size of an element in bits (int64), the number of dimensions (int32), the bounds of each (two int64), the
//      bytes of the elements
//   4  strings: the number of dimensions, the bounds of each, then each string's size in bits (int64) and its bytes
//   0  the end, written by sub_chain

static byte_element_struct qbr_chain_element;

// The bytes in blocks an int32 can count, as libqb's PUT and GET take their size.
static void qbr_chain_move(int32 file, void *data, int64 bytes, bool save) {
    for (int64 at = 0; at < bytes;) {
        int32 n = (int32)(bytes - at < 0x40000000 ? bytes - at : 0x40000000);
        void *element = byte_element((uint64)((uint8 *)data + at), n, &qbr_chain_element);
        if (save)
            sub_put(file, 0, element, 0);
        else
            sub_get(file, 0, element, 0);
        at += n;
    }
}

static void qbr_chain_put(int32 file, void *data, int64 bytes) { qbr_chain_move(file, data, bytes, true); }
static void qbr_chain_get(int32 file, void *data, int64 bytes) { qbr_chain_move(file, data, bytes, false); }

static void qbr_chain_put32(int32 file, int32 value) { qbr_chain_put(file, &value, 4); }
static void qbr_chain_put64(int32 file, int64 value) { qbr_chain_put(file, &value, 8); }

static int32 qbr_chain_get32(int32 file) {
    int32 value = 0;
    qbr_chain_get(file, &value, 4);
    return value;
}

static int64 qbr_chain_get64(int32 file) {
    int64 value = 0;
    qbr_chain_get(file, &value, 8);
    return value;
}

static void qbr_chain_put_string(int32 file, qbs *s) {
    qbr_chain_put64(file, (int64)s->len * 8);
    qbr_chain_put(file, s->chr, s->len);
}

static void qbr_chain_get_string(int32 file, qbs *s) {
    int64 bytes = qbr_chain_get64(file) >> 3;
    qbs_set(s, qbs_new((int32)bytes, 1));
    qbr_chain_get(file, s->chr, bytes);
}

// An array that this program lists in COMMON and never gives bounds: what it received is kept as it was written, and
// handed on to the next program.
struct qbr_chain_kept {
    uint8 *data;
    int64 size;
};

// Reads bytes into the kept ones, and gives where they lie.
static uint8 *qbr_chain_keep(int32 file, qbr_chain_kept *kept, int64 bytes) {
    kept->data = (uint8 *)realloc(kept->data, (size_t)(kept->size + bytes));
    if (!kept->data)
        error(257);
    uint8 *at = kept->data + kept->size;
    kept->size += bytes;
    qbr_chain_get(file, at, bytes);
    return at;
}

// The array after its command 2, of which `command` is the next one; gives the command after it.
static int32 qbr_chain_keep_array(int32 file, qbr_chain_kept *kept, int32 command) {
    if (command != 3 && command != 4)
        return command;
    kept->data = (uint8 *)realloc(kept->data, (size_t)(kept->size + 4));
    if (!kept->data)
        error(257);
    memcpy(kept->data + kept->size, &command, 4);
    kept->size += 4;
    int64 count = 1, value, upper;
    int32 dims;
    if (command == 3) {
        memcpy(&value, qbr_chain_keep(file, kept, 8), 8);
        count = value >> 3;
    }
    memcpy(&dims, qbr_chain_keep(file, kept, 4), 4);
    while (dims-- > 0) {
        memcpy(&value, qbr_chain_keep(file, kept, 8), 8);
        memcpy(&upper, qbr_chain_keep(file, kept, 8), 8);
        count *= upper - value + 1;
    }
    if (command == 3) {
        qbr_chain_keep(file, kept, count);
    } else {
        while (count-- > 0) {
            memcpy(&value, qbr_chain_keep(file, kept, 8), 8);
            qbr_chain_keep(file, kept, value >> 3);
        }
    }
    return qbr_chain_get32(file);
}
