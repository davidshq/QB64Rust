//! Resolution, typing and constant folding (design D5). Produces the typed tree: every expression has a type,
//! every implicit conversion is an explicit [`ExprKind::Convert`] node, every operator carries the type it is
//! computed in.
//!
//! Each expression has two types. `ty` is the type its value is computed and held in (what the generated code
//! actually does); `qb` is the type the old compiler believes it has, which decides how a `PRINT` formats it.
//! They differ in three measured cases (`studies\02` §1.4): an integer operation is computed in 32 bits unless an
//! operand is `_INTEGER64` but believed `_INTEGER64`; a SINGLE literal is held as a DOUBLE; and a float operation
//! with a SINGLE literal operand is computed in DOUBLE but believed SINGLE.

// A new type or operator must be handled everywhere, not fall into a `_ =>` arm (studies\archive\21).
#![warn(clippy::wildcard_enum_match_arm)]

pub mod builtins;
pub mod certify;
mod check;
mod colors;
pub mod consteval;
mod dump;
pub mod f80;
// Written by `tools\opengl\gl_table.py`, which owns its layout.
#[rustfmt::skip]
pub mod gl_table;
pub mod lints;
pub mod literal;
#[cfg(test)]
mod mpmath_values;
pub mod opengl;
mod symbols;
pub mod target;

pub use check::{check, check_with};
pub use dump::dump_typed;
pub use symbols::{Symbol, SymbolId, SymbolKind, Symbols, dump_symbols};
pub use target::{WASM_PARTS_NOT_YET, WASM_UNAVAILABLE, check_target};

use qb64rust_base::{FileId, Span};
use qb64rust_builtins::BuiltinId;
pub use qb64rust_builtins::collections::CollOp;

/// A type (design D3 of `m2-numeric-types`). It has no order: what a rule needs to know about a type it asks
/// through [`Ty::int_bits`], [`Ty::is_signed`], [`Ty::is_unsigned`], [`Ty::float_rank`] and [`Ty::storage`].
///
/// `Bit` is the type of a place only: its values are held in its storage type and believed the place's `_BIT`
/// type ([`Ty::held_value`]). `FixedStr` too: its values are `Str` ([`place_only_types`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ty {
    /// `_BYTE`.
    I8,
    /// `_UNSIGNED _BYTE`.
    U8,
    /// `INTEGER`.
    I16,
    /// `_UNSIGNED INTEGER`.
    U16,
    /// `LONG`.
    I32,
    /// `_UNSIGNED LONG`.
    U32,
    /// `_INTEGER64`.
    I64,
    /// `_UNSIGNED _INTEGER64`.
    U64,
    /// `_OFFSET`: its own variant, not `I64`, because its operator rules differ (design D4).
    Off,
    /// `_UNSIGNED _OFFSET`.
    UOff,
    /// `_BIT * width` (1 to 64), `_UNSIGNED` when not `signed`.
    Bit {
        width: u8,
        signed: bool,
    },
    /// `SINGLE`.
    F32,
    /// `DOUBLE`.
    F64,
    /// `_FLOAT`.
    F80,
    Str,
    /// `STRING * n`: the type of a place only; loading it gives a `Str` value (design D3).
    FixedStr(u32),
    /// A `TYPE` of the program ([`Program::types`]), design D3 of `m2-arrays-and-types`.
    User(TypeId),
    /// An `ENUM` of the program ([`Program::enums`]), design D7 of `extensions-switch-enum`: a checked type whose
    /// value is stored as a `LONG`. It is neither a number nor a string to the checker, and the IR never holds
    /// it: the lowering makes it [`Ty::I32`].
    Enum(EnumId),
    /// `LIST OF type` ([`Program::lists`]), design D3 of `lists-and-maps`: a value of its own, copied on
    /// assignment, held by one pointer in its place.
    List(ListId),
    /// `MAP OF keytype TO type` ([`Program::maps`]).
    Map(MapId),
    /// A shared record type of `REF TYPE` ([`Program::refs`]), design D3 of `ref-type`: a reference to a record,
    /// shared on assignment. `nothing` is true for `AS type OR NOTHING`. A value of `nothing: false` may stand
    /// where one of `nothing: true` is expected, never the other way.
    Ref {
        id: RefId,
        nothing: bool,
    },
    /// The type of the word `NOTHING` while checking: accepted where any `Ref { nothing: true }` is. The IR never
    /// holds it; the lowering gives the null reference of the type expected.
    Nothing,
}

impl Ty {
    /// Whether a value of this type may stand, without a conversion, where one of type `to` is taken whole: the
    /// same type, or a shared record type where the same type `OR NOTHING` is (design D3 of `ref-type`).
    pub fn fits(self, to: Ty) -> bool {
        match (self, to) {
            (
                Ty::Ref { id, nothing },
                Ty::Ref {
                    id: wanted,
                    nothing: may_be_nothing,
                },
            ) => id == wanted && (may_be_nothing || !nothing),
            _ => self == to,
        }
    }

    pub fn is_int(self) -> bool {
        self.int_bits().is_some()
    }

    pub fn is_float(self) -> bool {
        self.float_rank().is_some()
    }

    pub fn is_numeric(self) -> bool {
        self.is_int() || self.is_float()
    }

    /// The width in bits a value of an integer type is computed in, 8 to 64: `_BIT * n` that of its
    /// [`Ty::storage`] (32 or 64); `None` for a float, a string or a user type. An `_OFFSET` is 64 on every
    /// platform: the C++ computes it in `int64`, also where a pointer is 4 bytes. What a place of the type holds
    /// is [`Ty::stored_bits`] (design D2 of `wasm-pointer-width`).
    pub fn int_bits(self) -> Option<u32> {
        match self {
            Ty::I8 | Ty::U8 => Some(8),
            Ty::I16 | Ty::U16 => Some(16),
            Ty::I32 | Ty::U32 => Some(32),
            Ty::I64 | Ty::U64 | Ty::Off | Ty::UOff => Some(64),
            Ty::Bit { width, .. } => Some(if width <= 32 { 32 } else { 64 }),
            Ty::F32 | Ty::F64 | Ty::F80 | Ty::Str | Ty::FixedStr(_) | Ty::User(_) | Ty::Enum(_) => None,
            crate::collection_types!() | crate::ref_types!() => None,
        }
    }

    /// The width in bits a place of an integer type holds: an `_OFFSET` the pointer's, `8 * pointer_bytes`
    /// ([`Program::pointer_bytes`]), every other type its [`Ty::int_bits`]. It is the width of what is stored,
    /// read from a file or handed to libqb by its size: `INPUT`, the `_MEM` type value, `HEX$`, a literal's range
    /// (design D2 of `wasm-pointer-width`).
    pub fn stored_bits(self, pointer_bytes: u32) -> Option<u32> {
        match self {
            Ty::Off | Ty::UOff => Some(8 * pointer_bytes),
            Ty::I8
            | Ty::U8
            | Ty::I16
            | Ty::U16
            | Ty::I32
            | Ty::U32
            | Ty::I64
            | Ty::U64
            | Ty::Bit { .. }
            | Ty::F32
            | Ty::F64
            | Ty::F80
            | Ty::Str
            | Ty::FixedStr(_)
            | Ty::User(_)
            | Ty::Enum(_)
            | crate::collection_types!()
            | crate::ref_types!() => self.int_bits(),
        }
    }

    /// A signed integer or a float.
    pub fn is_signed(self) -> bool {
        self.is_numeric() && !self.is_unsigned()
    }

    /// An `_UNSIGNED` integer type.
    pub fn is_unsigned(self) -> bool {
        match self {
            Ty::U8 | Ty::U16 | Ty::U32 | Ty::U64 | Ty::UOff => true,
            Ty::Bit { signed, .. } => !signed,
            Ty::I8
            | Ty::I16
            | Ty::I32
            | Ty::I64
            | Ty::Off
            | Ty::F32
            | Ty::F64
            | Ty::F80
            | Ty::Str
            | Ty::FixedStr(_)
            | Ty::User(_)
            | Ty::Enum(_)
            | crate::collection_types!()
            | crate::ref_types!() => false,
        }
    }

    /// The rank of a float type, SINGLE 1 < DOUBLE 2 < `_FLOAT` 3; `None` for any other type.
    pub fn float_rank(self) -> Option<u32> {
        match self {
            Ty::F32 => Some(1),
            Ty::F64 => Some(2),
            Ty::F80 => Some(3),
            Ty::I8
            | Ty::U8
            | Ty::I16
            | Ty::U16
            | Ty::I32
            | Ty::U32
            | Ty::I64
            | Ty::U64
            | Ty::Off
            | Ty::UOff
            | Ty::Bit { .. }
            | Ty::Str
            | Ty::FixedStr(_)
            | Ty::User(_)
            | Ty::Enum(_)
            | crate::collection_types!()
            | crate::ref_types!() => None,
        }
    }

    /// Whether this numeric type is wider than `other`: a float is wider than an integer, a float of higher
    /// [`Ty::float_rank`] or an integer of more [`Ty::int_bits`] wider than another. Of two integer types of one
    /// width neither is wider (which one an operator computes in is design D4's `held`, task 5.1).
    pub fn is_wider_than(self, other: Ty) -> bool {
        match (self.float_rank(), other.float_rank()) {
            (Some(x), Some(y)) => x > y,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => {
                let bits = |t: Ty| {
                    t.int_bits()
                        .unwrap_or_else(|| unreachable!("{t:?} is not a numeric type"))
                };
                bits(self) > bits(other)
            }
        }
    }

    /// The type the old compiler stores a value of this type in (`studies\02` §3.2): `_BIT * n` in a 32-bit integer up to
    /// 32 bits, a 64-bit one above, of its signedness; every other type in itself (`_OFFSET` is `ptrszint`).
    pub fn storage(self) -> Ty {
        match self {
            Ty::Bit { width, signed } => match (width <= 32, signed) {
                (true, true) => Ty::I32,
                (true, false) => Ty::U32,
                (false, true) => Ty::I64,
                (false, false) => Ty::U64,
            },
            // An enum's value is held as a `LONG`; its expression is believed of the enum (design D7 of
            // `extensions-switch-enum`, as built).
            Ty::Enum(_) => Ty::I32,
            crate::numeric_value_types!()
            | Ty::Str
            | Ty::FixedStr(_)
            | Ty::User(_)
            | crate::collection_types!()
            | crate::ref_types!() => self,
        }
    }

    /// The type an expression of a place of this type has: a `_BIT * n` value is held in its [`Ty::storage`]
    /// (`studies\02` §1.7: the read is a plain dereference), a `STRING * n` value is a `STRING` of its n bytes (design
    /// D3: the old compiler reads it through a fixed `qbs` descriptor), every other type is itself. It is believed
    /// the place's type ([`Ty::believed_value`]): the old compiler's markup sees a `_BIT * n` value's width and
    /// signedness (measured, the differential `ops` programs: `UBIT7 + UINT64` is believed `_UNSIGNED _INTEGER64`),
    /// only `PRINT` reads it as `int64` ([`Ty::printed`]).
    pub fn held_value(self) -> Ty {
        match self {
            Ty::FixedStr(_) => Ty::Str,
            crate::numeric_types!()
            | Ty::Str
            | Ty::User(_)
            | Ty::Enum(_)
            | crate::collection_types!()
            | crate::ref_types!() => self.storage(),
        }
    }

    /// The type a value of a place of this type is believed to have: the place's own type, except that a `STRING *
    /// n` value is a `STRING` ([`Ty::held_value`]).
    pub fn believed_value(self) -> Ty {
        match self {
            Ty::FixedStr(_) => Ty::Str,
            crate::numeric_types!()
            | Ty::Str
            | Ty::User(_)
            | Ty::Enum(_)
            | crate::collection_types!()
            | crate::ref_types!() => self,
        }
    }

    /// `STRING` or `STRING * n`: a place that holds a string.
    pub fn is_string(self) -> bool {
        matches!(self, Ty::Str | Ty::FixedStr(_))
    }

    /// The type a `PRINT` or `STR$` converts a value believed this type to: `_INTEGER64` for any `_BIT * n` (measured:
    /// an `_UNSIGNED _BIT * 64` holding 2^64-1 prints -1; a `_BIT` literal is never narrowed, `` 9`3 `` prints 9),
    /// every other type itself.
    pub fn printed(self) -> Ty {
        match self {
            Ty::Bit { .. } => Ty::I64,
            crate::numeric_value_types!()
            | Ty::Str
            | Ty::FixedStr(_)
            | Ty::User(_)
            | Ty::Enum(_)
            | crate::collection_types!()
            | crate::ref_types!() => self,
        }
    }

    /// The QB type name (`INTEGER`, `_FLOAT`...); `TYPE` for a user type, whose name is [`Program::type_name`]'s.
    /// A `_BIT * n` without its width: [`Program::type_name`] has it.
    pub fn qb_name(self) -> &'static str {
        match self {
            Ty::I8 => "_BYTE",
            Ty::U8 => "_UNSIGNED _BYTE",
            Ty::I16 => "INTEGER",
            Ty::U16 => "_UNSIGNED INTEGER",
            Ty::I32 => "LONG",
            Ty::U32 => "_UNSIGNED LONG",
            Ty::I64 => "_INTEGER64",
            Ty::U64 => "_UNSIGNED _INTEGER64",
            Ty::Off => "_OFFSET",
            Ty::UOff => "_UNSIGNED _OFFSET",
            Ty::Bit { signed: true, .. } => "_BIT",
            Ty::Bit { signed: false, .. } => "_UNSIGNED _BIT",
            Ty::F32 => "SINGLE",
            Ty::F64 => "DOUBLE",
            Ty::F80 => "_FLOAT",
            Ty::Str | Ty::FixedStr(_) => "STRING",
            Ty::User(_) => "TYPE",
            Ty::Enum(_) => "ENUM",
            Ty::List(_) => "LIST",
            Ty::Map(_) => "MAP",
            Ty::Ref { .. } => "REF TYPE",
            Ty::Nothing => "NOTHING",
        }
    }

    /// The type a QB type name stands for, as [`Ty::qb_name`] writes it: a number type, `_BIT` and `_UNSIGNED _BIT`
    /// of one bit, and `STRING`. `None` for any other text, `TYPE` and `ENUM` too.
    pub fn from_qb_name(name: &str) -> Option<Ty> {
        let bit = |signed| Ty::Bit { width: 1, signed };
        [
            Ty::I8,
            Ty::U8,
            Ty::I16,
            Ty::U16,
            Ty::I32,
            Ty::U32,
            Ty::I64,
            Ty::U64,
            Ty::Off,
            Ty::UOff,
            bit(true),
            bit(false),
            Ty::F32,
            Ty::F64,
            Ty::F80,
            Ty::Str,
        ]
        .into_iter()
        .find(|t| t.qb_name() == name)
    }

    /// The type's suffix, as QB64pe writes it after a name (measured, `verification\v68_a2_types`): none for a user
    /// type and an enum. [`literal::suffix_type`] reads it back.
    pub fn suffix(self) -> String {
        match self {
            Ty::I8 => "%%".into(),
            Ty::U8 => "~%%".into(),
            Ty::I16 => "%".into(),
            Ty::U16 => "~%".into(),
            Ty::I32 => "&".into(),
            Ty::U32 => "~&".into(),
            Ty::I64 => "&&".into(),
            Ty::U64 => "~&&".into(),
            Ty::Off => "%&".into(),
            Ty::UOff => "~%&".into(),
            Ty::Bit { width, signed } => format!("{}`{width}", if signed { "" } else { "~" }),
            Ty::F32 => "!".into(),
            Ty::F64 => "#".into(),
            Ty::F80 => "##".into(),
            Ty::Str => "$".into(),
            Ty::FixedStr(n) => format!("${n}"),
            Ty::User(_) | Ty::Enum(_) | crate::collection_types!() | crate::ref_types!() => String::new(),
        }
    }
}

/// The reason in an `unreachable!` arm for a type of [`place_only_types`].
pub const PLACE_ONLY_UNREACHABLE: &str = "a `STRING * n` value is a `STRING` (`Ty::held_value`)";

/// A pattern of the [`Ty`] variants that are the type of a place only, never of a value (design D3 of
/// `m2-numeric-types`), for the arm `place_only_types!() => unreachable!("{PLACE_ONLY_UNREACHABLE}")` of a `match`
/// on a value's type. (`_BIT` is a place type too, with its own arm: [`BIT_VALUE_UNREACHABLE`].)
#[macro_export]
macro_rules! place_only_types {
    () => {
        $crate::Ty::FixedStr(_)
    };
}

/// The reason in an `unreachable!` arm for `_BIT` where a value's type is matched: a `_BIT` value is held in its
/// storage type ([`Ty::held_value`]); `_BIT` is the type of a place only.
pub const BIT_VALUE_UNREACHABLE: &str = "a `_BIT` value is held in its storage type (`Ty::held_value`)";

/// A pattern of every numeric [`Ty`] variant: the ten integer types, `_BIT * n`, `SINGLE`, `DOUBLE` and `_FLOAT`,
/// for an arm on a place's or a declared type where `_BIT` is a number like the others. It keeps a `match`
/// exhaustive without a `_ =>` arm (`crates\README.md`, "Lints").
#[macro_export]
macro_rules! numeric_types {
    () => {
        $crate::numeric_value_types!() | $crate::Ty::Bit { .. }
    };
}

