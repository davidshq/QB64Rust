// QB64Rust's own file, not QB64pe's.
// The message a program gives an error of its own: ERROR n, message$ (OpenSpec change try-catch, design D8), and how a
// program of the edition next ends at an error that nothing takes (OpenSpec change try-finally, design D4 and D7).
// Defined in src/qb64rust-error-message.cpp.
#pragma once

#include <cstdint>

struct qbs;

// Raises error error_number with the text of message, unless an error is pending already: ERROR n, message$. A text
// of more than 1,024 bytes is cut, in a UTF-8 program after a whole character.
void qb64rust_error(int32_t error_number, qbs *message);

// Forgets the message: error() calls it for each error it raises.
void qb64rust_error_message_clear();

// The message error error_number was raised with, ended by a 0, and its length in *length; NULL when the last error
// raised had none or another number.
const char *qb64rust_error_message(uint32_t error_number, int32_t *length);

// A copy of the message error error_number was raised with, for the time a FINALLY part runs, in which other errors may be
// raised; NULL when it has none. The caller puts it back, or frees it with free().
void *qb64rust_error_message_keep(uint32_t error_number);

// Puts a message kept back as the one of error error_number, and frees it. With NULL the error has none.
void qb64rust_error_message_restore(uint32_t error_number, void *kept);

// 1 in a program of the edition next, which sets it before QBMAIN starts: an error that nothing takes is reported with
// its number and ends the program, without the question whether to go on.
extern int32_t qb64rust_errors_end;
