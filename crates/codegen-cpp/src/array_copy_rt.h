// The copy of a whole array made for a call (OpenSpec change next-evaluation-order, design D3): in the edition `next`,
// an array passed as a copy before an argument that calls a procedure, which may change the array. Written only into a
// program that has such a call. The copy is read by the called procedure's first statements, and freed after the call.

// A descriptor of `dims` dimensions with a block of its own, holding the elements of `from`, `size` bytes each. `fill`
// makes and copies the elements: it is given the new block, the old one and their number. An array without storage
// gives a descriptor without storage.
template <class Fill> static ptrszint *qbr_array_copy(const ptrszint *from, int32 dims, size_t size, Fill fill) {
    ptrszint *to = (ptrszint *)calloc(4 * dims + 5, sizeof(ptrszint));
    if (!to) {
        error(257);
        return NULL;
    }
    to[0] = (ptrszint)nothingvalue;
    if (!(from[2] & 1) || !from[0] || from[0] == (ptrszint)nothingvalue)
        return to;
    size_t count = 1;
    for (int32 i = 1; i <= dims; i++) {
        to[4 * i] = from[4 * i];
        to[4 * i + 1] = from[4 * i + 1];
        to[4 * i + 2] = from[4 * i + 2];
        count *= (size_t)from[4 * i + 1];
    }
    char *block = (char *)calloc(count ? count : 1, size);
    if (!block) {
        error(257);
        return to;
    }
    fill(block, (char *)from[0], (ptrszint)count);
    to[0] = (ptrszint)block;
    // Allocated, and static as the descriptor of a member array that is passed: nothing gives it another block.
    to[2] = 1 + 2;
    return to;
}

// Frees the copy `at`. `drop` frees what its elements hold: it is given the block and their number.
template <class Drop> static void qbr_array_copy_free(ptrszint *at, int32 dims, Drop drop) {
    if (at[2] & 1) {
        size_t count = 1;
        for (int32 i = 1; i <= dims; i++)
            count *= (size_t)at[4 * i + 1];
        drop((char *)at[0], (ptrszint)count);
        free((void *)at[0]);
    }
    free(at);
}