/// A pattern of the numeric [`Ty`] variants a value can have: those of [`numeric_types`] but `_BIT * n`, whose value
/// is held in its storage type ([`BIT_VALUE_UNREACHABLE`]), for an arm on a value's type, or where another arm takes
/// `_BIT`.
#[macro_export]
macro_rules! numeric_value_types {
    () => {
        $crate::Ty::I8
            | $crate::Ty::U8
            | $crate::Ty::I16
            | $crate::Ty::U16
            | $crate::Ty::I32
            | $crate::Ty::U32
            | $crate::Ty::I64
            | $crate::Ty::U64
            | $crate::Ty::Off
            | $crate::Ty::UOff
            | $crate::Ty::F32
            | $crate::Ty::F64
            | $crate::Ty::F80
    };
}

/// A pattern of the two collection [`Ty`] variants, `LIST OF` and `MAP OF` (design D3 of `lists-and-maps`).
#[macro_export]
macro_rules! collection_types {
    () => {
        $crate::Ty::List(_) | $crate::Ty::Map(_)
    };
}

/// A pattern of the two [`Ty`] variants of shared records: a reference, and `NOTHING` while checking (design D3 of
/// `ref-type`).
#[macro_export]
macro_rules! ref_types {
    () => {
        $crate::Ty::Ref { .. } | $crate::Ty::Nothing
    };
}

/// The kind of conversion of a numeric value from `from` to `to` (design D5 of `m2-numeric-types`): `Widen` where
/// every value of `from` is one of `to` (an integer to a wider one that keeps its sign, a float to a wider float),
/// `Truncate` from an integer to any other integer (the low bits, read with the target's signedness), `RoundEven` from
/// a float to an integer, `Nearest` from an integer to a float or a float to a narrower one. `_BIT` types convert as
/// their storage.
pub fn conversion(from: Ty, to: Ty) -> ConvKind {
    let (from, to) = (from.storage(), to.storage());
    match (from.int_bits(), to.int_bits()) {
        // Wider and of the same signedness, or unsigned into a wider signed type.
        (Some(f), Some(t)) if t > f && (from.is_unsigned() || !to.is_unsigned()) => ConvKind::Widen,
        (Some(_), Some(_)) => ConvKind::Truncate,
        (None, Some(_)) => ConvKind::RoundEven,
        (Some(_), None) => ConvKind::Nearest,
        (None, None) if to.is_wider_than(from) => ConvKind::Widen,
        (None, None) => ConvKind::Nearest,
    }
}

/// The size of a value of a numeric or user type in memory: what `LEN` of a place gives and what the layout of a
/// `TYPE` is made of. A `_FLOAT` takes 32 bytes as in the old compiler (`studies\02` §1.7); a user type is its members'
/// sizes added up, in order, without padding (measured, `verification\v18_h_type_members`, `v20_g_len`), a member
/// array as all its elements (`v24_h_member_arrays`: 22 for a LONG, four LONGs and an INTEGER). A `_BIT * n` takes
/// its [`Ty::storage`] (`LEN` of one is an error, the checker's; it is never a member). An `_OFFSET` takes
/// `pointer_bytes`, the size of a pointer on the program's platform ([`Program::pointer_bytes`]).
pub fn size_of(types: &[UserType], pointer_bytes: u32, t: Ty) -> u32 {
    match t {
        Ty::I8 | Ty::U8 => 1,
        Ty::I16 | Ty::U16 => 2,
        Ty::I32 | Ty::U32 | Ty::F32 | Ty::Enum(_) => 4,
        Ty::I64 | Ty::U64 | Ty::F64 => 8,
        // A list, a map or a reference is one pointer in its place (design D3 of `lists-and-maps` and of
        // `ref-type`).
        Ty::Off | Ty::UOff | crate::collection_types!() | crate::ref_types!() => pointer_bytes,
        Ty::F80 => 32,
        Ty::Bit { .. } => size_of(types, pointer_bytes, t.storage()),
        Ty::User(id) => types[id.0 as usize]
            .members
            .iter()
            .map(|m| size_of(types, pointer_bytes, m.ty) * m.count())
            .sum(),
        Ty::FixedStr(n) => n,
        Ty::Str => unreachable!("a string has no fixed size"),
    }
}

/// Whether a value of this type holds a `STRING` of its own: a user type with a `STRING` member, in itself or in
/// a member of a user type (design D9 of `m2-defxxx-common-arrays`). Such a type has no fixed size: `LEN` of a
/// place of it is an error (measured, `verification\v24_x206`), and [`size_of`] is not asked for it. A `STRING`
/// itself is not such a type.
pub fn holds_strings(types: &[UserType], t: Ty) -> bool {
    match t {
        Ty::User(id) => types[id.0 as usize]
            .members
            .iter()
            .any(|m| m.ty == Ty::Str || holds_strings(types, m.ty)),
        crate::numeric_types!()
        | Ty::Str
        | Ty::FixedStr(_)
        | Ty::Enum(_)
        | crate::collection_types!()
        | crate::ref_types!() => false,
    }
}

/// Whether a value of this type owns dynamic member arrays (design D3 of `m3-typefields`): a user type with a
/// `_DYNAMIC` member, or with a member (also a member array) of a user type that owns one. Such a value is laid out
/// with its descriptor pointers aligned and is made, released and copied with its members.
pub fn owns_desc(types: &[UserType], t: Ty) -> bool {
    match t {
        Ty::User(id) => types[id.0 as usize]
            .members
            .iter()
            .any(|m| m.dynamic || owns_desc(types, m.ty)),
        crate::numeric_types!()
        | Ty::Str
        | Ty::FixedStr(_)
        | Ty::Enum(_)
        | crate::collection_types!()
        | crate::ref_types!() => false,
    }
}

/// Whether a value of this type holds a list, a map or a reference (design D3 of `lists-and-maps` and of
/// `ref-type`): the type is one, or a user type with a member that holds one, at any depth. Such a value is refused
/// where a record's bytes are taken (`GET`, `PUT`, `LEN`, `_MEM`, `COMMON`, `FIELD`) and is made, freed and copied
/// with its members.
pub fn owns_heap(types: &[UserType], t: Ty) -> bool {
    match t {
        crate::collection_types!() | crate::ref_types!() => true,
        Ty::User(id) => types[id.0 as usize].members.iter().any(|m| owns_heap(types, m.ty)),
        crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) => false,
    }
}

/// The first member of the user type `t` that holds a list, a map or a reference, as a path of member names
/// (`MEMBERS`, `T.MEMBERS`), with its type. `None` when `t` is no user type or holds none.
pub fn heap_member(types: &[UserType], t: Ty) -> Option<(String, Ty)> {
    let Ty::User(id) = t else { return None };
    types[id.0 as usize].members.iter().find_map(|m| match m.ty {
        crate::collection_types!() | crate::ref_types!() => Some((m.name.clone(), m.ty)),
        Ty::User(_) => heap_member(types, m.ty).map(|(path, ty)| (format!("{}.{path}", m.name), ty)),
        crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) => None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TypeId(pub u32);

/// What an [`ExprKind::Text`] asks of a string's characters (OpenSpec change `utf8-strings`, design D4). Each
/// reads the string by the program's string encoding: in a UTF-8 program a character is what the bytes encode, a
/// byte that is part of no character being one character, U+FFFD; in a code page 437 program each byte is one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextOp {
    /// The number of characters of the string, a `LONG`.
    Count,
    /// The code point of the character that starts at the byte position `at` (1 for the first byte), a `LONG`.
    Code,
    /// The number of bytes of the character that starts at `at`, a `LONG`.
    Length,
}

/// What an [`ExprKind::EnumLookup`] asks of an enum's members (spec `language/enums`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnumOp {
    /// `Hue(n)` of an `_INTEGER64` (any signed integer widened to it): the member of that value, else error 5.
    FromNumber,
    /// `Hue(n)` of an `_UNSIGNED _INTEGER64` (any unsigned integer widened to it).
    FromUnsigned,
    /// `ENUMVALID(Hue, n)` of an `_INTEGER64`: -1 or 0, no error.
    Valid,
    /// `ENUMVALID(Hue, n)` of an `_UNSIGNED _INTEGER64`.
    ValidUnsigned,
    /// `ENUMNAME$(c)` of a `LONG`: the member's name, else error 5.
    Name,
    /// `Hue(name$)`: the member whose name equals the string, letter case ignored, else error 5.
    FromName,
    /// `PRINT c`: the member's name, or `Hue(99)` for a value that is no member; no error.
    Text,
    /// The member at a place in the block, from 1 (`FOR EACH`).
    Ordinal,
}

/// An enum of the program, its index in [`Program::enums`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EnumId(pub u32);

/// A list type of the program, its index in [`Program::lists`] (design D3 of `lists-and-maps`). One item type has
/// one id, so two list types are equal when their ids are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ListId(pub u32);

/// A map type of the program, its index in [`Program::maps`]; interned as [`ListId`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MapId(pub u32);

/// A shared record type of the program, its index in [`Program::refs`] (design D3 of `ref-type`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RefId(pub u32);

/// The index of a field in its shared record type's [`RefType::fields`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FieldId(pub u32);

/// A `REF TYPE` block of the program (spec `language/shared-records`, "The REF TYPE block").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefType {
    /// As its `REF TYPE` line spells it.
    pub name: String,
    /// In declaration order. A field is never an array.
    pub fields: Vec<RefField>,
    /// The type's name in its `REF TYPE` line.
    pub span: Span,
}

impl RefType {
    /// The index of the field named `name`, compared without letter case.
    pub fn field(&self, name: &str) -> Option<usize> {
        self.fields.iter().position(|f| f.name.eq_ignore_ascii_case(name))
    }
}

/// A field of a [`RefType`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefField {
    /// As its line spells it; names are compared without letter case.
    pub name: String,
    /// Any type a variable may have.
    pub ty: Ty,
}

/// An `ENUM` block (spec `language/enums`; design D7 of `extensions-switch-enum`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enum {
    /// The name as its block spells it.
    pub name: String,
    /// The members in the block's order.
    pub members: Vec<EnumMember>,
    /// The block's name in its header.
    pub span: Span,
}

/// One member of an enum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumMember {
    /// The name as its block spells it.
    pub name: String,
    pub value: i32,
    /// The name on its line in the block.
    pub span: Span,
}

impl Enum {
    /// The member of a name, letter case ignored.
    pub fn member(&self, name: &str) -> Option<(u32, &EnumMember)> {
        self.members
            .iter()
            .enumerate()
            .find(|(_, m)| m.name.eq_ignore_ascii_case(name))
            .map(|(i, m)| (qb64rust_base::to_u32(i), m))
    }

    /// The member of a value.
    pub fn of_value(&self, value: i64) -> Option<&EnumMember> {
        self.members.iter().find(|m| i64::from(m.value) == value)
    }

    /// The smallest and the largest member's value.
    pub fn bounds(&self) -> (i32, i32) {
        let values = self.members.iter().map(|m| m.value);
        (values.clone().min().unwrap_or(0), values.max().unwrap_or(0))
    }
}

/// The name of the predefined user type `_MEM` (design D1 of `m3-mem`), which no `TYPE` block may take.
pub const MEM_TYPE: &str = "_MEM";

/// The predefined user type `_MEM`, libqb's `mem_block` (design D1 of `m3-mem`; measured, `qb64pe.bas` 1588,
/// `verification\v32_a_blocks`): 56 bytes, the members in the old compiler's order and sizes. The two lock
/// members have names a program cannot write, as the old compiler names them, so no member access finds them.
/// The checker adds it to [`Program::types`] when a program first names the type or a built-in that gives one.
///
/// Where a pointer is 4 bytes (the wasm target) it is 40 bytes: the same members land at `mem_block`'s offsets on
/// `wasm32`, and the member `$_PAD` fills the 4 bytes C adds at its end for the alignment of the lock id (design
/// D3 of `wasm-pointer-width`; the old compiler's 32-bit build says 36, `DIVERGENCES-QB64PE.md`).
pub fn mem_type(pointer_bytes: u32) -> UserType {
    let member = |name: &str, ty| Member {
        name: name.to_string(),
        ty,
        bounds: Vec::new(),
        dynamic: false,
    };
    let mut members = vec![
        member("OFFSET", Ty::Off),
        member("SIZE", Ty::Off),
        member("$_LOCK_ID", Ty::I64),
        member("$_LOCK_OFFSET", Ty::Off),
        member("TYPE", Ty::Off),
        member("ELEMENTSIZE", Ty::Off),
        member("IMAGE", Ty::I32),
        member("SOUND", Ty::I32),
    ];
    if pointer_bytes == 4 {
        members.push(member("$_PAD", Ty::I32));
    }
    UserType {
        name: MEM_TYPE.to_string(),
        members,
    }
}

/// A member of a user type: its index in [`UserType::members`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MemberId(pub u32);

/// A `TYPE … END TYPE` of the main module. Its layout (sizes, offsets) is the emitter's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserType {
    /// The name in upper case.
    pub name: String,
    /// In declaration order.
    pub members: Vec<Member>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// The name in upper case, without suffix.
    pub name: String,
    /// A numeric type other than `_BIT`, `STRING`, `STRING * n`, or a user type defined before this one. Of a
    /// member array, the type of its elements.
    pub ty: Ty,
    /// A member array (design D8 of `m2-defxxx-common-arrays`): the lower and upper bound of each dimension, first
    /// dimension first, read where the `TYPE` block stands. Empty for a member that is a single value. The
    /// elements are part of each value of the type and the bounds never change (measured,
    /// `verification\v24_h_member_arrays`, `v24_x184`–`x190`).
    pub bounds: Vec<(i64, i64)>,
    /// A member array marked `_DYNAMIC` (design D2 of `m3-typefields`): an array of its own in each value, which
    /// `bounds` only starts at. False for every other member, `_STATIC` ones included.
    pub dynamic: bool,
}

impl Member {
    pub fn is_array(&self) -> bool {
        !self.bounds.is_empty()
    }

    /// The number of elements of a member array; 1 for a member that is a single value.
    pub fn count(&self) -> u32 {
        let n: i64 = self.bounds.iter().map(|&(lower, upper)| upper - lower + 1).product();
        u32::try_from(n).expect("the checker limits the size of a `TYPE`")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VarId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ProcId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LabelId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ConstId(pub u32);

/// A `CONST` (design D6 of `m2-control-flow-slice`). Its uses are literal nodes in the typed tree.
#[derive(Clone, Debug, PartialEq)]
pub struct Const {
    /// The name without suffix, in upper case.
    pub name: String,
    pub ty: Ty,
    pub value: consteval::Value,
    /// The procedure the constant belongs to; `None` for the main module's.
    pub proc: Option<ProcId>,
}

/// A label (design D5 of `m2-control-flow-slice`). It belongs to one body, the main module or a procedure, also
/// when it stands inside a block; where it stands is its [`StmtKind::Label`] statement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    /// The name in upper case.
    pub name: String,
    /// 1-based source line of the label, in its file.
    pub line: u32,
    /// In an included file, the line of the main file that `_ERRORLINE` gives ([`Stmt::include_line`]).
    pub include_line: Option<u32>,
    /// The file the label stands in (an included file's labels report errors with its name).
    pub file: FileId,
    /// The procedure whose body holds the label; `None` for the main module.
    pub proc: Option<ProcId>,
    /// For a line number, the text the old compiler sets `last_line` to after it, for `ERL` (design D2 of
    /// `m4-line-numbers-whole-arrays`); `None` for a named label.
    pub line_number: Option<String>,
    /// How many of the program's `DATA` items ([`Program::data`]) stand before the label in file order: where a
    /// `RESTORE` to it makes the next `READ` start.
    pub data_at: usize,
}

/// One item of a `DATA` statement: its text as the old compiler keeps it (the blanks around an unquoted item
/// dropped, a quoted item without its quotes), and whether it was written in quotes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataItem {
    pub text: Vec<u8>,
    pub quoted: bool,
}

/// Where `RESUME` continues (spec `language/error-handling`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resume {
    /// `RESUME` / `RESUME 0`: run the statement that raised the error again.
    Retry,
    /// `RESUME NEXT`: continue after the statement that raised the error.
    Next,
    /// `RESUME label`.
    To(LabelId),
}

/// Where `RUN` starts the program again (spec `language/control-flow`, design D5 of `m4-statements-metacommands`).
#[derive(Clone, Debug, PartialEq)]
pub enum RunTarget {
    /// `RUN`: from the first line.
    Restart,
    /// `RUN label` or `RUN line`: at that label of the main module.
    Label(LabelId),
    /// `RUN file$`: the program the file names, which ends this one (error 53 when it cannot be started).
    File(Expr),
}

/// The level of a log statement's entry, lowest first (libqb's `loglevel`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Trace,
    Info,
    Warn,
    Error,
}

/// What `ON ERROR GOTO` does to the error handler (spec `language/error-handling`; the chain: design D1 of
/// `m4-handlers-logging-checking`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorHandler {
    /// `ON ERROR GOTO label` (`Some`): the handler becomes `label`, the kept ones stay. `ON ERROR GOTO 0` (`None`):
    /// no handler, and none kept.
    Set(Option<LabelId>),
    /// `ON ERROR GOTO _NEWHANDLER label`: the active handler is kept, then `label` becomes the handler.
    New(LabelId),
    /// `ON ERROR GOTO _LASTHANDLER`: the handler kept last becomes the handler again and is forgotten; with none
    /// kept, no handler.
    Last,
}

