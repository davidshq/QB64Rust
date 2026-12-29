// The whole numbers of the edition next (OpenSpec change next-numbers, design D4). Written into a program that has an
// operation or a store whose result may not fit. A failed check raises error 6, or 11 for a division by 0, and gives 0;
// the statement then stores nothing, as for any error. Each works on the true values: the operands may be signed and
// unsigned.

// `x` as a T, when T holds it.
template <typename T, typename X> static inline T num_fit(X x) {
    T r = (T)x;
    if ((X)r != x || (r < 0) != (x < 0)) {
        error(6);
        return 0;
    }
    return r;
}

// `x` as a T, when it lies from `low` to `high`: a `_BIT * n`, which is held in a wider type.
template <typename T, typename X> static inline T num_fit_in(X x, T low, T high) {
    T r = (T)x;
    if ((X)r != x || (r < 0) != (x < 0) || r < low || r > high) {
        error(6);
        return 0;
    }
    return r;
}

// The 32 bits of a color, which a LONG or an _UNSIGNED LONG holds.
template <typename T, typename X> static inline T num_fit_color(X x) {
    if ((X)(int32)x != x && ((X)(uint32)x != x || x < 0)) {
        error(6);
        return 0;
    }
    return (T)x;
}

template <typename T, typename A, typename B> static inline T num_add(A a, B b) {
    T r;
    if (__builtin_add_overflow(a, b, &r)) {
        error(6);
        return 0;
    }
    return r;
}

template <typename T, typename A, typename B> static inline T num_sub(A a, B b) {
    T r;
    if (__builtin_sub_overflow(a, b, &r)) {
        error(6);
        return 0;
    }
    return r;
}

template <typename T, typename A, typename B> static inline T num_mul(A a, B b) {
    T r;
    if (__builtin_mul_overflow(a, b, &r)) {
        error(6);
        return 0;
    }
    return r;
}

// `x`, which is whole, as a T, when T holds it. An infinite one and one that is no number are not held.
template <typename T, typename X> static inline T num_whole(X x) {
    if (x >= (X)std::numeric_limits<T>::min() && x < (X)std::numeric_limits<T>::max() + 1)
        return (T)x;
    error(6);
    return 0;
}

// `x` as a T, the nearest one, when that is finite.
template <typename T, typename X> static inline T num_finite(X x) {
    T r = (T)x;
    if (!__builtin_isfinite(r)) {
        error(6);
        return 0;
    }
    return r;
}

template <typename T, typename A, typename B> static inline T num_div(A a, B b) {
    if (!b) {
        error(11);
        return 0;
    }
    return a / b;
}

// The number without its sign.
template <typename X> static inline uint64 num_size(X x) { return x < 0 ? 0 - (uint64)x : (uint64)x; }

// The number of the size `size`, with a minus when `minus`: for a T that is unsigned, which has no negative one.
template <typename T> static inline T num_signed(uint64 size, bool minus) {
    if (size && minus) {
        error(6);
        return 0;
    }
    return size;
}

template <typename T, typename A, typename B> static inline T num_idiv(A a, B b) {
    if (!b) {
        error(11);
        return 0;
    }
    if constexpr (std::is_signed_v<T>)
        return b == -1 ? num_sub<T>((int64)0, a) : (T)(a / b);
    else
        return num_signed<T>(num_size(a) / num_size(b), (a < 0) != (b < 0));
}

template <typename T, typename A, typename B> static inline T num_mod(A a, B b) {
    if (!b) {
        error(11);
        return 0;
    }
    if constexpr (std::is_signed_v<T>)
        return b == -1 ? 0 : (T)(a % b);
    else
        return num_signed<T>(num_size(a) % num_size(b), a < 0);
}

// Below 0, 0 or above 0, as `a` is less than, equal to or greater than `b`.
template <typename A, typename B> static inline int32 num_cmp(A a, B b) {
    if ((a < 0) != (b < 0))
        return a < 0 ? -1 : 1;
    if (a < 0)
        return (int64)a < (int64)b ? -1 : (int64)a > (int64)b;
    return (uint64)a < (uint64)b ? -1 : (uint64)a > (uint64)b;
}
