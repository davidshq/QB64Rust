// FINALLY parts (OpenSpec change try-finally, design D2 to D4), written after try_rt.h into a program that has one. A way
// out of a block with such a part notes its number in the frame and jumps to the part, and a switch at the part's end
// goes on from there. An error on its way out waits in the frame while the part runs.
//
// qbr_try_open has a third value in such a program: 2, only FINALLY parts wait for an error, which is reported after the
// last of them. It is set in the edition next only, and 1, a TRY part whose block has a CATCH, is kept over it.

// What a FINALLY part goes on with: an error, or the way out of the block by its number.
struct qbr_try_wait {
    uint32 way = 0;
    uint32 number = 0; // the error, 0 for none; then its line as error_set_line has it, its ERL and its message
    uint32 line = 0;
    uint32 include_line = 0;
    const char *file = NULL;
    double erl = 0;
    void *message = NULL;

    void drop() {
        free(message);
        message = NULL;
        number = 0;
    }
};

// The state of a body whose blocks with a FINALLY part stand at most F deep in each other.
template <int N, int F> struct qbr_finally_frame : qbr_try_frame<N> {
    qbr_try_wait waits[F];

    explicit qbr_finally_frame(uint8 around) : qbr_try_frame<N>(around) {
    }
    // An error that waited is dropped when the part does not end.
    ~qbr_finally_frame() {
        for (int i = 0; i < F; i++)
            waits[i].drop();
    }

    // The body goes on in a part whose block has a FINALLY part, or in one that stands in such a part.
    void watch() {
        if (!qbr_try_open)
            qbr_try_open = 2;
    }

    // A way out of the block, before the jump to its FINALLY part.
    void leave(uint32 slot, uint32 way) {
        waits[slot].drop();
        waits[slot].way = way;
    }

    // The start of the part. An error that is pending here came from one of the block's tests, which noted its line.
    void start(uint32 slot) {
        if (!is_error_pending())
            return;
        qbr_try_wait &w = waits[slot];
        w.drop();
        w.number = new_error;
        w.line = func__errorline();
        w.include_line = func__inclerrorline();
        w.file = error_included_file();
        w.erl = get_error_erl();
        w.message = qb64rust_error_message_keep(w.number);
        new_error = 0;
        qbr_try_lined = 0;
    }

    // The end of the part: the error that waited is pending again, as it was. Whether there is one.
    bool raise(uint32 slot) {
        qbr_try_wait &w = waits[slot];
        if (!w.number)
            return false;
        double last = last_line;
        last_line = w.erl;
        error_set_erl();
        last_line = last;
        error_set_line(w.line, w.include_line, w.file);
        qb64rust_error_message_restore(w.number, w.message);
        w.message = NULL;
        new_error = w.number;
        w.number = 0;
        qbevent = 1;
        qbr_try_lined = 1;
        return true;
    }
};

// In a call-trace build, the call stack where the error was raised: the procedures are left when it is reported.
static const char *qbr_finally_stack = NULL;

static const char *qbr_finally_hook(uint32_t line, uint32_t include_line, const char *file) {
    return qbr_finally_stack;
}

// The report of an error that has passed the last FINALLY part. It ends the program.
static inline void qbr_finally_report() {
    if (qbr_finally_stack)
        libqb_error_call_stack = qbr_finally_hook;
    fix_error();
}