/// Where a variable lives (design D2, D6 of `m2-procedures-and-errors`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Storage {
    /// A main-module variable (also when a procedure names it with `SHARED`, or sees it through `DIM SHARED`).
    Main,
    /// `STATIC` in a procedure: one for the program, keeps its value between calls.
    Static(ProcId),
    /// `DIM` or implicit in a procedure: new on every call.
    Local(ProcId),
    /// A parameter of the procedure.
    Param(ProcId),
    /// The result of a FUNCTION.
    Result(ProcId),
}

/// What a variable is: a scalar or one of the two kinds of array (design D3 of `m2-defxxx-common-arrays`). Which
/// kind an array is, is settled by the first declaration of it in the file (measured, `studies\00` §5).
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Scalar,
    /// An array that exists for the whole program: the lower and upper bound of each dimension, first dimension
    /// first, known when compiling (design D4 of `m2-arrays-and-types`).
    Static {
        bounds: Vec<(i64, i64)>,
    },
    /// An array a statement allocates when it runs. `dims` is its number of dimensions; `None` while nothing has
    /// fixed it (`COMMON a()`, `STATIC a()`, an array parameter that is never indexed).
    ///
    /// An array parameter (storage [`Storage::Param`]) has this shape whatever is passed to it: the array it
    /// stands for in a call may be a static one, so an [`StmtKind::Allocate`] of it may raise error 10 and an
    /// `ERASE` of it is an [`StmtKind::EraseParam`].
    ///
    /// `at_start` are the bounds of `STATIC a(bounds)`: the array is allocated with them when the program
    /// starts, and again, if an `ERASE` released it, whenever an error handler is entered (measured,
    /// `verification\v24_x278`, slice `s56_proc_arrays` line 24; the old compiler writes the allocation into the
    /// fragment that runs at the start of the main module, which a handler enters again). Its `STATIC`
    /// statement is no allocation; a `REDIM` gives it other bounds, an `ERASE` releases it and a `DIM` of it
    /// raises error 10 (`v24_x285`), like any dynamic array that is allocated.
    Dynamic {
        dims: Option<usize>,
        at_start: Option<StartBounds>,
    },
}

/// The bounds of `STATIC a(bounds)`, which the old compiler writes into the main module's start code as they
/// are (design D4 of `m4-names-implicit-arrays`, D1 of `m4-left-marked`), lower before upper, first dimension
/// first.
#[derive(Clone, Debug, PartialEq)]
pub enum StartBounds {
    /// Values known when compiling: numbers, `CONST`s, `LEN` of a literal.
    Values(Vec<(i64, i64)>),
    /// Expressions that read a shared variable or call a FUNCTION, checked in the procedure's scope with no name
    /// of the procedure's own: they are read when the start code allocates the array, at the start and when a
    /// handler is entered while it is released, and not while it is allocated (`verification\v55_x74`, `x75`,
    /// `v60_a1`–`a7`).
    Read(Vec<(Expr, Expr)>),
}

impl StartBounds {
    /// The number of dimensions.
    pub fn dims(&self) -> usize {
        match self {
            StartBounds::Values(b) => b.len(),
            StartBounds::Read(b) => b.len(),
        }
    }
}

impl Shape {
    pub fn is_array(&self) -> bool {
        !matches!(self, Shape::Scalar)
    }

    /// The number of dimensions of an array, where it is known; `None` for a scalar too.
    pub fn dim_count(&self) -> Option<usize> {
        match self {
            Shape::Scalar => None,
            Shape::Static { bounds } => Some(bounds.len()),
            Shape::Dynamic { dims, .. } => *dims,
        }
    }

    /// The bounds of a static array; empty for anything else.
    pub fn bounds(&self) -> &[(i64, i64)] {
        match self {
            Shape::Static { bounds } => bounds,
            Shape::Scalar | Shape::Dynamic { .. } => &[],
        }
    }
}

/// Whether an array may be given other bounds (OpenSpec change `next-declarations`, design D4). The edition `next`
/// takes it from the declaration; [`Shape`] still says where the elements are made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sizing {
    /// The edition `qb64pe`, QB64pe's own files, and a scalar: the [`Shape`] decides.
    Old,
    /// `DIM a(9)`: the bounds stay.
    Fixed,
    /// `DIM a()` or a parameter `BYREF REDIM a()`: `REDIM` gives it bounds, and `ERASE` takes its elements away.
    Resizable,
}

impl Sizing {
    /// Whether the array may get other bounds while a call runs, so that an element passed `BYREF` is lent (design D6):
    /// a resizable one, and an array parameter (`param`), which may stand for a resizable array of the caller.
    pub fn lends(self, param: bool) -> bool {
        match self {
            Sizing::Old => false,
            Sizing::Fixed => param,
            Sizing::Resizable => true,
        }
    }
}

/// Where an [`StmtKind::Allocate`] runs (design D1 of `m4-names-implicit-arrays`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    /// A statement of its own.
    None,
    /// The first part of the statement that follows it.
    First,
    /// Part of the statement that follows it, just before its part `n`, as the old compiler writes it: the `n`-th
    /// item of a `PRINT`, `PRINT #` or `WRITE` (`PrintItem::Zone`s counted), of a `PRINT USING` its items before
    /// `USING`, then the format, then the values, the `n`-th target of `READ`, `INPUT` or `LINE INPUT` (measured,
    /// `verification\v24_x264`, `x265`).
    Before(usize),
}

/// What an [`StmtKind::Allocate`] does with an array that is allocated already (design D4 of
/// `m2-defxxx-common-arrays`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AllocMode {
    /// `DIM`: raises error 10 and leaves the array as it is.
    Dim,
    /// `REDIM`: new bounds and new elements.
    Redim,
    /// `REDIM _PRESERVE`: new bounds; the elements keep their values by flat position, as many as the smaller of
    /// the old and the new number of elements.
    Preserve,
    /// `REDIM _RETAIN`: new bounds; the elements whose indexes lie within both the old and the new bounds of every
    /// dimension keep their values at the same indexes (design D1 of `m3-redim-retain`).
    Retain,
}

impl AllocMode {
    /// The mode keeps some of the elements of an allocated array: `_PRESERVE` or `_RETAIN`.
    pub fn keeps_elements(self) -> bool {
        matches!(self, AllocMode::Preserve | AllocMode::Retain)
    }
}

/// A variable: a name plus a type (design D5), and its storage. An array is a variable with a shape other than
/// [`Shape::Scalar`]; its `ty` is the type of its elements. Arrays and scalars of the same name and type are
/// different variables.
#[derive(Clone, Debug, PartialEq)]
pub struct Var {
    /// The name without suffix, in upper case.
    pub name: String,
    pub ty: Ty,
    pub storage: Storage,
    pub shape: Shape,
    /// A variable or array that a `VARPTR`, `VARSEG`, `SADD` or `VARPTR$` of the program names, or that is passed to
    /// a parameter so named: it lives in libqb's conventional memory, where `DEF SEG` with `PEEK`, `POKE`, `BLOAD`
    /// and `BSAVE` reach it (design D4 of `m3-get-put-bload`, D1 of `m4-memory-records`, D1 and D2 of
    /// `qbasic-testcases`). A procedure's local one is allocated there on each call. A parameter so flagged has
    /// every argument there: the caller's variable or array, or for a value a slot of the call site
    /// ([`Arg::Temp`]). Never one of `_BIT` elements.
    pub conventional: bool,
    /// Made by its first use, not by a declaration (`DIM`, `REDIM`, `STATIC`, `SHARED`, `COMMON`, a parameter or a
    /// FUNCTION's result): a scalar or an array used without `DIM` (`used-once`, design D4 of `lints`).
    pub implicit: bool,
    /// 0, but for the second and later variable that one procedure, or the module level, declares under a name: 1,
    /// 2, … It keeps their C++ names apart. In the edition `next` each block may declare one; in `qb64pe` only the
    /// `FOR` lines do, counted by name and type (design 8 of `declare-with-value`).
    pub instance: u32,
    /// Whether the array may be given other bounds.
    pub sizing: Sizing,
}

/// The variable's [`Shape`], asked through the variable.
impl Var {
    pub fn is_array(&self) -> bool {
        self.shape.is_array()
    }

    /// See [`Shape::dim_count`]: `None` for a scalar too.
    pub fn dim_count(&self) -> Option<usize> {
        self.shape.dim_count()
    }

    /// See [`Shape::bounds`]: empty for anything but a static array.
    pub fn bounds(&self) -> &[(i64, i64)] {
        self.shape.bounds()
    }
}

/// An array that is named as a whole: by an element of it, by `LBOUND` and `UBOUND`, by `ERASE`, or as an array
/// argument (design D8 of `m2-defxxx-common-arrays`).
#[derive(Clone, Debug, PartialEq)]
pub enum ArrayRef {
    /// An array variable.
    Var(VarId),
    /// A member array of a place of a user type (`t.v`, `a(1).v`, `x(0).n(1).q`): its bounds are its member's
    /// ([`Member::bounds`]) and its elements lie in the value of `base`.
    Member { base: Box<Place>, member: MemberId },
}

impl ArrayRef {
    /// The array variable, when it is one.
    pub fn var(&self) -> Option<VarId> {
        match self {
            ArrayRef::Var(v) => Some(*v),
            ArrayRef::Member { .. } => None,
        }
    }

    /// The variable the array is, or is part of ([`Place::root`]).
    pub fn root(&self) -> Option<VarId> {
        match self {
            ArrayRef::Var(v) => Some(*v),
            ArrayRef::Member { base, .. } => base.root(),
        }
    }

    /// Whether finding the array may raise an error: the place a member array is part of may be an element.
    pub fn may_raise(&self) -> bool {
        match self {
            ArrayRef::Var(_) => false,
            ArrayRef::Member { base, .. } => base.may_raise(),
        }
    }

    /// The indexes on the way to the array, outermost element first.
    pub fn indexes(&self) -> Vec<&Expr> {
        match self {
            ArrayRef::Var(_) => Vec::new(),
            ArrayRef::Member { base, .. } => base.indexes(),
        }
    }

    /// Whether the array lies in an item of a list or a map ([`Place::has_item`]).
    pub fn has_item(&self) -> bool {
        match self {
            ArrayRef::Var(_) => false,
            ArrayRef::Member { base, .. } => base.has_item(),
        }
    }

    /// Whether the array lies in a shared record ([`Place::in_record`]).
    pub fn in_record(&self) -> bool {
        match self {
            ArrayRef::Var(_) => false,
            ArrayRef::Member { base, .. } => base.in_record(),
        }
    }
}

/// Where a value is read from and stored to (design D5 of `m2-arrays-and-types`, D8 of
/// `m2-defxxx-common-arrays`). `x(0).n(1).q(2)` is one place: element 2 of member `q` of element 1 of member `n`
/// of element 0 of `x`.
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// A scalar variable.
    Var(VarId),
    /// An element of an array: one index per dimension, each already converted to `_INTEGER64`. An index outside
    /// its dimension's bounds raises error 9. With no index, the whole array `a()` taken as a value or a variable:
    /// its first element in memory, unchecked (design D4 of `m4-line-numbers-whole-arrays`).
    Element { array: ArrayRef, index: Vec<Expr> },
    /// A member of a place whose type is a user type; never a member array, which is named only as an
    /// [`ArrayRef::Member`].
    Member { base: Box<Place>, member: MemberId },
    /// An item of a place whose type is a list (design D5 of `lists-and-maps`): `key` is the index, converted to
    /// `_INTEGER64`. An index below 0 or at or above the count raises error 9.
    Item { base: Box<Place>, key: Box<Expr> },
    /// A field of the shared record the value `record` refers to (design D5 of `ref-type`); `record` is of a type
    /// [`Ty::Ref`]. A record that is `NOTHING` raises error 91. The place lies in the record, not in the variable
    /// the reference was read from.
    Field { record: Box<Expr>, field: FieldId },
}

impl Place {
    /// The array variable whose element the place is, or lies in.
    pub fn element_of(&self) -> Option<VarId> {
        match self {
            Place::Element {
                array: ArrayRef::Var(v),
                ..
            } => Some(*v),
            Place::Element {
                array: ArrayRef::Member { base, .. },
                ..
            }
            | Place::Member { base, .. }
            | Place::Item { base, .. } => base.element_of(),
            Place::Var(_) | Place::Field { .. } => None,
        }
    }

    /// Whether the place lies in a value of a user type: a member, or an element of a member array.
    pub fn in_member(&self) -> bool {
        matches!(
            self,
            Place::Member { .. }
                | Place::Element {
                    array: ArrayRef::Member { .. },
                    ..
                }
        )
    }

    /// Whether finding the place may raise an error: an element's indexes are checked, a member's base may be an
    /// element.
    pub fn may_raise(&self) -> bool {
        match self {
            Place::Var(_) => false,
            Place::Element { .. } | Place::Item { .. } | Place::Field { .. } => true,
            Place::Member { base, .. } => base.may_raise(),
        }
    }

    /// The variable the place is part of; none for a place in a shared record, which is no variable's.
    pub fn root(&self) -> Option<VarId> {
        match self {
            Place::Var(v) => Some(*v),
            Place::Element { array, .. } => array.root(),
            Place::Member { base, .. } | Place::Item { base, .. } => base.root(),
            Place::Field { .. } => None,
        }
    }

    /// Whether the place lies in a shared record (`c.name`, `c.place.x`, `c.roads[0]`), which the program may stop
    /// using at any time: its address is never given out.
    pub fn in_record(&self) -> bool {
        match self {
            Place::Var(_) => false,
            Place::Field { .. } => true,
            Place::Element { array, .. } => array.in_record(),
            Place::Member { base, .. } | Place::Item { base, .. } => base.in_record(),
        }
    }

    /// Whether an element lies on the way to the place (`a(i).m`, `a(i)`, `t.v(i)`).
    pub fn has_element(&self) -> bool {
        match self {
            Place::Var(_) | Place::Field { .. } => false,
            Place::Element { .. } => true,
            Place::Member { base, .. } | Place::Item { base, .. } => base.has_element(),
        }
    }

    /// Whether an item of a list or a map lies on the way to the place (`names[0]`, `people[0].age`,
    /// `rows(1)[0]`): it lives in the list's memory, which may move when the list changes (design D11 of
    /// `lists-and-maps`). A field of a record that an item refers to (`cities[0].name`) lies in the record, which
    /// does not move.
    pub fn has_item(&self) -> bool {
        match self {
            Place::Var(_) | Place::Field { .. } => false,
            Place::Item { .. } => true,
            Place::Element { array, .. } => array.has_item(),
            Place::Member { base, .. } => base.has_item(),
        }
    }

    /// The values evaluated on the way to the place, outermost first: the indexes, a list's among them, and the
    /// reference a field is read through.
    pub fn indexes(&self) -> Vec<&Expr> {
        match self {
            Place::Var(_) => Vec::new(),
            Place::Element { array, index } => {
                let mut all = array.indexes();
                all.extend(index);
                all
            }
            Place::Member { base, .. } => base.indexes(),
            Place::Item { base, key } => {
                let mut all = base.indexes();
                all.push(key);
                all
            }
            Place::Field { record, .. } => vec![record],
        }
    }

