// QB64Rust's own file, not QB64pe's. See qb64rust-error-message.h.
#include "libqb-common.h"

#include <cstdlib>
#include <cstring>

#include "error_handle.h"
#include "qb64rust-error-message.h"
#include "qb64rust-utf8.h"
#include "qbs.h"

// A buffer of its own, not a string of the program: the report of an error must not allocate.
static const int32_t MESSAGE_MAX = 1024;
static char message_text[MESSAGE_MAX + 1];
static int32_t message_length;
static uint32_t message_error; // the error's number, 0 when it has no message

int32_t qb64rust_errors_end = 0;

// A message kept: its length, then its bytes.
struct kept_message {
    int32_t length;
    char text[MESSAGE_MAX];
};

// The length of the first limit bytes of the len bytes at s, less the start of a character that goes on after them.
static int32_t whole_characters(const uint8_t *s, int32_t len, int32_t limit) {
    int32_t i = 0;
    while (i < limit) {
        int32_t step;
        qb64rust_utf8_next(s, len, i, &step);
        if (i + step > limit)
            break;
        i += step;
    }
    return i;
}

void qb64rust_error(int32_t error_number, qbs *message) {
    // The first error of a statement stays, with its own message.
    if (is_error_pending())
        return;
    int32_t length = message->len;
    if (length > MESSAGE_MAX)
        length = qb64rust_strings_utf8 ? whole_characters(message->chr, message->len, MESSAGE_MAX) : MESSAGE_MAX;
    error(error_number);
    // As raised: error() gives 5 for a number of 0 or less.
    message_error = new_error;
    memcpy(message_text, message->chr, length);
    message_text[length] = 0;
    message_length = length;
}

void qb64rust_error_message_clear() {
    message_error = 0;
}

const char *qb64rust_error_message(uint32_t error_number, int32_t *length) {
    if (!message_error || message_error != error_number)
        return NULL;
    *length = message_length;
    return message_text;
}

void *qb64rust_error_message_keep(uint32_t error_number) {
    int32_t length;
    const char *text = qb64rust_error_message(error_number, &length);
    kept_message *kept = text ? (kept_message *)malloc(sizeof(kept_message)) : NULL;
    if (kept) {
        kept->length = length;
        memcpy(kept->text, text, length);
    }
    return kept;
}

void qb64rust_error_message_restore(uint32_t error_number, void *kept) {
    qb64rust_error_message_clear();
    if (!kept)
        return;
    const kept_message *message = (const kept_message *)kept;
    message_error = error_number;
    message_length = message->length;
    memcpy(message_text, message->text, message_length);
    message_text[message_length] = 0;
    free(kept);
}
