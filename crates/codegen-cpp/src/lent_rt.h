// The arrays that have an element, or a member of one, passed BYREF to a call that has not ended (OpenSpec change
// next-declarations, design D6). Written into a program of the edition next that has such a call on an array that may
// be resized: a resizable one, or an array parameter.
// A REDIM, an ERASE and a ToArray of an array in the list raise error 10 and leave it as it is: the procedure still holds
// the element's address. A call returns to its caller also when an error leaves it, so its caller ends the loan. One
// list per thread: libqb runs _GL on a thread of its own.
static thread_local ptrszint **qbr_lent_list = NULL;
static thread_local size_t qbr_lent_count = 0;
static thread_local size_t qbr_lent_room = 0;

// An element of the array whose descriptor is `array` is passed.
static void qbr_lend(ptrszint *array) {
    if (qbr_lent_count == qbr_lent_room) {
        qbr_lent_room = qbr_lent_room ? qbr_lent_room * 2 : 64;
        qbr_lent_list = (ptrszint **)realloc(qbr_lent_list, qbr_lent_room * sizeof(ptrszint *));
        if (!qbr_lent_list)
            error(257);
    }
    qbr_lent_list[qbr_lent_count++] = array;
}

// The call that the last `count` loans were made for has ended.
static void qbr_lent_end(size_t count) { qbr_lent_count -= count; }

// Whether the array whose descriptor is `array` has an element passed; it then raises error 10.
static int32 qbr_lent(ptrszint *array) {
    for (size_t i = qbr_lent_count; i--;)
        if (qbr_lent_list[i] == array) {
            error(10);
            return 1;
        }
    return 0;
}