    /// Whether finding the place calls a SUB or FUNCTION of the program: one of its indexes does.
    pub fn calls_procedure(&self) -> bool {
        self.indexes().iter().any(|i| i.calls_procedure())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcKind {
    Sub,
    /// A FUNCTION with its result type (its suffix, or SINGLE).
    Function(Ty),
}

/// A SUB or FUNCTION.
#[derive(Clone, Debug, PartialEq)]
pub struct Proc {
    /// The name without suffix, in upper case.
    pub name: String,
    pub kind: ProcKind,
    /// One variable per parameter, in order.
    pub params: Vec<VarId>,
    /// The FUNCTION's result variable.
    pub result: Option<VarId>,
    /// A FUNCTION whose header gives its result after `RETURNS` (OpenSpec change `return-value`).
    pub returns: bool,
    /// A FUNCTION's results after the first, which are the last of `params`: hidden parameters passed by
    /// reference, each set by the FUNCTION's `RETURN a, b` (OpenSpec change `return-value`, design 7).
    pub hidden_results: usize,
    /// The procedure's file has the extension `PARAMS` on: each argument whose parameter is not `BYREF` is a copy
    /// (OpenSpec change `parameter-passing`, design 5 and 8).
    pub copies: bool,
    /// Per parameter written: whether it is `BYREF`. Shorter than `params` when the header has an error part way.
    pub byref: Vec<bool>,
    /// The parameters copied on entry (design 5 of `parameter-passing`): each the hidden parameter the caller's
    /// value is passed to, and the variable of the parameter's name that the body uses, a local that the
    /// procedure's first statements copy that value into.
    pub copied: Vec<(VarId, VarId)>,
    pub stmts: Vec<Stmt>,
    /// The file and 1-based source line of the header, and of the closing `END SUB`/`END FUNCTION`, which may be in
    /// another file (an included file can close a procedure the including file opened, `include_cross_ok.bas`).
    pub file: FileId,
    pub line: u32,
    pub end_file: FileId,
    pub end_line: u32,
    /// A procedure declared in a `DECLARE LIBRARY` block (design D1 of `m3-declare-library`): its C function. It has
    /// no statements.
    pub external: Option<External>,
}

/// The C function behind a procedure of a `DECLARE LIBRARY` block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct External {
    pub library: LibraryId,
    /// The `ALIAS` text (a C or C++ name, `hns::twice`), else the procedure's name as written without its suffix,
    /// in its own letter case (measured, `verification\v37_x31`).
    pub c_name: String,
    /// Per parameter: written `BYVAL`.
    pub byval: Vec<bool>,
    /// Where the declaration stands, for `$ERRORLOCATION:ON` when a `DYNAMIC` library has no such function
    /// (error 260): the `SUB` or `FUNCTION` line's statement.
    pub at: Track,
}

/// A place the old compiler names to `error_track_line` outside a statement's code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Track {
    pub file: FileId,
    pub line: u32,
    /// In an included file, the line of the main file that `_ERRORLINE` gives ([`Stmt::include_line`]).
    pub include_line: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LibraryId(pub u32);

/// A `DECLARE [STATIC|DYNAMIC|CUSTOMTYPE] LIBRARY` block (design D1 of `m3-declare-library`). `sema` reads no file:
/// finding the libraries is the driver's work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Library {
    pub kind: LibraryKind,
    /// The names as written, without the empty ones: a block with no name or `""` has none (measured,
    /// `verification\v37_a`, `x27`).
    pub names: Vec<LibraryName>,
    /// The block's header line; its file is the one the block stands in, whose folder a header is also looked for
    /// from.
    pub span: Span,
    /// The header's statement, for `$ERRORLOCATION:ON` when a `DYNAMIC` library cannot be loaded (error 259).
    pub at: Track,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryKind {
    Plain,
    Static,
    Dynamic,
    Customtype,
    /// Not a block: the OpenGL routines of a program with `SUB _GL` (design D3 of `m4-sub-gl`), which libqb's
    /// `gl_helper_code.h` declares; no name, no header, no prototype.
    OpenGl,
}

/// A library name of a block: the text between the quotes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryName {
    /// Taken as UTF-8; a byte that is no UTF-8 is shown as `show_bytes` shows it.
    pub text: String,
    pub span: Span,
}

/// How an argument is passed to a procedure (design D4).
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    /// The place itself (a variable, an element, a member): the procedure's assignments to the parameter change it.
    /// A parameter of a user type takes nothing else: a place of exactly its type (design D9 of
    /// `m2-defxxx-common-arrays`).
    Ref(Place),
    /// A fresh copy of a value, already converted to the parameter's type; changes to it are lost. The number is
    /// that of the variables made before it: to a parameter in conventional memory (a number, not a string) the
    /// copy is a slot there, allocated once per run of the body among its variables in that order, as the old
    /// compiler allocates its `passN` (design D2 of `qbasic-testcases`; measured, `verification\v61_p4`, `p8`).
    Temp(Expr, u32),
    /// An item of a list or map, by reference (design D8 of `lists-and-maps`): the item is copied into a block of
    /// its own, the procedure gets that, and the copy is stored back through the same index or key after the call,
    /// unless an error is pending. A missing index or key raises error 9 before the call, and the procedure is not
    /// entered. The item's type is the parameter's exactly, as for `Ref`.
    Item(Place),
    /// A whole array, to an array parameter: the procedure works on this array (design D6 of
    /// `m2-defxxx-common-arrays`). Its element type has the parameter's kind and width; signedness is not
    /// compared. A member array is passed as a static array with its member's bounds (measured,
    /// `verification\v24_x315`): its place is found once, where the argument stands, and an index outside its
    /// bounds on the way raises error 9, so that the procedure is not entered.
    Array(ArrayRef),
    /// To a `BYVAL` parameter of a library procedure: the value converted to the parameter's type as for an
    /// assignment (measured, `verification\v37_b`, `v37_c`).
    Value(Expr),
    /// To a `BYVAL` parameter of a library procedure: an argument written `0`, `(0)`, `0&` or as a `CONST` whose
    /// value is 0, which the old compiler writes C++ `NULL` (`qb64pe.bas` 12307, 21954; measured,
    /// `verification\v37_c`, `x56`–`x61`). `1 - 1` is not one (`x57`). Decided here, where the argument's text is
    /// known, not from a folded value.
    Null,
}

impl Arg {
    /// The array variable whose element the argument is, or lies in; none for a value, an item of a list and a record.
    pub fn element_of(&self) -> Option<VarId> {
        match self {
            Arg::Ref(place) if !place.has_item() => place.element_of(),
            Arg::Array(ArrayRef::Member { base, .. }) if !base.has_item() => base.element_of(),
            Arg::Ref(_) | Arg::Item(_) | Arg::Temp(..) | Arg::Value(_) | Arg::Array(_) | Arg::Null => None,
        }
    }

    /// The variable a place or array argument is, or is part of; none for a value.
    pub fn root(&self) -> Option<VarId> {
        match self {
            Arg::Ref(place) | Arg::Item(place) => place.root(),
            Arg::Array(array) => array.root(),
            Arg::Temp(..) | Arg::Value(_) | Arg::Null => None,
        }
    }
}

