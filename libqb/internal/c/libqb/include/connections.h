// The special handles (a program's negative handles), their streams and the network connections behind them:
// what libqb.cpp shares with the network code (libqb/src/network.cpp).

#pragma once

#include "qblist.h"

#include <cstdint>

enum class special_handle_type {
    Invalid,
    Stream,
    Host,
    Http,
};

// Special Handle system
//---------------------
// Purpose: Manage handles to custom QB64 interfaces alongside the standard QB file handle indexing
// Method:  Uses negative values for custom interface handles
struct special_handle_struct {
    special_handle_type type;
    // an index or pointer to the type's object
    //
    // Http streams use this as an EOF flag
    intptr_t index;
};

extern list *special_handles;

enum class stream_type {
    Tcp,
};

// Stream system
//-------------
// Purpose: Unify access to the input and/or output of streamed data
struct stream_struct {
    uint8_t *in;
    intptr_t in_size;  // current size in bytes
    intptr_t in_limit; // size before reallocation of buffer is required
    int8_t eof;        // user attempted to read past end of stream
    // Note: 'out' is unrequired because data can be sent directly to the interface
    //-----------------------------------------
    stream_type type;

    intptr_t index; // an index or pointer to the type's object
};

extern list *stream_handles;

void stream_free(stream_struct *st);

void stream_update(stream_struct *stream);
void stream_out(stream_struct *st, void *offset, intptr_t bytes);

struct connection_struct {
    int8_t in_use;   // 0=not being used, 1=in use
    int8_t protocol; // 1=TCP/IP
    int8_t type;     // 1=client, 2=host(listening), 3=host's connection from a client
    intptr_t stream;
    intptr_t handle;
    void *connection;
    //---------------------------------
    int32_t port;
};

extern list *connection_handles;

void connection_close(intptr_t i);
