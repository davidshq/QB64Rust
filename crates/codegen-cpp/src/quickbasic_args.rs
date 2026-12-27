//! The fix `quickbasic-argument-errors` (`studies\56` §5, `DIVERGENCES-QB45.md` Q-044 to Q-048, Q-050):
//! arguments QuickBASIC 4.5 rejects with error 5, "Illegal function call", which QB64pe takes. With the fix on, a
//! libqb call is replaced by a checker of the same signature that raises error 5 for such an argument and
//! otherwise makes the call. The checker goes into `global.txt` once, for a program that uses it. With the fix off
//! nothing is written.
//!
//! A function's checker gives 0 or an empty string after the error, as libqb's own error 5s do (`LOG(0)`). A
//! statement's checker skips the call. The checks are those QB 4.5 was measured to make
//! (`verification\qb45\q45_illegal_calls`), no more: `STRING$(2, 256)` and `SPC(-1)`
//! raise nothing there either.

use crate::Emitter;
use qb64rust_base::fixes::Fix;
use qb64rust_ir::Expr;

/// The libqb calls the fix replaces: libqb's name, the checker's name and the checker.
const CHECKERS: &[(&str, &str, &str)] = &[
    // `x ^ y`: 0 to a negative power (Q-044).
    (
        "pow2",
        "qbr_qb45_pow",
        "static inline long double qbr_qb45_pow(long double qbr_x,long double qbr_y){if (qbr_x==0&&qbr_y<0){error(5);return 0;}return pow2(qbr_x,qbr_y);}\n",
    ),
    // `INSTR(start, …)` with a start below 1 (Q-045). Bit 1 of `passed` is the start.
    (
        "func_instr",
        "qbr_qb45_instr",
        "static inline int32 qbr_qb45_instr(int32 qbr_s,qbs *qbr_a,qbs *qbr_b,int32 qbr_p){if ((qbr_p&1)&&qbr_s<1){error(5);return 0;}return func_instr(qbr_s,qbr_a,qbr_b,qbr_p);}\n",
    ),
    // `MID$(s$, start[, length])` with a start below 1 or a negative length (Q-046). Bit 1 of `passed` is the length.
    (
        "func_mid",
        "qbr_qb45_mid",
        "static inline qbs *qbr_qb45_mid(qbs *qbr_s,int32 qbr_st,int32 qbr_l,int32 qbr_p){if (qbr_st<1||((qbr_p&1)&&qbr_l<0)){error(5);return qbs_new(0,1);}return func_mid(qbr_s,qbr_st,qbr_l,qbr_p);}\n",
    ),
    // The `MID$` statement with a start below 1 or past the end of the target (Q-047).
    (
        "sub_mid",
        "qbr_qb45_sub_mid",
        "static inline void qbr_qb45_sub_mid(qbs *qbr_d,int32 qbr_st,int32 qbr_l,qbs *qbr_v,int32 qbr_p){if (qbr_st<1||qbr_st>qbr_d->len){error(5);return;}sub_mid(qbr_d,qbr_st,qbr_l,qbr_v,qbr_p);}\n",
    ),
    // `SPACE$` and `STRING$` of a negative count (Q-048).
    (
        "func_space",
        "qbr_qb45_space",
        "static inline qbs *qbr_qb45_space(int32 qbr_n){if (qbr_n<0){error(5);return qbs_new(0,1);}return func_space(qbr_n);}\n",
    ),
    (
        "func_string",
        "qbr_qb45_string",
        "static inline qbs *qbr_qb45_string(int32 qbr_n,int32 qbr_c){if (qbr_n<0){error(5);return qbs_new(0,1);}return func_string(qbr_n,qbr_c);}\n",
    ),
    // `ERROR n` above 255 (Q-050): error 5 in place of QB64pe's critical errors.
    (
        "error",
        "qbr_qb45_error_number",
        "static inline int32 qbr_qb45_error_number(int32 qbr_n){return qbr_n>255?5:qbr_n;}\n",
    ),
];

impl Emitter<'_> {
    /// The name to call for libqb's `name`: the fix's checker when the fix is on and `name` has one (its
    /// definition then goes into `global.txt`), else `name` itself.
    pub(crate) fn quickbasic_call(&mut self, name: &'static str) -> &'static str {
        if !self.p.settings.fixes.is_on(Fix::QuickBasicArgumentErrors) {
            return name;
        }
        let Some(&(_, checker, decl)) = CHECKERS.iter().find(|c| c.0 == name) else {
            return name;
        };
        if !self.func_decls.iter().any(|d| d == decl) {
            self.func_decls.push(decl.to_string());
        }
        checker
    }

    /// The number that `ERROR v` raises, with a message or without: through the fix's checker when it is on.
    pub(crate) fn error_number(&mut self, v: &Expr) -> String {
        let n = self.value(v);
        match self.quickbasic_call("error") {
            "error" => n,
            checker => format!("{checker}({n})"),
        }
    }
}