/// An argument of `CALL ABSOLUTE`, as the old compiler passes it (`qb64pe.bas` 10687–10766; measured,
/// `verification\v61_c2`–`c4`).
#[derive(Clone, Debug, PartialEq)]
pub enum AbsArg {
    /// A variable, element or member: its `VARPTR` ([`ExprKind::Address`]), which puts its variable in
    /// conventional memory.
    Address(Expr),
    /// Any other value, converted to `SINGLE` (from `SINGLE`), `DOUBLE` (from another float) or `_INTEGER64`: its
    /// offset in a slot in conventional memory, placed among the body's variables as [`Arg::Temp`]'s is.
    Value(Expr, u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvKind {
    /// Exact: integer to a wider integer, float to a wider float.
    Widen,
    /// Integer to a narrower integer: keeps the low bits, no error.
    Truncate,
    /// Float to integer, half to even. To LONG (32 bits) only from SINGLE; otherwise to `_INTEGER64`.
    RoundEven,
    /// To the nearest value of a float type: integer to float, or float to a narrower float.
    Nearest,
    /// `_CAST(type, value)`: the C++ cast `((ctype)(value))` from any number to any number, a float truncated toward
    /// zero (design D2 of `m4-builtins-param-types`). Never folded: a float constant out of the integer's range is
    /// undefined in C++, and the value is the one g++ gives, as in the old compiler.
    Cast,
    /// A string's value as a temporary string of its own, its text taken where it stands: a string in braces of an
    /// interpolated string (OpenSpec change `string-interpolation`, design 8). A later part that changes the
    /// variable does not change the text taken, and it is a value, never the variable itself, so no procedure or
    /// statement can change the variable through it. From a string of either kind to `STRING`.
    Copy,
    /// Integer to integer in the edition `next`: the value, or error 6 and 0 when the believed type ([`Expr::qb`]) does
    /// not hold it (OpenSpec change `next-numbers`, design D4).
    Fit,
    /// [`ConvKind::Fit`] for a slot of a built-in that takes a color: any value that a `LONG` or an `_UNSIGNED LONG`
    /// holds, as its 32 bits.
    FitColor,
    /// Float to integer in the edition `next`, where the program asks for it: the value rounded half to even (`CINT`,
    /// `CLNG`, `_ROUND`), or error 6 and 0 when the type does not hold it.
    RoundFit,
    /// [`ConvKind::RoundFit`], rounded down (`INT`).
    FloorFit,
    /// [`ConvKind::RoundFit`], rounded up (`_CEIL`).
    CeilFit,
    /// [`ConvKind::RoundFit`], the fraction dropped (`FIX`).
    ChopFit,
    /// Float to the same or another float type in the edition `next`, where the value is used: the nearest value, or error
    /// 6 and 0 when that is infinite or no number.
    Finite,
}

impl ConvKind {
    /// Whether the conversion itself may raise an error.
    pub fn may_raise(self) -> bool {
        match self {
            ConvKind::Fit
            | ConvKind::FitColor
            | ConvKind::RoundFit
            | ConvKind::FloorFit
            | ConvKind::CeilFit
            | ConvKind::ChopFit
            | ConvKind::Finite => true,
            ConvKind::Widen
            | ConvKind::Truncate
            | ConvKind::RoundEven
            | ConvKind::Nearest
            | ConvKind::Cast
            | ConvKind::Copy => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    /// `=`, `<>`, `<`, `>`, `<=`, `>=`: -1 or 0, typed LONG.
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    /// Bit by bit on integers.
    And,
    Or,
    Xor,
    Eqv,
    Imp,
    /// `_ANDALSO`, `_ORELSE`: -1 or 0; the right operand is evaluated only when the left one does not decide.
    AndAlso,
    OrElse,
    /// `\`: integer division truncating toward zero; a divisor of 0 raises error 11.
    IDiv,
    /// `MOD`: remainder with the sign of the dividend; a divisor of 0 raises error 11.
    Mod,
    /// `^`: computed in `_FLOAT`; a negative base with a non-integer exponent raises error 5.
    Pow,
}

impl BinOp {
    /// The six comparisons.
    pub fn is_comparison(self) -> bool {
        match self {
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge => true,
            BinOp::Add
            | BinOp::Sub
            | BinOp::Mul
            | BinOp::Div
            | BinOp::And
            | BinOp::Or
            | BinOp::Xor
            | BinOp::Eqv
            | BinOp::Imp
            | BinOp::AndAlso
            | BinOp::OrElse
            | BinOp::IDiv
            | BinOp::Mod
            | BinOp::Pow => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    /// Unary minus.
    Neg,
    /// `NOT`: bit by bit.
    Not,
    /// `_NEGATE`: -1 for 0, else 0; typed LONG.
    Negate,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub span: Span,
    /// The type the value is computed and held in.
    pub ty: Ty,
    /// The type the old compiler believes the value has.
    pub qb: Ty,
    pub kind: ExprKind,
}

impl Expr {
    /// Whether evaluating the expression calls a SUB or FUNCTION of the program.
    pub fn calls_procedure(&self) -> bool {
        let in_place = |p: &Place| p.calls_procedure();
        match &self.kind {
            ExprKind::CallProc { .. } => true,
            ExprKind::Int(_)
            | ExprKind::Float(_)
            | ExprKind::Str(_)
            | ExprKind::Address {
                word: AddressWord::VarSeg,
                ..
            }
            | ExprKind::ArrayBytes(_)
            | ExprKind::Allocated(_) => false,
            ExprKind::Load(place) => in_place(place),
            ExprKind::Bound { dim, .. } => dim.as_deref().is_some_and(Expr::calls_procedure),
            ExprKind::Block { index, .. } => index.iter().any(Expr::calls_procedure),
            ExprKind::Address { of, .. } => in_place(of),
            ExprKind::Convert { from, .. }
            | ExprKind::Unary { operand: from, .. }
            | ExprKind::EnumLookup { arg: from, .. } => from.calls_procedure(),
            ExprKind::Text { text, at, .. } => {
                text.calls_procedure() || at.as_deref().is_some_and(Expr::calls_procedure)
            }
            ExprKind::Binary { lhs, rhs, .. } | ExprKind::Concat(lhs, rhs) | ExprKind::StrCompare { lhs, rhs, .. } => {
                lhs.calls_procedure() || rhs.calls_procedure()
            }
            ExprKind::Choice { condition, then, else_ } => {
                condition.calls_procedure() || then.calls_procedure() || else_.calls_procedure()
            }
            ExprKind::Call { args, .. } => args.iter().flatten().any(Expr::calls_procedure),
            ExprKind::MemOf { of, .. } | ExprKind::AddressOf(of) => of.indexes().iter().any(|i| i.calls_procedure()),
            ExprKind::MemAt { offset, size } => offset.calls_procedure() || size.calls_procedure(),
            ExprKind::MemRead { block, offset, .. } => {
                block.indexes().iter().any(|i| i.calls_procedure()) || offset.calls_procedure()
            }
            ExprKind::CollOp { place, args, .. } => in_place(place) || args.iter().any(Expr::calls_procedure),
            ExprKind::ListLit { items, .. } => items.iter().any(Expr::calls_procedure),
            ExprKind::Nothing => false,
            ExprKind::New { fields, .. } => fields.iter().any(|(_, v)| v.calls_procedure()),
            ExprKind::RefCompare { lhs, rhs, .. } => lhs.calls_procedure() || rhs.calls_procedure(),
            ExprKind::Record(from) => from.calls_procedure(),
        }
    }
}

/// The function of an [`ExprKind::Address`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressWord {
    /// `VARPTR`: the place's offset.
    VarPtr,
    /// `VARSEG`: the segment the place lies in.
    VarSeg,
    /// `SADD`: the offset of a variable-length string's characters.
    Sadd,
    /// `VARPTR$`: a type byte and the offset, as a string of three bytes.
    VarPtrStr,
}

impl AddressWord {
    /// The function's name as the program writes it.
    pub fn name(self) -> &'static str {
        match self {
            AddressWord::VarPtr => "VARPTR",
            AddressWord::VarSeg => "VARSEG",
            AddressWord::Sadd => "SADD",
            AddressWord::VarPtrStr => "VARPTR$",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExprKind {
    Int(i64),
    /// Decimal text in C form, see [`literal::NumLit::Float`].
    Float(String),
    Str(Vec<u8>),
    /// The value of a place; never of a user type (a whole `TYPE` value is not a value, measured).
    Load(Place),
    /// `LBOUND` (`upper` false) or `UBOUND` of an array: a dimension's bound, typed `_INTEGER64` (measured). `dim`
    /// is LONG; absent for the first dimension. A dimension outside 1 to the number of dimensions raises error 9.
    ///
    /// Of a member array the bound is its member's, known when compiling: **the place the array is part of is
    /// not found**, so its indexes are not evaluated and one outside its bounds raises nothing (measured,
    /// `verification\v24_x311`: `UBOUND(a(f(1)).v)` does not call `f`, `LBOUND(a(9).v)` raises no error).
    Bound {
        upper: bool,
        array: ArrayRef,
        dim: Option<Box<Expr>>,
    },
    /// `VARPTR`, `VARSEG`, `SADD` or `VARPTR$` of a place of the main module whose variable lives in libqb's
    /// conventional memory ([`Var::conventional`]; design D2 and D3 of `m4-memory-records`): typed `_INTEGER64`,
    /// `VARPTR$` a string.
    ///
    /// `VARPTR` of an element is its flat position, bounds check included, times the size of an element (measured,
    /// `verification\v28_d_varptr_index`: an index outside the bounds raises error 9 and gives 0), plus a member's
    /// offset; of a variable, or a member of one, its offset in the block. `VARSEG` names no index: of an array,
    /// other than one of strings, `of` is the whole array (`a()`; the old compiler does not evaluate the index:
    /// a FUNCTION in it is not called, an index outside the bounds raises nothing), of anything else the variable.
    Address {
        word: AddressWord,
        of: Place,
    },
    /// The bytes of a numeric array from an element (the first, for a whole array `a()`) to its end, as a
    /// function's [`builtins::Slot::Block`]: the array of `_UCHARPOS` (`qb64pe.bas` 20903; design D1 of
    /// `m3-images-fonts-mouse`). No value: it stands only as that argument, typed as the array's elements.
    Block {
        array: VarId,
        index: Vec<Expr>,
    },
    Convert {
        how: ConvKind,
        from: Box<Expr>,
    },
    /// Both operands have the same type: the node's `ty`, except for comparisons, `_ANDALSO` and `_ORELSE`, whose
    /// operands share a type of their own and whose node is LONG. Integer overflow wraps.
    ///
    /// In the edition `next` an operator on whole numbers may have one signed and one `_UNSIGNED _INTEGER64` operand, and
    /// works on their true values. `checked` says that the result may not fit the node's type: it is then error 6, and 0
    /// (OpenSpec change `next-numbers`, design D4).
    Binary {
        op: BinOp,
        checked: bool,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    /// The operand has the node's `ty`, except for `_NEGATE`, whose node is LONG.
    Unary {
        op: UnOp,
        operand: Box<Expr>,
    },
    Concat(Box<Expr>, Box<Expr>),
    /// A lookup in the members of the enum `id` (design D8 of `extensions-switch-enum`): the code generator writes
    /// the enum's table of values and names and calls a helper of `enum_rt.h` over it. Where `op` raises error 5 it
    /// gives the member of value 0, or an empty string, as `ASC("")` and `CHR$(-1)` do.
    EnumLookup {
        id: EnumId,
        op: EnumOp,
        arg: Box<Expr>,
    },
    /// A question about the characters of the string `text` (OpenSpec change `utf8-strings`, design D4): the
    /// loop over a string's characters. `at` is the byte position of [`TextOp::Code`] and [`TextOp::Length`], a
    /// `LONG`; none for [`TextOp::Count`]. Typed `LONG`; raises no error.
    Text {
        op: TextOp,
        text: Box<Expr>,
        at: Option<Box<Expr>>,
    },
    /// A comparison (`op` is one of the six) of two strings, byte by byte: -1 or 0, typed LONG.
    StrCompare {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    /// `_IIF(condition, then, else_)`: the condition is evaluated, and then **only the part it chooses** (`then`
    /// when it is not zero). The condition is an integer of any type (a float is already rounded half to even).
    /// The parts are both strings, and the node is a string, or both numbers as they are, of any two types: the
    /// node's `ty` is their own when it is one type, else C's common type of the two (`ops::held`), which the part
    /// chosen is converted to; its `qb` is `ops::widest` of what they are believed (design D6 of
    /// `m3-console-files`; measured, `verification\v30_g_iif_min_max`, `v30_result_types.txt`).
    Choice {
        condition: Box<Expr>,
        then: Box<Expr>,
        else_: Box<Expr>,
    },
    /// A built-in function call; one slot per table argument, `None` for an absent optional argument. Each
    /// present argument is already converted to the slot's type.
    Call {
        builtin: BuiltinId,
        args: Vec<Option<Expr>>,
    },
    /// A FUNCTION call; one argument per parameter. Its `ty` and `qb` are the function's type (measured: printed
    /// with the function's type, not as an integer operation).
    CallProc {
        proc: ProcId,
        args: Vec<Arg>,
    },
    /// `_MEM(reference)` (`element` false) or `_MEMELEMENT(reference)`: the block of a place or of an array, typed
    /// `_MEM` (design D3 of `m3-mem`). Its address, size, type value, element size and lock follow the old
    /// compiler's rule for the kind of reference (`qb64pe.bas` 22406–23038; measured, `verification\v32_a_blocks`,
    /// the change's design D3 has one line per kind). The reference is found as a place is: an index outside its
    /// bounds raises error 9 and counts as the first element. **An index is evaluated twice** (for the address
    /// and for the size), as the old compiler writes it. Stands only as the value stored into a `_MEM` place.
    MemOf {
        of: Reference,
        element: bool,
        /// A whole array parameter of numbers or fixed-length strings that nothing above the `_MEM` has given its
        /// number of dimensions: the old compiler takes the lock from slot 0 of the descriptor here, this one from
        /// the array's own (`DIVERGENCES-QB64PE.md` D-016). Read only by the run-time trace of divergences.
        lock_slot0: bool,
    },
    /// `_MEM(offset, size)`: a block of `size` bytes at `offset`, both `_OFFSET` values, typed `_MEM`. A negative
    /// size raises error 301 (not trapped) and gives a block of 0 bytes. Stands only as the value stored into a
    /// `_MEM` place.
    MemAt {
        offset: Box<Expr>,
        size: Box<Expr>,
    },
    /// `_OFFSET(reference)`: the address of a place, of the characters of a string, or of an array's first
    /// element, typed `_UNSIGNED _OFFSET` (design D6 of `m3-mem`). The reference is found as for [`ExprKind::MemOf`].
    AddressOf(Reference),
    /// `_MEMGET(block, offset, type)` (design D4 of `m3-mem`): the value of type `of` at `offset` (an `_OFFSET`)
    /// of the block, a place of type `_MEM`. The runtime checks the block: one never set raises error 309, one
    /// freed 308, a region beyond the block 300 (none trapped), and the value is then read from zero bytes. The
    /// node is typed `of`, a fixed-length string's as a `STRING`; a value of a user type stands only as the value
    /// stored into a place of that type.
    MemRead {
        block: Place,
        offset: Box<Expr>,
        of: Ty,
    },
    /// `LEN(a())` of an array variable (design D5 of `m4-names-arrays`): the bytes of all its elements, 0 while a
    /// dynamic array is not allocated, typed LONG. It reads the array's descriptor only and raises nothing.
    ArrayBytes(VarId),
    /// Whether an array variable is allocated, -1 or 0, typed LONG (OpenSpec change `parameter-passing`): the
    /// test before a copied array parameter is copied. Made by `sema` only, never from the program's text. It
    /// reads the array's descriptor only and raises nothing.
    Allocated(VarId),
    /// An operation of a list or a map that gives a value (`names.Count`, `names.Find("a")`; design D6 of
    /// `lists-and-maps`): `place` is of type `Ty::List` or `Ty::Map`, and each argument is already converted to
    /// its parameter's type (an index to `_INTEGER64`, a value to the item's type).
    CollOp {
        place: Box<Place>,
        op: CollOp,
        args: Vec<Expr>,
    },
    /// A list literal (`[1, 2]`, `[]`; design D16 of `lists-and-maps`): a new list of the list type `list`, its
    /// items in order, each already converted to the item's type. Its type is the list type, from where it stands.
    ListLit {
        list: ListId,
        items: Vec<Expr>,
    },
    /// `NOTHING`, the reference to no record. Its type is [`Ty::Nothing`] until the place that takes it gives it
    /// its own.
    Nothing,
    /// `NEW City(name = "Richmond")`: a new record of the shared type `id` and a reference to it. `fields` holds
    /// the fields given, in the order written, each value converted to its field's type; any other field starts at
    /// its zero value.
    New {
        id: RefId,
        fields: Vec<(FieldId, Expr)>,
    },
    /// `=` or `<>` of two references, one of which may be `NOTHING`: whether they refer to the same record, -1 or
    /// 0, typed LONG.
    RefCompare {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    /// A value of a type `OR NOTHING` where a record must be: a tested value, which the pass of design D9 of
    /// `ref-type` checks. `NOTHING` raises error 91.
    Record(Box<Expr>),
}

/// What `_MEMPUT` writes or `_MEMFILL` fills with (design D4 of `m3-mem`).
#[derive(Clone, Debug, PartialEq)]
pub enum MemValue {
    /// `value AS type`: a number converted to the numeric type `ty` as a store into a variable of it converts it.
    Typed { value: Expr, ty: Ty },
    /// A variable, element, member, whole array or whole member array: its bytes, as many as it has (of a
    /// variable-length string its characters, as many as it holds then).
    Bytes(Reference),
    /// A string that is no variable: its characters.
    Str(Expr),
}

/// What `_MEM`, `_MEMELEMENT` and `_OFFSET` name (design D3 of `m3-mem`): a variable, element or member, or an
/// array as a whole, an array variable (`a()`) or a member array (`t.v()`, also written `t.v`).
#[derive(Clone, Debug, PartialEq)]
pub enum Reference {
    Place(Place),
    Array(ArrayRef),
}

impl Reference {
    /// The variable the reference is, or is part of ([`Place::root`]).
    pub fn root(&self) -> Option<VarId> {
        match self {
            Reference::Place(p) => p.root(),
            Reference::Array(a) => a.root(),
        }
    }

    /// The indexes on the way to the reference, outermost element first.
    pub fn indexes(&self) -> Vec<&Expr> {
        match self {
            Reference::Place(p) => p.indexes(),
            Reference::Array(a) => a.indexes(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PrintItem {
    /// A string expression.
    Str(Expr),
    /// A numeric expression, converted to its believed type: printed as `STR$` and one space.
    Num(Expr),
    /// `,`: move to the next print zone.
    Zone,
}

/// Where a `PRINT` sends its text ([`StmtKind::Print`], [`StmtKind::PrintUsing`]).
#[derive(Clone, Debug, PartialEq)]
pub enum PrintTo {
    /// `PRINT`: the program's destination of text, the console or the window.
    Screen,
    /// `PRINT #n,`: file `n`, already converted to LONG.
    File(Expr),
    /// `LPRINT`: the printer (design D8 of `m3-console-files`). No test runs it.
    Printer,
}

/// A value of a `PRINT USING` ([`StmtKind::PrintUsing`]), which goes to the next field of the format.
#[derive(Clone, Debug, PartialEq)]
pub enum UsingValue {
    /// A string, for a string field.
    Str(Expr),
    /// A number, for a number field, formatted as a value of type `as_`: SINGLE, DOUBLE or `_FLOAT` for a value
    /// believed one (the type gives the letter of an exponent), `_UNSIGNED _INTEGER64` for an unsigned integer of
    /// 64 bits, `_INTEGER64` for every other integer (`qb64pe.bas` 27369–27378). The value is as it is; it is
    /// converted to `as_` as an argument of that type is.
    Num { value: Expr, as_: Ty },
    /// `TAB(n)` or `SPC(n)` written as a value (the call, a string of blanks): what is formatted so far is
    /// printed, then the blanks; the place in the format is kept.
    Blanks(Expr),
}

/// Where an [`StmtKind::Input`] reads from.
#[derive(Clone, Debug, PartialEq)]
pub enum InputSource {
    /// File `n` (`INPUT #n,`), already converted to LONG.
    File(Expr),
    /// The console (standard input under `$CONSOLE:ONLY`): the prompt's bytes if one was written, whether `? ` is
    /// printed after it (no prompt, or a prompt followed by `;`), and whether the cursor stays on the line after
    /// the input (a `;` straight after `INPUT`).
    Console {
        prompt: Option<Vec<u8>>,
        question: bool,
        stay: bool,
    },
}

/// One slot of a built-in statement (design D2 of `m2-builtin-statements`): one per argument or choice of the
/// statement's template, in template order ([`builtins::stmt_slots`]).
#[derive(Clone, Debug, PartialEq)]
pub enum StmtArg {
    /// An argument, already converted to its slot's type.
    Value(Expr),
    /// A variable, element or member the statement stores into or exchanges.
    Place(Place),
    /// The bytes of an array from the element at `index` to its end; of the whole array when `index` is empty
    /// (`GET (0, 0)-(9, 9), a`, `PUT (0, 0), a(5)`). An index outside the bounds raises error 9 and counts as the
    /// first element. The index is used twice, for the address and for the number of bytes left, so it is one
    /// that reads only: no call of a SUB or FUNCTION (measured: the old compiler evaluates it twice).
    Block { array: VarId, index: Vec<Expr> },
    /// The array's place of a graphics `GET` or `PUT` that is no array of numbers (design D5 of
    /// `m4-memory-records`; the old compiler's C++ of `verification\v56_d`): the bytes from the place to the end of
    /// its variable, or of its array when it lies in one (an element of an array of fixed-length strings or of a
    /// user type, also with no index, or a member of one); of a variable-length string, or an element of an array
    /// of them, its characters. Never of a `_BIT` or of a user type that holds a `STRING`. Its indexes read only,
    /// as [`StmtArg::Block`]'s.
    Rest(Place),
    /// The bytes of one place, which `GET` on a file reads into and `PUT` writes from (design D2 of
    /// `m3-console-files`; measured, `verification\v30_d_binary`, `v30_e_random`): a number's bytes, the
    /// characters of a fixed-length string, the bytes of a value of a user type without a `STRING` in it; of a
    /// variable-length string the string itself, which is read for as many characters as it holds and written
    /// with those it holds. Never a `_BIT`. An index outside the bounds on the way raises error 9 and the first
    /// element stands in. **The place of a variable-length string is found twice by `PUT`** (for its characters
    /// and for their number, as the old compiler writes it), so a FUNCTION in its index is called twice.
    Bytes(Place),
    /// Which alternative of a choice was written, from 0 (`FOR OUTPUT` of `OPEN` is 3).
    Word(u8),
    /// An optional argument or choice left out.
    Absent,
}

/// The event of [`StmtKind::OnEvent`], its operands converted as the old compiler converts them (measured,
/// `verification\v42_b`, `v42_d`).
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// `ON TIMER([number,] seconds)`: `number` LONG (absent: timer 0), `seconds` DOUBLE.
    Timer { number: Option<Expr>, seconds: Expr },
    /// `ON KEY(key)`: `key` DOUBLE, which libqb's `int32` parameter cuts toward zero.
    Key { key: Expr },
    /// `ON STRIG(button[, controller])`: both LONG (design D4 of `m4-devices-continue-paths`; `qb64pe.bas`
    /// 7534–7700).
    Strig { button: Expr, controller: Option<Expr> },
}

/// What runs when the event is serviced.
#[derive(Clone, Debug, PartialEq)]
pub enum Handler {
    /// `GOSUB label`: a label of the main module, whatever body the statement stands in.
    Label(LabelId),
    /// A SUB with no parameter or one of an integer type, and its argument as `_INTEGER64`, evaluated when the
    /// handler is set up.
    Sub { proc: ProcId, arg: Option<Expr> },
}

/// The forms of `KEY` outside its template.
#[derive(Clone, Debug, PartialEq)]
pub enum KeyForm {
    /// `KEY ON`: show the soft keys.
    On,
    /// `KEY OFF`: hide them.
    Off,
    /// `KEY LIST`: list them.
    List,
    /// `KEY n, text$`: soft key `n` (LONG), or user key 15–25 with `CHR$(flags) + CHR$(scancode)`.
    Assign { number: Expr, text: Expr },
}

#[derive(Clone, Debug, PartialEq)]
pub enum StmtKind {
    /// A built-in statement that is one call of the runtime ([`builtins::STATEMENTS`]): the table entry of the form
    /// written and one slot per argument or choice. The arguments are evaluated in order and the call is made also
    /// after a raising argument (measured, `verification\v22_a_calls`).
    Builtin { id: BuiltinId, args: Vec<StmtArg> },
    /// `$CONSOLE:ONLY`: output and input go to the console.
    ConsoleOnly,
    /// `_MEMGET block, offset, variable` (design D4 of `m3-mem`): the variable's bytes read from the block, at
    /// `offset` (an `_OFFSET`). In order: the offset is evaluated; a block never set raises error 309, a freed one
    /// 308, a region beyond the block 300 (none trapped), and nothing is copied; otherwise the bytes are copied.
    MemGet {
        block: Place,
        offset: Expr,
        target: Reference,
    },
    /// `_MEMPUT block, offset, value` (design D4 of `m3-mem`): the value's bytes written into the block, checked
    /// as for [`StmtKind::MemGet`]; a [`MemValue::Str`] is evaluated before the offset, a typed value after the
    /// checks.
    MemPut {
        block: Place,
        offset: Expr,
        value: MemValue,
    },
    /// `_MEMFILL block, offset, bytes, value` (design D4 of `m3-mem`): `bytes` bytes of the block from `offset`
    /// (both `_OFFSET`s) filled with the value's bytes, repeated, by the runtime's `sub__memfill`: a block never set
    /// raises error 309, a freed one 308, a negative count or a value of no bytes 301, a region beyond the block
    /// 300.
    MemFill {
        block: Place,
        offset: Expr,
        bytes: Expr,
        value: MemValue,
    },
    /// An operation of a list or a map written as a statement (`names.Add "Ann"`; design D6 of `lists-and-maps`),
    /// as [`ExprKind::CollOp`]. The arguments are evaluated in order, then the operation runs unless an error is
    /// pending; an index outside its range raises error 9 and changes nothing (design D7).
    CollOp { place: Place, op: CollOp, args: Vec<Expr> },
    /// `list.ToArray a()` (`to_array`) or `list.FromArray a()` (spec `language/collections`, "A list and an
    /// array"): `array` is an array variable of one dimension whose element type is the list's item type, a
    /// dynamic one for `ToArray`. `ToArray` gives it the bounds 0 to the count less 1 as `REDIM` does and copies
    /// the items in, or releases it as `ERASE` does when the list is empty. `FromArray` replaces the list's items
    /// with the elements, lowest index first; an array that is not allocated raises error 9 and changes nothing.
    ListArray { place: Place, to_array: bool, array: VarId },
    /// A store; the value has the place's type. A user type only as the value of a built-in: a block stored
    /// into a `_MEM` place, or a value `_MEMGET` reads (design D2 and D4 of `m3-mem`); a copy between two places of
    /// a user type is a [`StmtKind::CopyWhole`]. The store rule
    /// depends on the place (design D6 of `m2-arrays-and-types`): for an element of an array variable the
    /// indexes come first, and with an error pending after them the value is not evaluated and nothing is
    /// stored. For a place reached through a member with an index on the way ([`Place::through_member`]) a
    /// number is evaluated before the indexes and a string after them (measured, `verification\v24_x313`,
    /// `x316`), and nothing is stored when an index is outside its bounds (`DIVERGENCES-QB64PE.md` D-004).
    Assign { place: Place, value: Expr },
    /// A compound assignment whose target has an index or a key that is not a constant (`a(i) += 1`, extension
    /// `OPASSIGN`; design 4 of `compound-assign`), or in the edition `next` the call of `a(i), b = F()`: each `pins` value, in order, is stored in its hidden variable,
    /// every store made also after a raising value; then the [`StmtKind::Assign`] of `place`, whose indexes read
    /// those variables, as does the read of the place in `value`. One statement, so an error is serviced and
    /// resumed after all of it.
    AssignPinned {
        pins: Vec<(VarId, Expr)>,
        place: Place,
        value: Expr,
    },
    /// `to = from` for two places of one user type (design D9 of `m2-defxxx-common-arrays`): every member is
    /// copied, a `STRING` member as a string of its own. The copy is not guarded (measured,
    /// `verification\v24_h_whole`, `v24_x210`): an index outside its bounds raises error 9 and the array's first
    /// element stands in for the element named, on either side. `to` is found before `from`; for a type that
    /// holds strings ([`holds_strings`]) both are found again for every part of the value (`v24_x306`, `x307`;
    /// the parts are the IR's, `Op::CopyWhole`).
    CopyWhole { from: Place, to: Place },
    /// A `DIM`, `REDIM` or `REDIM _PRESERVE` that runs (design D4 of `m2-defxxx-common-arrays`): gives an array
    /// its bounds and its elements, zero or empty. One lower and one upper bound per dimension, each already
    /// converted to `_INTEGER64`, evaluated in order. The array may be a static one: the statement then raises
    /// error 10 and its bounds are not evaluated. A `DIM` that declares a static array is no statement.
    ///
    /// `join`: whether it is a statement of its own or part of the statement that follows it ([`Join`]; the
    /// allocation of an array used without `DIM` below `$DYNAMIC`, which the statement that names it first
    /// does; measured, `verification\v24_x101`, `x264`, `x265`): an error it raises is then an error of that
    /// statement, so the stores of the statement are skipped by their rule and `RESUME NEXT` goes on after it.
    ///
    /// The array may be a dynamic member array (design D5 of `m3-typefields`): the place it is part of is found
    /// once, after the bounds, and not guarded (an index outside its bounds on the way raises error 9 and the
    /// member of the element at position 0 stands in; measured, `verification\v65_a2`); it is never static.
    Allocate {
        array: ArrayRef,
        bounds: Vec<(Expr, Expr)>,
        mode: AllocMode,
        join: Join,
    },
    /// `ERASE` of a static array: every element becomes zero, an empty string or NUL bytes; the bounds stay.
    ///
    /// Of a member array, by `ERASE` or by a `REDIM` with its own bounds (design D8 of
    /// `m2-defxxx-common-arrays`; measured, `verification\v24_x184`, `x188`, `x189`, `x312`): the place it is
    /// part of is found once, and the clear is not guarded: an index outside its bounds on the way raises error
    /// 9 and the member array of that array's first element is cleared, as it is after any other error the
    /// index raises.
    ///
    /// `join`: [`Join::First`] for a target of an `ERASE` or `REDIM` of several targets but the last, when one of
    /// them may raise: the targets are then parts of one statement, each cleared in turn, and an error is handled
    /// after the last (design D9 of `m4-memory-records`; measured, `verification\v24_x312`).
    Clear { array: ArrayRef, join: Join },
    /// `ERASE` of a dynamic array: its elements are released and it is not allocated afterwards. Of one that is
    /// not allocated it does nothing. The array may be a dynamic member array, whose place is found as for
    /// [`StmtKind::Allocate`]. `join` as for [`StmtKind::Clear`].
    Release { array: ArrayRef, join: Join },
    /// A `DIM` of the edition `next` that may run again (OpenSpec change `next-declarations`, design D2): the
    /// variable gets its type's first value, zero, empty or `NOTHING`. Never an array.
    Reset(VarId),
    /// `ERASE` of an array parameter: a [`StmtKind::Clear`] when the array passed is a static one, a
    /// [`StmtKind::Release`] when it is dynamic, which is known when the statement runs.
    EraseParam { array: VarId },
    /// `to() = from()`, a whole-array assignment (design D1 and D3 of `m3-whole-array-assign`; measured,
    /// `verification\v36_*`): two arrays of one element type and number of dimensions, each an array variable or a
    /// member array. `to`'s place is found before `from`'s. What runs (the checks of allocation and bounds, error
    /// 9, the copy by kind) is the IR's `Op::CopyArray`.
    CopyArray { from: ArrayRef, to: ArrayRef },
    /// `_ARRAYCOPY from(ranges) TO to(starts)` (design D1–D4 of `m3-arraycopy`; measured, `verification\v41_*`): two
    /// arrays of one element type (a number type, `_OFFSET`, `STRING * n` or `STRING`), each an array variable or
    /// a member array; `ranges` the source's, lower and upper bound per dimension (none: the whole array),
    /// `starts` the destination's, one per dimension (none: the whole array, a range then keeping its indexes);
    /// each converted to `_INTEGER64` as an index is. `from`'s place is found, then `to`'s, then every lower
    /// bound, every upper bound and every start are evaluated. What runs is the IR's `Op::ArrayCopy`.
    ArrayCopy {
        from: ArrayRef,
        to: ArrayRef,
        ranges: Vec<(Expr, Expr)>,
        starts: Vec<Expr>,
    },
    /// `PRINT`, `PRINT #n,` or `LPRINT`, by `to`.
    Print {
        to: PrintTo,
        items: Vec<PrintItem>,
        newline: bool,
    },
    /// `PRINT [#n,] [before] USING format; values` and `LPRINT … USING …` (design D1 of `m3-console-files`;
    /// measured, `verification\v30_a`–`v30_c`, `v30_x01`–`x19`; `studies\00` §5). `before` is printed first, as a
    /// `PRINT` with no line end prints it. Then the format is evaluated, once, and each value in turn is
    /// formatted by the format's next field into the statement's text; a format with values left starts again.
    /// The text is printed at the end, with a line end if `newline` (the statement's last element is no `;` or
    /// `,`). At least one value.
    ///
    /// The statement is one unit with error checks of its own: after the format and after each value an error
    /// that is pending ends it; what was formatted until then is printed with no line end, and the error stays.
    PrintUsing {
        to: PrintTo,
        before: Vec<PrintItem>,
        format: Expr,
        values: Vec<UsingValue>,
        newline: bool,
    },
    /// `FIELD [#]file, width AS string, …` (design D3 of `m3-console-files`; measured, `verification\v30_j_field`,
    /// `v30_k_field_errors`, `v30_x100`–`x132`): names parts of the record buffer of a file open `FOR RANDOM` by
    /// variable-length strings, in order from the buffer's first byte. `file` and each width are already
    /// converted to LONG; each target is a place of type `STRING`. The file number is evaluated first, then for
    /// each part the indexes of its target before its width. Each `FIELD` starts at the buffer's first byte
    /// again; the strings of an earlier one stay fields. What a field string then is (its length, what `GET`
    /// and `PUT` with no variable and `LSET` do to it) is the runtime's.
    Field { file: Expr, parts: Vec<(Place, Expr)> },
    /// `LSET target = value` (`right` false) or `RSET target = value`: the value's characters into the string
    /// at `target`, at its left or at its right, without changing its length: a shorter value is padded with
    /// blanks, a longer one cut at its end (measured, `verification\v30_l_lset_rset`, `v30_x140`–`x170`). The
    /// target is a place of type `STRING` or `STRING * n`, found before the value is evaluated; with an error
    /// pending after the value nothing is stored. A field string's part of its file's buffer is set too.
    Lset { right: bool, target: Place, value: Expr },
    /// `WRITE` to the console (`to` is `None`) or to file `to`: the items separated by commas, strings in quotes,
    /// numbers without blanks, then a line end unless the statement ends with a comma (`newline` false; measured,
    /// `verification\v22_x59`). An item is a [`PrintItem::Str`] or a [`PrintItem::Num`].
    Write {
        to: Option<Expr>,
        items: Vec<PrintItem>,
        newline: bool,
    },
    /// `INPUT` or `LINE INPUT` (`line`): reads one field per target, or one whole line into a single string target.
    /// A target is a variable, an element or a member (never of a user type, never a member of an element).
    Input {
        from: InputSource,
        line: bool,
        targets: Vec<Place>,
    },
    /// `READ target, …`: the next item of the program's data ([`Program::data`]) into each target in turn. A target
    /// is as an [`StmtKind::Input`]'s.
    Read(Vec<Place>),
    /// `RESTORE` (`None`: the next `READ` starts at the program's first item) or `RESTORE label` (at the first item
    /// after the label in file order, [`Label::data_at`]). The label may be of any body (measured,
    /// `verification\v22_c_restore`).
    Restore(Option<LabelId>),
    /// `END [code]`. The code (design D5 of `m3-asserts-debug-zlib`) is the process's exit code: a float already
    /// converted to LONG through `qbr_float_to_long`, an integer as it is.
    End(Option<Expr>),
    /// `SYSTEM [code]`: ends the program at once, without the "press any key" prompt of `END`; the code as for
    /// [`StmtKind::End`].
    System(Option<Expr>),
    /// `STOP [expression]`: ends the program as [`StmtKind::System`] without a code does, but without its test for
    /// `SUB _GL`; the expression is checked and dropped (design D5 of `m4-qb64pe-sources`; `qb64pe.bas` 9905).
    Stop,
    /// A SUB call; one argument per parameter.
    Call { proc: ProcId, args: Vec<Arg> },
    /// `CALL ABSOLUTE([argument, …] offset)` (design D3 of `qbasic-testcases`): the machine code at `offset`
    /// (`_UNSIGNED INTEGER`) in the `DEF SEG` segment, run by libqb's x86 emulator, each argument pushed as an offset
    /// in `dblock` ([`AbsArg`]).
    CallAbsolute { args: Vec<AbsArg>, offset: Expr },
    /// `EXIT SUB` / `EXIT FUNCTION`: leaves the procedure (either word leaves either kind, measured).
    Exit,
    /// `ON ERROR GOTO …`: sets, removes, keeps or brings back the program's error handler ([`ErrorHandler`]).
    OnError(ErrorHandler),
    /// `_LOGTRACE`, `_LOGINFO`, `_LOGWARN` or `_LOGERROR msg$`: an entry of the runtime's log at the level, naming
    /// the statement's file, procedure and line (design D2 of `m4-handlers-logging-checking`).
    Log { level: LogLevel, msg: Expr },
    /// `RESUME ...`: ends the running error handler.
    Resume(Resume),
    /// `ERROR n`: raises error `n`, already converted to LONG (rounded half to even). The second part is the message of
    /// `ERROR n, message$`, a string (extension `TRYCATCH`).
    Error(Expr, Option<Expr>),
    /// `RUN …` (design D5 of `m4-statements-metacommands`): the screen, colours, palette, `RND` seed, key traps and
    /// keyboard buffer reset and every variable cleared as by `CLEAR`, then the program starts again
    /// ([`RunTarget`]), as the old compiler's C++ does it (`sub_run_init`, `sub_clear`, the jump or `sub_run`).
    Run(RunTarget),
    /// `PALETTE USING array[(index)]` (design D11 of `m4-statements-metacommands`): the palette set from the
    /// elements of an `INTEGER` or `LONG` array, from that element or the array's first, by libqb's
    /// `sub_paletteusing`; `bits` is 16 or 32. The index is written twice, as for graphics `GET`, and calls no
    /// procedure.
    PaletteUsing { array: VarId, index: Vec<Expr>, bits: u8 },
    /// Where a label stands: before the next statement of its body.
    Label(LabelId),
    /// `GOTO label`: a label of the same body.
    Goto(LabelId),
    /// `GOSUB label`: a label of the same body; `RETURN` comes back after this statement.
    Gosub(LabelId),
    /// `RETURN` (`None`): back to after the last `GOSUB`, also one made in another body (one stack for the program,
    /// measured). `RETURN label` (main module only): forget the last `GOSUB` and continue at the label. Either
    /// raises error 3 when no `GOSUB` is pending.
    Return(Option<LabelId>),
    /// `IF` (block or single line, which the old compiler also turns into a block): the first branch is the `IF`,
    /// the others are `ELSEIF`s, tried in order; `else_` runs when no condition is true. Conditions are numeric;
    /// true is non-zero.
    If {
        branches: Vec<Branch>,
        else_: Option<Vec<Stmt>>,
        /// 1-based source line of the `END IF`; the statement's own line for a single-line `IF`.
        end_line: u32,
    },
    /// `FOR var = start TO end [STEP step]` … `NEXT`. `start`, `end` and `step` are converted to `temp`, the type
    /// the loop counts in (wider than `var`'s, `studies\02` §6.5, measured); each pass stores the count into `var`.
    For {
        /// A variable, or a member of a `TYPE` variable through members only (no index: design D8 of
        /// `m4-memory-records`).
        var: Place,
        temp: Ty,
        start: Expr,
        end: Expr,
        /// `None` without `STEP` (a step of 1).
        step: Option<Expr>,
        /// A `FOR` the program writes in the edition `next` (OpenSpec change `next-numbers`, design D7): a step of 0 raises
        /// error 5. With an integer counter `temp` is the counter's own type, `end` keeps its type, a fraction too, `step`
        /// is an `_INTEGER64`, and the loop ends when the counter's type does not hold the next value.
        exact: bool,
        body: Vec<Stmt>,
        /// 1-based source line of the `NEXT` that closes the loop.
        end_line: u32,
        /// The span of the `NEXT` keyword, which the step statement carries; `None` without one.
        end_at: Option<Span>,
    },
    /// `DO` … `LOOP`, with at most one condition, at the top or at the bottom.
    Do {
        test: Option<LoopTest>,
        body: Vec<Stmt>,
        /// 1-based source line of the `LOOP`.
        end_line: u32,
        /// The span of the `LOOP` keyword, which the bottom statement carries; `None` without one.
        end_at: Option<Span>,
    },
    /// `WHILE cond` … `WEND`.
    While {
        cond: Expr,
        body: Vec<Stmt>,
        /// 1-based source line of the `WEND`.
        end_line: u32,
        /// The span of the `WEND` keyword, which the bottom statement carries; `None` without one.
        end_at: Option<Span>,
    },
    /// `EXIT FOR`, `EXIT DO`, `EXIT WHILE`: leaves the innermost loop of that kind (the parser checked there is
    /// one).
    ExitLoop(LoopKind),
    /// `_CONTINUE`: the next pass of the innermost loop of any kind (the parser checked there is one; design D1 of
    /// `m4-devices-continue-paths`). The lowering knows which loop that is.
    Continue,
    /// `EXIT SELECT` (`case` false) or `EXIT CASE` (design D5 of `m3-console-files`; measured,
    /// `verification\v30_f_exit_select`, `v30_x60`–`x65`; `qb64pe.bas` 7491–7520). It stands inside a `CASE` or
    /// `CASE ELSE` of a `SELECT` of its body, also within loops and `IF`s there (the parser checked that).
    /// `EXIT SELECT` continues after the `END SELECT` of the nearest such `SELECT`. `EXIT CASE` ends the `CASE`
    /// it stands in as reaching its last statement does: a plain `SELECT` is left, a `SELECT EVERYCASE` goes on
    /// with its next `CASE`; in a `CASE ELSE` it is `EXIT SELECT`.
    ExitSelect { case: bool },
    /// `ON n GOTO l1, l2, …` (`gosub` false) or `ON n GOSUB …`: to the n-th label of the same body; 0 and values past
    /// the count (also above 255, `DIVERGENCES-QB45.md` Q-001) continue with the next statement, a negative value
    /// raises error 5. `value` is LONG (design D8 of `m2-core-builtins`, measured `verification\v20_i_on_goto`).
    OnJump {
        value: Expr,
        gosub: bool,
        targets: Vec<LabelId>,
    },
    /// `ON TIMER(…)` or `ON KEY(…)` with its handler (design D2 of `m3-events`): libqb's setup of the event, where
    /// the statement stands; the handler runs when libqb services the event.
    OnEvent { event: Event, handler: Handler },
    /// `KEY ON`, `KEY OFF`, `KEY LIST`, `KEY n, text$` (design D2 of `m3-events`).
    Key(KeyForm),
    /// `SELECT CASE` or `SELECT EVERYCASE` (design D7 of `m2-core-builtins`, measured `verification\v20_h_select`).
    Select {
        /// What the cases are compared with. A plain scalar variable is read at each test (`copied` false); anything
        /// else is evaluated once, at the `SELECT`, into a hidden variable of this expression's type, which is the
        /// old compiler's: a string, `_INTEGER64`, LONG for every narrower integer, or the float type it believes.
        selector: Expr,
        copied: bool,
        /// `EVERYCASE`: every matching `CASE` runs, and `CASE ELSE` only when none did.
        every: bool,
        cases: Vec<Case>,
        else_: Option<Vec<Stmt>>,
        /// 1-based source line of the `END SELECT`.
        end_line: u32,
    },
    /// `TRY` … `CATCH` … `FINALLY` … `END TRY` of the extension `TRYCATCH` (spec `language/try-blocks`): `body` runs,
    /// and when one of its statements, or a procedure it calls, raises an error the block takes, `catch` runs instead
    /// of the rest. `finally` runs on every way out of the two, and nothing leaves it but its end. At least one of
    /// `catch` and `finally` is there. No jump enters a part.
    Try {
        body: Vec<Stmt>,
        catch: Option<TryPart>,
        finally: Option<TryPart>,
        /// 1-based source line of the `END TRY`.
        end_line: u32,
    },
}

/// The `CATCH` or the `FINALLY` part of a `TRY` block.
#[derive(Clone, Debug, PartialEq)]
pub struct TryPart {
    pub stmts: Vec<Stmt>,
    /// 1-based source line of the `CATCH` or the `FINALLY`.
    pub line: u32,
}

/// A `CASE` with its items (any of them matching runs the body) and its statements.
#[derive(Clone, Debug, PartialEq)]
pub struct Case {
    pub items: Vec<CaseItem>,
    pub body: Vec<Stmt>,
    /// 1-based source line of the `CASE`.
    pub line: u32,
    /// The allocations its items make ([`StmtKind::Allocate`]), which run first each time the `CASE` is tested
    /// (design D2 of `m4-names-implicit-arrays`).
    pub allocs: Vec<Stmt>,
}

/// An item of a `CASE`, compared with the selector. Every value is already converted to the type the comparison is
/// computed in (the old compiler's: the item converted to the selector's type, a float item for an integer selector
/// rounded half to even; then C's usual conversions; in the edition `next` the type `=` compares the two in); the
/// selector is converted to it.
#[derive(Clone, Debug, PartialEq)]
pub enum CaseItem {
    /// `value` (as `IS = value`) or `IS op value`; `op` is one of the six comparisons.
    Is(BinOp, Expr),
    /// `low TO high`: from `low` to `high` inclusive (`9 TO 1` matches nothing).
    Range(Expr, Expr),
}

/// One branch of an [`StmtKind::If`]: its condition and its statements.
#[derive(Clone, Debug, PartialEq)]
pub struct Branch {
    pub cond: Expr,
    pub body: Vec<Stmt>,
    /// 1-based source line of the `IF` or `ELSEIF`.
    pub line: u32,
    /// The allocations an `ELSEIF`'s condition makes ([`StmtKind::Allocate`]), which run first each time it is
    /// tested (design D2 of `m4-names-implicit-arrays`); those of the `IF` stand before the statement.
    pub allocs: Vec<Stmt>,
}

/// The condition of a `DO` loop.
#[derive(Clone, Debug, PartialEq)]
pub struct LoopTest {
    /// At `DO` (checked before each pass) or at `LOOP` (after each pass).
    pub at: TestAt,
    /// `UNTIL` (leave when true) rather than `WHILE` (leave when false).
    pub until: bool,
    pub cond: Expr,
    /// The allocations a test at `LOOP` makes ([`StmtKind::Allocate`]), which run first each time it is tested
    /// (design D2 of `m4-names-implicit-arrays`); those of a test at `DO` stand before the statement.
    pub allocs: Vec<Stmt>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestAt {
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopKind {
    For,
    Do,
    While,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stmt {
    pub span: Span,
    /// 1-based source line of the statement's first token, a line joined by a continuation counted as its last.
    pub line: u32,
    /// In an included file, the line of the main file that `_ERRORLINE` gives (the outermost `$INCLUDE`'s).
    pub include_line: Option<u32>,
    /// No `$CHECKING:OFF` is in force where the statement stands, in source order through procedures and included
    /// files (a block's statement: at its header). Below OFF the statement has no check for events and errors after
    /// it and no index checks (design D3 of `m4-handlers-logging-checking`).
    pub checked: bool,
    /// The extension `TRYCATCH` is on in the statement's file: once an error is raised in it, an assignment stores
    /// nothing (spec `language/try-blocks`, "A failing statement stores nothing").
    pub keeps: bool,
    /// How many statements after this one in its list are left out when it raised an error: the stores of `a, b = f()`
    /// after the call. 0 where `keeps` is false.
    pub skip: usize,
    pub kind: StmtKind,
}

/// The typed program.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Program {
    /// Every variable of the program, of every storage class.
    pub vars: Vec<Var>,
    /// Procedures in definition order.
    pub procs: Vec<Proc>,
    /// The main module's statements.
    pub stmts: Vec<Stmt>,
    /// The labels of every body, in source order.
    pub labels: Vec<Label>,
    /// The items of every `DATA` statement of the program in file order: main module and procedures as they
    /// stand, an included file's at its include, also those in a block that never runs (measured,
    /// `verification\v22_c_order`).
    pub data: Vec<DataItem>,
    /// The allocations another declaration adds to the start code of a main-module array, in file order: `STATIC
    /// a(bounds)` in a procedure beside a shared array of that name and type allocates the shared array when the
    /// program starts, after its own allocation (`Dim` mode, each pair a dimension's bounds; measured,
    /// `verification\v24_x272`, `v55_d1`–`d4`; design D4 of `m4-names-implicit-arrays`).
    pub start_allocations: Vec<(VarId, StartBounds)>,
    /// The first value of each `STATIC` variable declared with one, `STATIC n AS LONG = 5` (Q16 of the
    /// specification; spec `language/arrays-and-types`, "A STATIC item with a value"): a literal of the variable's
    /// type, stored when the program starts, after the variable's allocation, and again by `CLEAR`.
    pub start_values: Vec<(VarId, Expr)>,
    /// The variables and arrays the `COMMON` statements name, in their order: `CHAIN` hands their values to the
    /// program it starts (measured, `verification\v106_a1_chain_common`).
    pub commons: Vec<VarId>,
    /// A call passes an element of an array that [`Sizing::lends`], or a member of one, by reference (OpenSpec change
    /// `next-declarations`, design D6).
    pub lends: bool,
    /// Every `CONST`, in source order.
    pub consts: Vec<Const>,
    /// The user types, in source order.
    pub types: Vec<UserType>,
    /// The enums, in source order (design D7 of `extensions-switch-enum`).
    pub enums: Vec<Enum>,
    /// The item type of each list type (design D3 of `lists-and-maps`).
    pub lists: Vec<Ty>,
    /// The key type and the item type of each map type.
    pub maps: Vec<(Ty, Ty)>,
    /// The shared record types, in source order (design D3 of `ref-type`).
    pub refs: Vec<RefType>,
    /// Each `SELECT CASE` block over a value of an enum: its span and the enum, for the editor's completion (design
    /// D9 of `extensions-switch-enum`).
    pub enum_selects: Vec<(Span, EnumId)>,
    /// The enum of each dimension of an array declared by one, or of an array parameter that names them; `None` for
    /// a dimension of numbers. Only the editor reads it.
    pub array_enums: std::collections::HashMap<VarId, Vec<Option<EnumId>>>,
    /// The `DECLARE LIBRARY` blocks, in the order pass 1 meets them (file order).
    pub libraries: Vec<Library>,
    /// Where each variable and procedure is defined and used (design D12).
    pub symbols: Symbols,
    /// The names of [`SymbolKind::Module`]: each module of the program, in the order of `ParsedProgram::modules`,
    /// then each alias an `IMPORT` line gives (OpenSpec change `modules`, design D10).
    pub module_names: Vec<ModuleName>,
    /// The main-module variables and arrays declared `DIM SHARED` or `COMMON SHARED`, which every procedure sees
    /// (the language server's completion and rename, design D6 of `m5b-language-features`).
    pub shared: std::collections::HashSet<VarId>,
    /// The program's console and window.
    pub settings: Settings,
    /// A statement of the program sets the handler of an event ([`StmtKind::OnEvent`]), which can run between any two
    /// statements.
    pub events: bool,
    /// Each `DIM` or `REDIM` in a procedure that made a local with the name and type of a main-module `DIM SHARED`
    /// variable: the name's span and the local (`hides-shared`, design D7 of `lints`).
    pub(crate) hidden_shared: Vec<(Span, VarId)>,
    /// The warnings of `qb64pe -w` that the checker finds where it meets them ("Empty SELECT CASE block",
    /// "Duplicate constant definition", "Feature incompatible with $DEBUG mode"): where, the code, the message. Given
    /// by the lints, so only for a program without errors (design D11 of `lints`).
    pub(crate) qb64pe_warnings: Vec<(Span, &'static str, String)>,
    /// The variables and arrays that "Unused variable" never names: those `COMMON` or `COMMON SHARED` declared, and
    /// those a `SHARED` statement in a procedure made (measured, `verification\v68_b_shared`, `v68_a3_more`).
    pub(crate) not_reported_unused: std::collections::HashSet<VarId>,
    /// The platform the program is checked for. `sema` reads one thing from it, the size of a pointer
    /// ([`Program::pointer_bytes`], design D1 of `wasm-pointer-width`); what a platform lacks is `target.rs`.
    pub platform: qb64rust_base::Platform,
    /// What the program's strings hold (OpenSpec change `utf8-strings`, design D2): the code generator reads it
    /// for [`ExprKind::Text`].
    pub strings: qb64rust_base::StringEncoding,
    /// The helper headers of the standard modules the program imports, by name (design D6 of `utf8-strings`).
    pub helpers: Vec<&'static str>,
}

/// A module's name or an alias of it, the symbol [`SymbolKind::Module`] (OpenSpec change `modules`, design D10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleName {
    /// As its definition spells it: the `MODULE` line's name, or the alias.
    pub name: String,
    /// The module's name as its `MODULE` line spells it.
    pub module: String,
    /// The module's file.
    pub file: FileId,
    /// An alias of an `IMPORT … AS` line, not the module's own name.
    pub alias: bool,
    /// The names the module's `EXPORT` lines give, as they spell them, in their order.
    pub exports: Vec<String>,
}

/// What the metacommands of a program's compiled code say of its console and window, wherever they stand (design
/// D1 of `m2-console-screenhide`; measured, `verification\v26_*`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// `$CONSOLE` or `$CONSOLE:ONLY` stands in the program. A program without one is not supported yet.
    pub console: bool,
    /// No `$CONSOLE:ONLY` stands in the program.
    pub window: bool,
    /// The last of `$SCREENHIDE` and `$SCREENSHOW` in the file is `$SCREENHIDE`. The old compiler records it
    /// whether the program has a window or not.
    pub window_hidden: bool,
    /// `$ASSERTS` or `$ASSERTS:CONSOLE` stands in the program's compiled code: `_ASSERT` checks its condition.
    pub asserts: bool,
    /// The first `$DEBUG` line of the program's compiled code, which the wasm target rejects (`target.rs`).
    pub debug: Option<Span>,
    /// The last `$RESIZE` line in the file.
    pub resize: Resize,
    /// The optional parts of the runtime the program's built-ins need (the table's `dependency` column).
    pub runtime_parts: std::collections::BTreeSet<RuntimePart>,
    /// The program calls `_COMPILEDATE$` or `_COMPILETIME$`, whose value is the time of the C++ build: no build of
    /// it is reused from a cache of executables.
    pub compile_stamp: bool,
    /// The icon `$EXEICON` gives the executable.
    pub exe_icon: Option<ExeIcon>,
    /// The version resource `$VERSIONINFO` gives the executable, when a line of it stands in the program.
    pub version_info: Option<VersionInfo>,
    /// The files the program's `$EMBED` lines name, in file order (design D1 of `m3-network-embed`).
    pub embedded: Vec<EmbeddedFile>,
    /// `$ERRORLOCATION:ON` stands in the program (design D6 of `m4-builtins-remaining`): the program records the
    /// line of each statement before it runs, for a critical error's message.
    pub error_location: bool,
    /// The edition `next`: an error that nothing takes ends the program, after its open `FINALLY` parts, and no
    /// question is asked (spec `compiler/editions`).
    pub errors_end: bool,
    /// The edition `next`: each part of a statement is evaluated once, from left to right, and the store comes last (spec
    /// `language/evaluation-order`).
    pub source_order: bool,
    /// The fixes the program is built with (spec `compiler/fixes`): every later stage reads them here.
    pub fixes: qb64rust_base::fixes::Fixes,
}

/// A file a `$EMBED:'file','handle'` line names (design D1 of `m3-network-embed`). `sema` reads no file: whether it
/// is there is the driver's check, and the driver builds the used ones into the executable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmbeddedFile {
    /// The handle, letters and digits, as written (letter case counts).
    pub handle: String,
    /// The file's name as written (taken as UTF-8), without the blanks at its ends: one that starts with `./` or
    /// `.\` (looked for in the folder of the main source file, [`ExeIcon::beside_source`]) or an absolute one.
    pub name: String,
    /// The name's bytes as written, for a message (`show_bytes`).
    pub shown: String,
    /// The metacommand's line.
    pub span: Span,
    /// A compiled `_EMBEDDED$` names its handle: only then is the file built in.
    pub used: bool,
}

/// The fields of a program's version resource (`$VERSIONINFO:key=value`; design D1 of `m3-versioninfo`). Each
/// value is the source's bytes as written, without one pair of enclosing `'` for a string (the old compiler copies
/// them unchanged into the resource, measured, `verification\v40_g7`); an empty one was not set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VersionInfo {
    /// `FILEVERSION#`: four comma-separated numbers.
    pub file_version: Vec<u8>,
    /// `PRODUCTVERSION#`: likewise.
    pub product_version: Vec<u8>,
    /// The string fields, in the order of [`VersionInfo::STRING_KEYS`].
    pub strings: [Vec<u8>; VERSION_STRINGS],
}

/// The number of string fields of a version resource.
pub const VERSION_STRINGS: usize = 11;

impl VersionInfo {
    /// The string keys, in the order the resource lists them (`qb64pe.bas` 13617–13627).
    pub const STRING_KEYS: [&'static str; VERSION_STRINGS] = [
        "CompanyName",
        "FileDescription",
        "FileVersion",
        "InternalName",
        "LegalCopyright",
        "LegalTrademarks",
        "OriginalFilename",
        "ProductName",
        "ProductVersion",
        "Comments",
        "Web",
    ];
    /// The indexes in [`Self::STRING_KEYS`] of the keys the compiler names.
    pub const COMPANY_NAME: usize = 0;
    pub const FILE_DESCRIPTION: usize = 1;
    pub const FILE_VERSION: usize = 2;
    pub const PRODUCT_NAME: usize = 7;
    pub const PRODUCT_VERSION: usize = 8;
    /// The string fields the executable's manifest holds.
    pub const MANIFEST: [usize; 3] = [Self::COMPANY_NAME, Self::PRODUCT_NAME, Self::FILE_DESCRIPTION];
}

/// The icon of a program's executable (`$EXEICON:'name'`; design D4 of `m3-sound`). `sema` reads no file: whether
/// the file is there is the driver's check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExeIcon {
    /// The file's name as written (taken as UTF-8), without the blanks at its ends: one that starts with `./` or
    /// `.\` (looked for in the folder of the main source file) or an absolute one.
    pub name: String,
    /// The name's bytes as written, for a message (`show_bytes`): a byte that is no UTF-8 is not in `name`.
    pub shown: String,
    /// The metacommand's line.
    pub span: Span,
}

impl ExeIcon {
    /// The rest of a name that starts with `./` or `.\`; `None` for any other name.
    pub fn beside_source(name: &str) -> Option<&str> {
        name.strip_prefix("./").or_else(|| name.strip_prefix(".\\"))
    }
}

/// Whether a file name of `$EXEICON` or `$EMBED` has a drive and no slash after it (`C:icon.ico`): the one kind of
/// name still "not supported yet" (design D3 of `m4-devices-continue-paths`).
pub fn drive_without_slash(name: &[u8]) -> bool {
    matches!(name, [drive, b':', rest @ ..] if drive.is_ascii_alphabetic() && !matches!(rest.first(), Some(b'/' | b'\\')))
}

/// Whether the user may resize the window and how the screen is scaled to it, from the last `$RESIZE` line (design D3
/// of `m4-qb64pe-builtins`; `qb64pe.bas` 3626–3645 sets `ResizeOn` and `ResizeScale`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Resize {
    /// No `$RESIZE` line, or `$RESIZE:OFF`.
    #[default]
    Off,
    /// `$RESIZE:ON`: resizable, not scaled.
    On,
    /// `$RESIZE:STRETCH`: resizable, the screen stretched to the window.
    Stretch,
    /// `$RESIZE:SMOOTH`: resizable, stretched and smoothed.
    Smooth,
}

impl Resize {
    /// The old compiler's `ResizeScale`: 0 not scaled, 1 stretched, 2 smoothed.
    pub fn scale(self) -> u8 {
        match self {
            Resize::Off | Resize::On => 0,
            Resize::Stretch => 1,
            Resize::Smooth => 2,
        }
    }
}

/// An optional part of the runtime that a built-in needs linked in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RuntimePart {
    /// OpenGL: the program has `SUB _GL` (design D3 of `m4-sub-gl`; the old compiler's `DEPENDENCY_GL`), and libqb
    /// calls it each frame and holds the helpers of its OpenGL routines.
    Gl,
    /// Setting the window's icon from an image (`_ICON`).
    Icon,
    /// libqb's audio (`SOUND`, `PLAY`; `BEEP` is the system's bell and needs none).
    Audio,
    /// The printer (`LPRINT`, `_PRINTIMAGE`).
    Printer,
    /// The image decoders and encoders (`_LOADIMAGE`, `_SAVEIMAGE`).
    ImageCodec,
    /// FreeType, for fonts loaded from a file (`_LOADFONT`, the `_U…` font functions).
    Font,
    /// Images of the desktop and the clipboard (`_SCREENIMAGE`, `_CLIPBOARDIMAGE`).
    ScreenImage,
    /// Checksums, compression and base64 (`_CRC32`, `_DEFLATE$`, ...; the old compiler's `DEPENDENCY_ZLIB`).
    DataProcessing,
    /// libqb's TCP/IP and HTTP part (`_OPENHOST`, `_OPENCLIENT`, and `$DEBUG`; the old compiler's
    /// `DEPENDENCY_SOCKETS`).
    Sockets,
    /// The files built into the executable (`_EMBEDDED$`; the old compiler's `DEPENDENCY_EMBED`).
    Embed,
    /// Game controllers, the keyboard and the mouse as devices (`_DEVICES`, `STICK`, `STRIG`, `ON STRIG`; the
    /// old compiler's `DEPENDENCY_DEVICEINPUT`).
    DeviceInput,
    /// `PRINT USING`'s formatting (`print-using.cpp`), for `PRINT`, `PRINT #` and `LPRINT` with `USING`. The old
    /// compiler links it into every program; here a program links it only when it uses it, so that a change to it
    /// leaves the other programs' pass keys as they were.
    PrintUsing,
    /// The x86 emulator behind `CALL ABSOLUTE` (`x86-emulator.cpp`), linked only when a program has one, as
    /// [`RuntimePart::PrintUsing`] is.
    CallAbsolute,
    /// `DRAW` (`draw.cpp`), linked only when a program has one, as [`RuntimePart::PrintUsing`] is.
    Draw,
    /// Graphics `GET` and `PUT` (`graphics-get-put.cpp`), linked only when a program has one, as
    /// [`RuntimePart::PrintUsing`] is. File `GET` and `PUT` stay in the code every program links.
    GraphicsGetPut,
    /// `_PUTIMAGE` (`putimage.cpp`), linked only when a program has one or uses the printer, whose `_PRINTIMAGE`
    /// calls it, as [`RuntimePart::PrintUsing`] is.
    PutImage,
    /// `_RGB`, `_RGBA`, `_ALPHA`, `_RED`, `_GREEN` and `_BLUE` (`colors.cpp`), linked only when a program has one,
    /// as [`RuntimePart::PrintUsing`] is. `_RGB32` is inline in `graphics.h` and needs no part.
    Colors,
    /// `_MAPTRIANGLE`, `_DEPTHBUFFER` and the HSB color functions (`_HSB32`, `_HUE32`, ...; `graphics.cpp`),
    /// linked only when a program has one, as [`RuntimePart::PrintUsing`] is.
    Graphics,
    /// Copying a whole array or a range of one (`ArrayCopy`; `array-copy.cpp`), linked only when a program has
    /// one, as [`RuntimePart::PrintUsing`] is.
    ArrayCopy,
    /// The bytes of a number as a string and back (`MKI$`, `CVI`, `_MK$`, `_CV`, `MKSMBF$`, ...;
    /// `qbs_mk_cv.cpp`), linked only when a program has one, as [`RuntimePart::PrintUsing`] is.
    NumberBytes,
    /// `HEX$`, `OCT$` and `_BIN$` (`hexoctbin.cpp`), linked only when a program has one, as
    /// [`RuntimePart::PrintUsing`] is.
    HexOctBin,
    /// `_TOSTR$` (`qbs__tostr.cpp`), linked only when a program has one, as [`RuntimePart::PrintUsing`] is.
    ToStr,
    /// `ENVIRON`, `ENVIRON$` and `_ENVIRONCOUNT` (`environ.cpp`), linked only when a program has one, as
    /// [`RuntimePart::PrintUsing`] is.
    Environ,
    /// `SHELL` and `_SHELLHIDE` (`shell.cpp`), and `CHAIN`, which starts the chained program with `SHELL` on
    /// Windows (`qbx.cpp`), linked only when a program has one, as [`RuntimePart::PrintUsing`] is.
    Shell,
    /// Console `INPUT` and `LINE INPUT` (`qbs_input`, `input.cpp`), and `RANDOMIZE` without a seed, which asks for
    /// one (`sub_randomize_prompt`), linked only when a program has one, as [`RuntimePart::PrintUsing`] is.
    Input,
}

impl RuntimePart {
    /// The part of ours that holds a built-in's C entry point (the table's `callname`); `None` for a built-in in
    /// the code every program links.
    pub fn of_callname(callname: &str) -> Option<RuntimePart> {
        match callname {
            "sub_draw" => Some(RuntimePart::Draw),
            "sub_graphics_get" | "sub_graphics_put" => Some(RuntimePart::GraphicsGetPut),
            "sub__putimage" => Some(RuntimePart::PutImage),
            "func__rgb" | "func__rgba" | "func__alpha" | "func__red" | "func__green" | "func__blue" => {
                Some(RuntimePart::Colors)
            }
            "sub__maptriangle" | "sub__depthbuffer" | "func__hsb32" | "func__hsba32" | "func__hue32"
            | "func__sat32" | "func__bri32" => Some(RuntimePart::Graphics),
            "func_mksmbf" | "func_mkdmbf" | "func_cvsmbf" | "func_cvdmbf" => Some(RuntimePart::NumberBytes),
            "qbs__tostr" => Some(RuntimePart::ToStr),
            "func_environ" | "sub_environ" | "func__environcount" => Some(RuntimePart::Environ),
            "func_shell" | "func__shellhide" | "sub_shell" | "sub_shell2" | "sub_shell3" => Some(RuntimePart::Shell),
            _ => None,
        }
    }

    /// The part a built-in's `dependency` in the table names; `None` for one no build provides yet.
    pub fn of_dependency(name: &str) -> Option<RuntimePart> {
        match name {
            "DEPENDENCY_ICON" => Some(RuntimePart::Icon),
            "DEPENDENCY_MINIAUDIO" => Some(RuntimePart::Audio),
            "DEPENDENCY_PRINTER" => Some(RuntimePart::Printer),
            "DEPENDENCY_IMAGE_CODEC" => Some(RuntimePart::ImageCodec),
            "DEPENDENCY_LOADFONT" => Some(RuntimePart::Font),
            "DEPENDENCY_SCREENIMAGE" => Some(RuntimePart::ScreenImage),
            "DEPENDENCY_ZLIB" => Some(RuntimePart::DataProcessing),
            "DEPENDENCY_SOCKETS" => Some(RuntimePart::Sockets),
            "DEPENDENCY_EMBED" => Some(RuntimePart::Embed),
            "DEPENDENCY_DEVICEINPUT" => Some(RuntimePart::DeviceInput),
            _ => None,
        }
    }
}

impl Program {
    pub fn var(&self, id: VarId) -> &Var {
        &self.vars[id.0 as usize]
    }

    pub fn user_type(&self, id: TypeId) -> &UserType {
        &self.types[id.0 as usize]
    }

    /// A shared record type of the program (design D3 of `ref-type`).
    pub fn ref_type(&self, id: RefId) -> &RefType {
        &self.refs[id.0 as usize]
    }

    /// Whether a value of type `t` holds a reference to a shared record: the type is one, or a `TYPE`, a list or a
    /// map that holds one, at any depth.
    pub fn holds_ref(&self, t: Ty) -> bool {
        match t {
            crate::ref_types!() => true,
            Ty::User(id) => self.user_type(id).members.iter().any(|m| self.holds_ref(m.ty)),
            Ty::List(id) => self.holds_ref(self.list_item(id)),
            Ty::Map(id) => self.holds_ref(self.map_types(id).1),
            crate::numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) => false,
        }
    }

    /// The size of a pointer in the built program, in bytes: 8 on Windows and Linux, 4 on the wasm target. It is
    /// what an `_OFFSET`, a `STRING` member's slot and a dynamic member array's slot take.
    pub fn pointer_bytes(&self) -> u32 {
        self.platform.pointer_bytes()
    }

    /// Whether `t` is the predefined type `_MEM` ([`mem_type`]; no `TYPE` block may take its name).
    pub fn is_mem(&self, t: Ty) -> bool {
        matches!(t, Ty::User(id) if self.user_type(id).name == MEM_TYPE)
    }

    /// The member of a place of user type `base`.
    pub fn member(&self, base: Ty, m: MemberId) -> &Member {
        let Ty::User(t) = base else {
            panic!("a member of a place of type {base:?}");
        };
        &self.user_type(t).members[m.0 as usize]
    }

    /// The type of a place: a variable's, an array's element type, a member's, a list's item type.
    pub fn place_ty(&self, p: &Place) -> Ty {
        match p {
            Place::Var(v) => self.var(*v).ty,
            Place::Element { array, .. } => self.array_ty(array),
            Place::Member { base, member } => self.member(self.place_ty(base), *member).ty,
            Place::Item { base, .. } => match self.place_ty(base) {
                Ty::List(id) => self.list_item(id),
                Ty::Map(id) => self.map_types(id).1,
                t @ (crate::numeric_types!()
                | Ty::Str
                | Ty::FixedStr(_)
                | Ty::Enum(_)
                | Ty::User(_)
                | crate::ref_types!()) => {
                    panic!("an item of a place of type {t:?}")
                }
            },
            Place::Field { record, field } => self.field_ty(record.ty, *field),
        }
    }

    /// The type of the field `field` of the shared record type `t`.
    pub fn field_ty(&self, t: Ty, field: FieldId) -> Ty {
        let Ty::Ref { id, .. } = t else {
            panic!("a field of a value of type {t:?}")
        };
        self.ref_type(id).fields[field.0 as usize].ty
    }

    /// The type of an array's elements.
    pub fn array_ty(&self, a: &ArrayRef) -> Ty {
        match a {
            ArrayRef::Var(v) => self.var(*v).ty,
            ArrayRef::Member { base, member } => self.member(self.place_ty(base), *member).ty,
        }
    }

    /// The number of dimensions of an array, where it is known.
    pub fn array_dims(&self, a: &ArrayRef) -> Option<usize> {
        match a {
            ArrayRef::Var(v) => self.var(*v).dim_count(),
            ArrayRef::Member { base, member } => Some(self.member(self.place_ty(base), *member).bounds.len()),
        }
    }

    /// The QB name of a type, a user type's own name for one, a `_BIT * n` with its width (`_BIT` for one bit).
    pub fn type_name(&self, t: Ty) -> String {
        match t {
            Ty::User(id) => self.user_type(id).name.clone(),
            Ty::Enum(id) => self.enum_of(id).name.clone(),
            Ty::Bit { width: 1, .. } => t.qb_name().to_string(),
            Ty::Bit { width, .. } => format!("{} * {width}", t.qb_name()),
            Ty::FixedStr(n) => format!("STRING * {n}"),
            crate::numeric_value_types!() | Ty::Str => t.qb_name().to_string(),
            // `LIST OF STRING`, `MAP OF STRING TO LIST OF LONG` (design D3 of `lists-and-maps`).
            Ty::List(id) => format!("LIST OF {}", self.type_name(self.list_item(id))),
            Ty::Map(id) => {
                let (k, v) = self.map_types(id);
                format!("MAP OF {} TO {}", self.type_name(k), self.type_name(v))
            }
            // `City`, `City OR NOTHING` (spec `language/shared-records`).
            Ty::Ref { id, nothing: false } => self.ref_type(id).name.clone(),
            Ty::Ref { id, nothing: true } => format!("{} OR NOTHING", self.ref_type(id).name),
            Ty::Nothing => t.qb_name().to_string(),
        }
    }

    /// A type's name in backticks after "a" or "an", for a message: "an `INTEGER`", "an `_UNSIGNED LONG`",
    /// "a `SINGLE`". The article follows the first letter after any underscore, as the name is read aloud.
    pub fn a_type_name(&self, t: Ty) -> String {
        let name = self.type_name(t);
        let vowel = name
            .trim_start_matches('_')
            .starts_with(['A', 'E', 'I', 'O', 'U', 'a', 'e', 'i', 'o', 'u']);
        format!("{} `{name}`", if vowel { "an" } else { "a" })
    }

    pub fn proc(&self, id: ProcId) -> &Proc {
        &self.procs[id.0 as usize]
    }

    pub fn enum_of(&self, id: EnumId) -> &Enum {
        &self.enums[id.0 as usize]
    }

    /// The item type of a list type.
    pub fn list_item(&self, id: ListId) -> Ty {
        self.lists[id.0 as usize]
    }

    /// The key type and the item type of a map type.
    pub fn map_types(&self, id: MapId) -> (Ty, Ty) {
        self.maps[id.0 as usize]
    }

    pub fn label(&self, id: LabelId) -> &Label {
        &self.labels[id.0 as usize]
    }

    pub fn constant(&self, id: ConstId) -> &Const {
        &self.consts[id.0 as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::Ty;

    const fn bit(width: u8, signed: bool) -> Ty {
        Ty::Bit { width, signed }
    }

    #[test]
    fn int_bits() {
        let cases = [
            (Ty::I8, 8),
            (Ty::U8, 8),
            (Ty::I16, 16),
            (Ty::U16, 16),
            (Ty::I32, 32),
            (Ty::U32, 32),
            (Ty::I64, 64),
            (Ty::U64, 64),
            (Ty::Off, 64),
            (Ty::UOff, 64),
            (bit(1, true), 32),
            (bit(32, false), 32),
            (bit(33, true), 64),
            (bit(64, false), 64),
        ];
        for (t, bits) in cases {
            assert_eq!(t.int_bits(), Some(bits), "{t:?}");
            assert!(t.is_int() && t.is_numeric() && !t.is_float(), "{t:?}");
        }
        for t in [
            Ty::F32,
            Ty::F64,
            Ty::F80,
            Ty::Str,
            Ty::FixedStr(3),
            Ty::User(super::TypeId(0)),
        ] {
            assert_eq!(t.int_bits(), None, "{t:?}");
        }
    }

    /// Design D2 and D3 of `wasm-pointer-width`: only an `_OFFSET` follows the pointer, and `_MEM` is libqb's
    /// `mem_block` at both sizes.
    #[test]
    fn pointer_sizes() {
        for bytes in [8, 4] {
            assert_eq!(Ty::Off.stored_bits(bytes), Some(8 * bytes));
            assert_eq!(Ty::UOff.stored_bits(bytes), Some(8 * bytes));
            assert_eq!(Ty::I32.stored_bits(bytes), Some(32));
            assert_eq!(Ty::U64.stored_bits(bytes), Some(64));
            assert_eq!(bit(5, true).stored_bits(bytes), Some(32));
            assert_eq!(Ty::F64.stored_bits(bytes), None);
            assert_eq!(Ty::Off.int_bits(), Some(64));
            assert_eq!(crate::size_of(&[], bytes, Ty::Off), bytes);
            assert_eq!(crate::size_of(&[], bytes, Ty::UOff), bytes);
            assert_eq!(crate::size_of(&[], bytes, Ty::I64), 8);
        }
        // The offsets of the members a program can name, as the packed layout gives them.
        let offsets = |bytes| {
            let mem = crate::mem_type(bytes);
            let mut at = 0;
            let mut out = Vec::new();
            for m in &mem.members {
                if !m.name.starts_with('$') {
                    out.push((m.name.clone(), at));
                }
                at += crate::size_of(&[], bytes, m.ty);
            }
            (out, at)
        };
        let names =
            |list: &[(&str, u32)]| -> Vec<(String, u32)> { list.iter().map(|(n, o)| (n.to_string(), *o)).collect() };
        assert_eq!(
            offsets(8),
            (
                names(&[
                    ("OFFSET", 0),
                    ("SIZE", 8),
                    ("TYPE", 32),
                    ("ELEMENTSIZE", 40),
                    ("IMAGE", 48),
                    ("SOUND", 52)
                ]),
                56
            )
        );
        assert_eq!(
            offsets(4),
            (
                names(&[
                    ("OFFSET", 0),
                    ("SIZE", 4),
                    ("TYPE", 20),
                    ("ELEMENTSIZE", 24),
                    ("IMAGE", 28),
                    ("SOUND", 32)
                ]),
                40
            )
        );
    }

    #[test]
    fn float_rank() {
        assert_eq!(Ty::F32.float_rank(), Some(1));
        assert_eq!(Ty::F64.float_rank(), Some(2));
        assert_eq!(Ty::F80.float_rank(), Some(3));
        for t in [Ty::I16, Ty::U64, Ty::Off, bit(7, false), Ty::Str, Ty::FixedStr(3)] {
            assert_eq!(t.float_rank(), None, "{t:?}");
        }
        assert!(Ty::F80.is_float() && Ty::F80.is_numeric() && !Ty::F80.is_int());
        assert!(!Ty::Str.is_numeric() && !Ty::FixedStr(3).is_numeric());
    }

    #[test]
    fn signedness() {
        for t in [Ty::U8, Ty::U16, Ty::U32, Ty::U64, Ty::UOff, bit(7, false)] {
            assert!(t.is_unsigned() && !t.is_signed(), "{t:?}");
        }
        for t in [
            Ty::I8,
            Ty::I16,
            Ty::I32,
            Ty::I64,
            Ty::Off,
            bit(1, true),
            Ty::F32,
            Ty::F64,
            Ty::F80,
        ] {
            assert!(t.is_signed() && !t.is_unsigned(), "{t:?}");
        }
        for t in [Ty::Str, Ty::FixedStr(3), Ty::User(super::TypeId(0))] {
            assert!(!t.is_signed() && !t.is_unsigned(), "{t:?}");
        }
    }

    #[test]
    fn is_wider_than() {
        // Narrowest first; each is wider than every one before it.
        let order = [Ty::I8, Ty::I16, Ty::I32, Ty::I64, Ty::F32, Ty::F64, Ty::F80];
        for (i, &a) in order.iter().enumerate() {
            for (j, &b) in order.iter().enumerate() {
                assert_eq!(a.is_wider_than(b), i > j, "{a:?} {b:?}");
            }
        }
        // One width: neither is wider.
        for (a, b) in [
            (Ty::I32, Ty::U32),
            (Ty::I64, Ty::Off),
            (Ty::U64, Ty::UOff),
            (Ty::I32, bit(5, true)),
        ] {
            assert!(!a.is_wider_than(b) && !b.is_wider_than(a), "{a:?} {b:?}");
        }
        assert!(!Ty::U8.is_wider_than(Ty::I8) && Ty::U16.is_wider_than(Ty::I8));
    }

    #[test]
    fn storage() {
        assert_eq!(bit(1, true).storage(), Ty::I32);
        assert_eq!(bit(32, false).storage(), Ty::U32);
        assert_eq!(bit(33, true).storage(), Ty::I64);
        assert_eq!(bit(64, false).storage(), Ty::U64);
        for t in [Ty::I8, Ty::U16, Ty::Off, Ty::UOff, Ty::F80, Ty::Str, Ty::FixedStr(3)] {
            assert_eq!(t.storage(), t, "{t:?}");
        }
    }
}
