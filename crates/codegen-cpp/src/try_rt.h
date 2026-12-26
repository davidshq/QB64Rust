// TRY blocks (OpenSpec change try-catch, design D2 to D5), written into a program that has one. An error rises by
// staying pending: the test at the end of each statement of a TRY part jumps to its CATCH part, and the test at the end
// of a procedure's other statements leaves the procedure while a caller runs a TRY part.

// Whether a TRY part is being run, in this procedure or in a caller. SUB _GL runs on a thread of its own and may call
// the program's procedures, so each thread has one.
static thread_local uint8 qbr_try_open = 0;

// Whether the line of the pending error is noted: the first test an error meets stands at the line that raised it.
static uint8 qbr_try_lined = 0;

// Whether an error is pending that a TRY block takes: every one but 300 to 315, the memory errors and a failed _ASSERT,
// which end the program past a handler of ON ERROR too (fix_error). The other fatal errors never become pending.
static inline bool qbr_try_takes() {
    uint32 n = new_error;
    return n && (n < 300 || n > 315);
}

static inline void qbr_try_line(uint32 line, uint32 include_line = 0, const char *file = NULL) {
    if (!qbr_try_lined) {
        qbr_try_lined = 1;
        error_set_line(line, include_line, file);
        error_set_erl();
    }
}

// The TRY blocks of one run of a body, whose CATCH parts stand at most N deep in each other. However the run ends, the
// caller finds its own state again.
template <int N> struct qbr_try_frame {
    uint8 before = qbr_try_open; // the caller's
    uint8 outer;                 // whether a TRY part is open around the whole body
    uint32 at = 0;               // how many CATCH parts the body is in
    uint32 kept[N + 1];          // ERR before each of them

    explicit qbr_try_frame(uint8 around) : outer(around) {
        qbr_try_open = around;
    }
    ~qbr_try_frame() {
        state(0, 0);
        qbr_try_open = before;
    }
    qbr_try_frame(const qbr_try_frame &) = delete;
    qbr_try_frame &operator=(const qbr_try_frame &) = delete;

    // The body goes on inside `level` CATCH parts, and in a TRY part of its own or not.
    void state(uint32 level, uint8 open) {
        if (at > level) {
            error_err = kept[level];
            at = level;
        }
        qbr_try_open = open ? 1 : outer;
    }

    // The CATCH part `level` starts: the pending error becomes ERR.
    void take(uint32 level, uint8 open) {
        state(level - 1, open);
        kept[level - 1] = error_err;
        at = level;
        error_err = new_error;
        new_error = 0;
        qbr_try_lined = 0;
    }
};
