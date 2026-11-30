// The lookups in an enum's members (OpenSpec change extensions-switch-enum, design D8), over the tables the code
// generator writes for each enum a program looks up: qbr_enum_v<id> (the values, in the block's order),
// qbr_enum_s<id> (the names, as the block spells them), qbr_enum_n<id> (how many) and qbr_enum_t<id> (the
// enum's name). A lookup that fails raises error 5 as a built-in of libqb does (func_chr): it calls error(5) and
// gives 0, the value of the member every enum has, or an empty string, and the statement runs on.

static int32 qbr_enum_from_i64(const int32 *v, int32 n, int64 x) {
    for (int32 i = 0; i < n; i++)
        if ((int64)v[i] == x)
            return v[i];
    error(5);
    return 0;
}

static int32 qbr_enum_from_u64(const int32 *v, int32 n, uint64 x) {
    if (x > (uint64)2147483647) {
        error(5);
        return 0;
    }
    return qbr_enum_from_i64(v, n, (int64)x);
}

static int32 qbr_enum_valid_i64(const int32 *v, int32 n, int64 x) {
    for (int32 i = 0; i < n; i++)
        if ((int64)v[i] == x)
            return -1;
    return 0;
}

static int32 qbr_enum_valid_u64(const int32 *v, int32 n, uint64 x) {
    if (x > (uint64)2147483647)
        return 0;
    return qbr_enum_valid_i64(v, n, (int64)x);
}

static qbs *qbr_enum_name(const int32 *v, const char *const *s, int32 n, int32 x) {
    for (int32 i = 0; i < n; i++)
        if (v[i] == x)
            return qbs_new_txt(s[i]);
    error(5);
    return qbs_new(0, 1);
}

static int32 qbr_enum_from_name(const int32 *v, const char *const *s, int32 n, qbs *x) {
    for (int32 i = 0; i < n; i++) {
        const char *t = s[i];
        int32 len = 0;
        while (t[len])
            len++;
        if (len != x->len)
            continue;
        int32 k = 0;
        while (k < len) {
            uint8 a = (uint8)t[k], b = x->chr[k];
            if (a >= 'a' && a <= 'z')
                a -= 32;
            if (b >= 'a' && b <= 'z')
                b -= 32;
            if (a != b)
                break;
            k++;
        }
        if (k == len)
            return v[i];
    }
    error(5);
    return 0;
}

static qbs *qbr_enum_text(const int32 *v, const char *const *s, int32 n, const char *e, int32 x) {
    for (int32 i = 0; i < n; i++)
        if (v[i] == x)
            return qbs_new_txt(s[i]);
    // qbs_new_txt keeps the pointer it is given, so a text made here is copied into a string of its own.
    char text[80];
    int32 len = snprintf(text, sizeof text, "%s(%d)", e, (int)x);
    if (len < 0)
        len = 0;
    if (len > (int32)sizeof text - 1)
        len = (int32)sizeof text - 1;
    qbs *out = qbs_new(len, 1);
    memcpy(out->chr, text, len);
    return out;
}
