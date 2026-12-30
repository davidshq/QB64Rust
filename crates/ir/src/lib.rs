//! The typed IR (design D6), and its lowering from the typed tree.
//!
//! The IR is ABI-neutral: it names no libqb or `qbx.cpp` symbol, no C type, no `passed` mask and no event loop.
//! Those are the C++ emitter's encoding of the rules stated here:
//!
//! - **A body is flat** (design D8 of `m2-control-flow-slice`): a list of statements, with labels as positions
//!   in it ([`Label`]), the program's own and those the lowering makes. Control moves between them only by
//!   [`Op::Jump`], [`Op::Branch`], [`Op::Gosub`] and [`Op::Return`], always within one body. Blocks (`IF`,
//!   `FOR`, `DO`, `WHILE`) exist only in the typed tree; the lowering turns each into statements and jumps.
//! - **Errors are pending, and handled per statement.** A raising operation records a pending error and yields a
//!   placeholder value; the statement goes on. The first error of a statement is the one serviced. A store or a
//!   call made with that value still happens ([`Op::Assign`], [`Op::AssignAll`], [`Op::Call`]; measured: `x =
//!   ASC("")` leaves 0 in `x`). A built-in statement ([`Op::Builtin`]) evaluates its arguments in order and makes
//!   its call also after a raising argument (measured, `verification\v22_a_calls`: the handler runs once, with the
//!   argument's error); the runtime's entry does nothing while an error is pending, or raises another, which
//!   changes nothing. Only these points check for a pending error:
//!   - each item of an [`Op::Print`] or an [`Op::Write`]: a raising item skips the rest of the statement, line end
//!     included; with a file number, also after the number is evaluated (a raising number writes nothing). What was
//!     written before the raising item stays written (measured, `verification\v22_b_print`);
//!   - each target of an [`Op::Input`], and after its file number: a raising read or target skips the later
//!     targets, whose fields stay unread. Each target is stored by the rule of its place; a read that raises stores
//!     zero or an empty string (measured, `verification\v22_b_input`);
//!
//!     An [`Op::Read`] has no such point (measured, `verification\v22_c_errors`): every target is read and stored
//!     in order, by the rule of its place. While an error is pending a read takes no item and gives zero, which is
//!     stored; a string target is left as it is. A read that raises (no number: error 2; outside the target's
//!     range: error 6) does not take its item either, so the next `READ` meets it again; one that finds the data
//!     used up raises error 4 and gives zero or an empty string;
//!   - a procedure's entry: a procedure entered while an error is pending returns at once;
//!   - [`Op::Jump`] and [`Op::Gosub`]: not taken while an error is pending;
//!   - [`Op::Branch`] with [`OnError::Skip`]: not taken while an error is pending;
//!   - a store into a field of a shared record ([`Place::Field`]), or into a member of one with no index on the way:
//!     the record is found first; while an error is pending after it (91 for `NOTHING`) the value is not evaluated
//!     and nothing is stored (OpenSpec change `ref-type`, design D8);
//!   - a store into an element of an array variable ([`Place::Element`] of an [`ArrayRef::Var`]): its indexes are
//!     evaluated first, left to right; while an error is pending after them the value is not evaluated and nothing
//!     is stored.
//!
//!   A store into a place reached through a member with an index on the way ([`Place::through_member`]: a member
//!   of an element, `a(i).m`, or an element of a member array, `t.v(i)`, `a(i).v(j)`) **evaluates a number before
//!   the indexes and a string after them**, the indexes from left to right, outermost first (measured,
//!   `verification\v18_h_member_index_order`, `v24_h_member_store`, `v24_x313`, `x316`). It is skipped when an
//!   index is out of range or when the indexes raised an error while none was pending before them
//!   (`DIVERGENCES-QB64PE.md` D-004; the old compiler writes element 0 of the dimension whose index was outside); an
//!   error the string value raises after the indexes does not skip it. A store into a variable or into a member
//!   of one does not check. An index out of range raises error 9, and a read with it gives the value at position
//!   0 of its dimension (measured, `verification\v18_*`, `v24_h_member_store`).
//!
//!   A target of [`Op::Read`] or of an [`Op::Input`] from a file reached this way is stored by the same rule: a
//!   number is read before the indexes (an index outside skips the store, the item is taken), a string after them
//!   (an index outside raises error 9 first, so the read takes nothing). A target of an [`Op::Input`] from the
//!   console has its indexes evaluated, left to right and target by target, after the prompt and before the line
//!   is read; with an error pending then nothing is read or stored (measured, `verification\v35_x62`).
//!
//!   The bytes of a member array lie in the value they are a member of (design D8 of
//!   `m2-defxxx-common-arrays`): its bounds are its member's and never change, so nothing allocates or releases
//!   it. The IR names no offset and no size in bytes for it.
//!
//!   [`Op::Branch`] with [`OnError::UseValue`] does not check: it tests the placeholder value (measured for
//!   `ELSEIF`).
//! - **Errors and events are serviced at the statement boundary**: a pending error goes to the active handler
//!   ([`Op::SetHandler`]). [`Resume::Retry`] re-runs the statement where the error is serviced,
//!   [`Resume::Next`] continues after it, [`Resume::To`] at a label; a statement in a procedure resumes in that
//!   procedure. A jump or branch taken leaves its statement before the boundary, so an error still pending then
//!   (only possible after a `UseValue` branch) is serviced at the boundary of the next statement that runs, and
//!   retry and resume refer to that statement (measured, `verification\v17_b_elseif`).
//!
//! With the lowering's layout ([`lower`]), this rule gives the measured behaviour of a raising block header: the
//! branch of an `IF`, `WHILE` or `DO WHILE` condition is not taken, so the body runs; the backward branch of a
//! `LOOP UNTIL` is not taken, so the loop is left; a `FOR` header stores its three limits from the placeholder
//! values ([`Op::AssignAll`]), does not take its jump to the loop's entry, and runs the body with the variable
//! unassigned.
//!
//! Two fixes of the switch (spec `compiler/fixes`) change where an error is resumed, each off unless turned on. With
//! `resume-after-block`, a header's test carries the block's end ([`Stmt::next`]): [`Resume::Next`] of an error
//! serviced at its boundary continues there, after the `END IF`, `WEND` or `LOOP`, and [`Resume::Retry`] still tests
//! the condition again. With `checking-on-service`, an error left pending by statements below `$CHECKING:OFF` is
//! serviced before the first checked statement that runs after them (the backend's), so both [`Resume::Next`] and
//! [`Resume::Retry`] go on with that statement.
//! - **Optional arguments are present or absent** ([`ExprKind::Call`] slots are `Option`s in table order).
//! - **Every conversion is explicit** ([`ExprKind::Convert`]); every operation states the type it computes in.
//!   Three operations take numbers of any type and convert them themselves, each to the type the node states:
//!   the two value parts of an [`ExprKind::Choice`] (to the node's type) and the arguments of the built-ins of
//!   [`builtins::Rule::Widest`] and [`builtins::Rule::Rotate`] (to the node's type; the count of a rotation to
//!   an integer of any width).
//! - **A value is one expression**: nothing of it is evaluated before or apart from it. So an
//!   [`ExprKind::Choice`] evaluates its condition and then only the part chosen, and the right operand of
//!   `_ANDALSO` and `_ORELSE` only when the left one does not decide.
//! - **The parts of one value or operation are evaluated in one order on every platform** (spec
//!   `language/evaluation-order`, `DIVERGENCES-QB64PE.md` D-060): the operands of an operator, the arguments of a
//!   call of a built-in, a FUNCTION, a SUB or a library procedure, the arguments of a built-in statement and the
//!   indexes of an element, in the order QB64pe's Windows build evaluates them. That is mostly left to right, but
//!   is the order of the old compiler's C++ where it differs from the BASIC text (`FIELD`'s width after its
//!   target's index; `SWAP` of two whole `TYPE` values takes the second place first). A backend where a part's
//!   order could otherwise change the result fixes it.
//! - **Integer overflow wraps** in two's complement (`DIVERGENCES-QB64PE.md` D-001, D-002).

// A new type or operator must be handled everywhere, not fall into a `_ =>` arm (studies\archive\21).
#![warn(clippy::wildcard_enum_match_arm)]

mod dump;
mod lower;
mod validate;

pub use dump::dump;
pub use lower::lower;
pub use validate::validate;

use qb64rust_base::{FileId, Span};

/// The [`Ty`] variants nothing produces yet, and those no value of reaches the IR yet, as patterns, and the reasons
/// their arms give; the numeric variants as patterns, with `_BIT` and without it.
pub use qb64rust_sema::{
    BIT_VALUE_UNREACHABLE, PLACE_ONLY_UNREACHABLE, collection_types, numeric_types, numeric_value_types,
    place_only_types, ref_types,
};
/// The reason in an `unreachable!` arm for [`Ty::Nothing`]: the lowering gives the null reference of the type
/// expected (design D3 of `ref-type`).
pub const NOTHING_UNREACHABLE: &str = "the IR never holds the type of `NOTHING`";
/// Types, operators and conversion kinds are `sema`'s (`studies\archive\20` §3.4): integers by width, floats by width
/// (`F80` is extended precision), strings, user types. They name no C type, so the IR stays ABI-neutral.
pub use qb64rust_sema::{
    BinOp, CollOp, ConvKind as Conv, EnumId, EnumOp, FieldId, ListId, MapId, Member, MemberId, RefField, RefId,
    RefType, TextOp, Ty, TypeId, UnOp, UserType,
};

/// The values an integer type holds.
pub use qb64rust_sema::literal::range as int_range;

/// An item of the program's data: its text, and whether it was written in quotes (the runtime reads a quoted
/// item's text as it is, and takes an unquoted one as a number where a number is read).
pub use qb64rust_sema::DataItem;
/// The fields of the executable's version resource (`$VERSIONINFO`), which the driver writes as they are.
pub use qb64rust_sema::VersionInfo;
/// Which built-in functions are compiled and the rule each follows; the emitter writes a call by its rule.
pub use qb64rust_sema::builtins;
/// Values, places and arguments are `sema`'s typed tree too (design D10 of `m2-arrays-and-types`: the lowering did
/// no work on them, only a variant-for-variant copy). The emitter ignores an [`Expr`]'s `span` and `qb`. Variable and
/// procedure ids are `sema`'s; the IR's variable list is `sema`'s with the lowering's temporaries appended
/// ([`Program::vars`]).
pub use qb64rust_sema::{
    AbsArg, AddressWord, Arg, ArrayRef, Expr, ExprKind, InputSource as Source, MemValue, Place, ProcId, Reference,
    StmtArg, VarId,
};
/// What a variable is, a scalar, a static array or a dynamic one, is `sema`'s decision and type (design D3 of
/// `m2-defxxx-common-arrays`), as is what an allocation does with an array that is allocated already.
pub use qb64rust_sema::{AllocMode, Shape, Sizing, StartBounds};
/// The event of an [`Op::OnEvent`] and the forms of [`Op::Key`] are `sema`'s (design D3 of `m3-events`).
pub use qb64rust_sema::{Event, KeyForm};
/// The `DECLARE LIBRARY` blocks and the C function behind a library procedure are `sema`'s (design D1 of
/// `m3-declare-library`): the names as written. Finding the files they name is the driver's.
pub use qb64rust_sema::{External, Library, LibraryId, LibraryKind, LibraryName, Track};
/// Whether a procedure is a SUB or a FUNCTION of a type, and the optional parts of the runtime a program needs, are
/// `sema`'s as well: the lowering only copied them variant for variant (as it did the values, above).
pub use qb64rust_sema::{LogLevel, ProcKind, Resize, RuntimePart};
/// Where a `PRINT` goes and the values of a `PRINT USING` are `sema`'s too.
pub use qb64rust_sema::{PrintTo, UsingValue};
/// The size of a numeric or user type in memory (the layout of a `TYPE`, `LEN` of a place), and whether a type
/// holds a `STRING` of its own, which has no such size, owns dynamic member arrays, or holds a list or a map.
/// `mem_type` is the type `_MEM` at a pointer's size, whose size the generated C++ checks against libqb's block.
pub use qb64rust_sema::{holds_strings, mem_type, owns_desc, owns_heap, size_of};

/// The table entry of a built-in: its identity in the IR (never a libqb name).
pub use qb64rust_builtins::BuiltinId;

/// A label of one body: its index in that body's [`Body::labels`]. [`Resume::To`] and [`Op::SetHandler`] name
/// labels of the main module ([`Program::main`]); the jumps name labels of their own body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LabelId(pub u32);

/// A position in a body: before statement `at` (at the end when `at` is the number of statements). Labels are
/// positions, not operations; the jumps move between them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    /// The BASIC name in upper case; `None` for a label the lowering made.
    pub name: Option<String>,
    pub line: u32,
    /// In an included file, the line of the main file that `_ERRORLINE` gives there ([`Stmt::include_line`]).
    pub include_line: Option<u32>,
    /// The file of a BASIC label (`None` for one the lowering made).
    pub file: Option<FileId>,
    /// For a line number, the text `last_line` is set to after the label, for `ERL` (design D2 of
    /// `m4-line-numbers-whole-arrays`).
    pub line_number: Option<String>,
    pub at: usize,
    /// A BASIC label above which no `$CHECKING:OFF` is in force has the event check ([`Stmt::checked`]).
    pub checked: bool,
    /// As [`Stmt::catch`], for the label's event check.
    pub catch: Option<ErrorTo>,
}

/// Where `RUN` starts the program again.
#[derive(Clone, Debug, PartialEq)]
pub enum RunTarget {
    /// From its first line: a jump to the start of the main module, from a procedure a new run of it.
    Restart,
    /// At a label of the main module: a jump to it, from a procedure a new run of the main module that starts there.
    Label(LabelId),
    /// The program a file names (a string), which ends this one.
    File(Expr),
}

/// Where a resume continues.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resume {
    /// Run the statement that raised the error again, from its start.
    Retry,
    /// Continue after the statement that raised the error.
    Next,
    /// Continue at a label of the body it stands in: the main module, or the SUB whose statement it is (design D7
    /// of `m4-statements-metacommands`).
    To(LabelId),
}

/// Where a variable lives and how long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Storage {
    /// One for the whole program, seen by the main module (and by procedures through `SHARED`).
    Global,
    /// One for the whole program, seen by one procedure only.
    Static(ProcId),
    /// New on every call of the procedure, zero or empty at the start of the call.
    Local(ProcId),
    /// A parameter: the caller's variable or a copy made for the call ([`Arg`]). Its position is its index in
    /// [`Proc::params`].
    Param(ProcId),
    /// A FUNCTION's result: new on every call, zero or empty at the start; its value at the end is returned.
    Result(ProcId),
    /// A hidden variable the lowering made (the limits of a `FOR`), of the main module (`None`) or of a procedure.
    /// Zero at the start: once for the program in the main module, on every call in a procedure.
    Temp(Option<ProcId>),
}

/// A variable. `name` is the BASIC name in upper case without suffix; two variables may share a name when their
/// types or their storage differ. An array has a [`Shape`] other than `Scalar`: static, with the lower and upper
/// bound of each dimension (first dimension first) known when compiling, or dynamic, with a number of dimensions
/// and no bounds (design D3 of `m2-defxxx-common-arrays`); `ty` is its element type. A static array exists for
/// as long as its storage does; a dynamic one is not allocated until an [`Op::Allocate`] runs, and until then
/// (and after an [`Op::Release`]) an element of it, and its bounds, raise error 9. The IR says what an array is,
/// never how it is held: no descriptor, no size in bytes.
///
/// An array parameter (storage [`Storage::Param`]) is written as a dynamic array and stands, in each call, for
/// the array passed as [`Arg::Array`], which may be static or dynamic: an [`Op::Allocate`] of it raises error 10
/// for a static one, and its `ERASE` is [`Op::EraseParam`]. Its number of dimensions is that of every array
/// passed to it; it has none when nothing in the program says one, and then no array is ever passed.
#[derive(Clone, Debug, PartialEq)]
pub struct Var {
    pub name: String,
    pub ty: Ty,
    pub storage: Storage,
    pub shape: Shape,
    /// An array in conventional memory: one a `VARPTR` or `VARSEG` of the program names. A backend gives its
    /// elements a place there, where `DEF SEG` with `PEEK`, `POKE`, `BLOAD` and `BSAVE` reach them; everything
    /// else about the array is as for any array of its shape.
    pub conventional: bool,
    /// Which of the variables of one name, type and procedure this is: 0, but for the counters of later loops
    /// whose `FOR` lines declare the same name and type ([`sema::Var::instance`]). A backend keeps their names
    /// apart.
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

/// A SUB or FUNCTION.
#[derive(Clone, Debug, PartialEq)]
pub struct Proc {
    /// The BASIC name in upper case without suffix.
    pub name: String,
    pub kind: ProcKind,
    /// One variable per parameter, in order.
    pub params: Vec<VarId>,
    /// The parameters whose value the procedure copies first, so that nothing it does reaches the caller's (OpenSpec
    /// change `parameter-passing`, design 5): the strings, records, lists, maps and arrays without `BYREF`.
    pub copied: Vec<VarId>,
    /// The FUNCTION's result variable.
    pub result: Option<VarId>,
    pub body: Body,
    /// The file and source line of the header, and of the closing `END SUB`/`END FUNCTION` (which may be in another
    /// file).
    pub file: FileId,
    pub line: u32,
    pub end_file: FileId,
    pub end_line: u32,
    /// A procedure of a `DECLARE LIBRARY` block (design D1 of `m3-declare-library`): a function of the library,
    /// called with its parameters, its body empty. Its parameters and result are variables only for the calls'
    /// sake: nothing stores into them. A `BYVAL` parameter takes an [`Arg::Value`] or an [`Arg::Null`], another
    /// one an [`Arg::Ref`] or an [`Arg::Temp`]; only a library procedure takes those two.
    pub external: Option<External>,
}

/// What the error rule and the emitter ask of a value, a place or an argument of the shared tree.
pub trait Facts {
    /// Whether evaluating it may raise a runtime error. Built-in calls and string operations always may (no
    /// per-built-in "cannot raise" flag, `DECISIONS-SMALL.md` 2026-10-29); an element's index check may.
    fn may_raise(&self) -> bool;
    /// Whether it involves strings (string results need temporary cleanup at the statement's end). `p` gives the
    /// types of places passed by reference.
    fn uses_strings(&self, p: &Program) -> bool;
}

impl Facts for Expr {
    fn may_raise(&self) -> bool {
        match &self.kind {
            ExprKind::Int(_) | ExprKind::Float(_) | ExprKind::Str(_) => false,
            ExprKind::Load(place) => Facts::may_raise(place),
            ExprKind::Bound { .. } => true,
            // The index checks on the way to the place; a segment is the array's and reads no element.
            ExprKind::Address { of, .. } => !of.indexes().is_empty(),
            ExprKind::ArrayBytes(_) | ExprKind::Allocated(_) => false,
            // An element given is checked against the bounds.
            ExprKind::Block { index, .. } => !index.is_empty(),
            ExprKind::Convert { how, from } => how.may_raise() || from.may_raise(),
            ExprKind::Unary { operand: from, .. } => from.may_raise(),
            // A conversion and `ENUMNAME$` raise error 5 for a value that is no member.
            ExprKind::EnumLookup { .. } => true,
            ExprKind::Text { text, at, .. } => text.may_raise() || at.as_deref().is_some_and(Expr::may_raise),
            ExprKind::Binary { op, checked, lhs, rhs } => {
                *checked || op_may_raise(*op) || lhs.may_raise() || rhs.may_raise()
            }
            ExprKind::Choice { condition, then, else_ } => {
                condition.may_raise() || then.may_raise() || else_.may_raise()
            }
            ExprKind::Concat(..) | ExprKind::StrCompare { .. } | ExprKind::Call { .. } | ExprKind::CallProc { .. } => {
                true
            }
            // The index checks on the way to the reference; a negative size raises error 301.
            ExprKind::MemOf { of, .. } | ExprKind::AddressOf(of) => !of.indexes().is_empty(),
            ExprKind::MemAt { .. } => true,
            // A block never set, freed, or a region beyond it.
            ExprKind::MemRead { .. } => true,
            // A list's index, and memory running out (design D7 of `lists-and-maps`).
            ExprKind::CollOp { .. } => true,
            // Memory running out as an item is added.
            ExprKind::ListLit { .. } => true,
            ExprKind::Nothing => false,
            // Memory running out as the record is made.
            ExprKind::New { .. } => true,
            ExprKind::RefCompare { lhs, rhs, .. } => lhs.may_raise() || rhs.may_raise(),
            // Error 91 for `NOTHING`.
            ExprKind::Record(_) => true,
        }
    }

    fn uses_strings(&self, p: &Program) -> bool {
        self.ty == Ty::Str
            || match &self.kind {
                ExprKind::Int(_) | ExprKind::Float(_) | ExprKind::Str(_) => false,
                ExprKind::Load(place) => place.uses_strings(p),
                ExprKind::Bound { dim, .. } => dim.as_deref().is_some_and(|d| d.uses_strings(p)),
                ExprKind::Block { index, .. } => index.iter().any(|i| i.uses_strings(p)),
                ExprKind::Address { of, .. } => of.indexes().iter().any(|i| i.uses_strings(p)),
                ExprKind::ArrayBytes(_) | ExprKind::Allocated(_) => false,
                ExprKind::Convert { from, .. }
                | ExprKind::Unary { operand: from, .. }
                | ExprKind::EnumLookup { arg: from, .. } => from.uses_strings(p),
                ExprKind::Text { .. } => true,
                ExprKind::Binary { lhs, rhs, .. }
                | ExprKind::Concat(lhs, rhs)
                | ExprKind::StrCompare { lhs, rhs, .. } => lhs.uses_strings(p) || rhs.uses_strings(p),
                ExprKind::Choice { condition, then, else_ } => {
                    condition.uses_strings(p) || then.uses_strings(p) || else_.uses_strings(p)
                }
                ExprKind::Call { args, .. } => args.iter().flatten().any(|a| a.uses_strings(p)),
                ExprKind::CallProc { args, .. } => args.iter().any(|a| a.uses_strings(p)),
                // An element or a whole array of `STRING * n` is reached through a temporary fixed `qbs`.
                ExprKind::MemOf { of, .. } | ExprKind::AddressOf(of) => {
                    of.indexes().iter().any(|i| i.uses_strings(p))
                        || matches!(of, Reference::Place(Place::Element { array, .. }) | Reference::Array(array)
                            if matches!(p.array_ty(array), Ty::FixedStr(_)))
                }
                ExprKind::MemAt { offset, size } => offset.uses_strings(p) || size.uses_strings(p),
                ExprKind::MemRead { block, offset, .. } => block.uses_strings(p) || offset.uses_strings(p),
                ExprKind::CollOp { place, args, .. } => place.uses_strings(p) || args.iter().any(|a| a.uses_strings(p)),
                ExprKind::ListLit { items, .. } => items.iter().any(|a| a.uses_strings(p)),
                ExprKind::Nothing => false,
                // A `STRING * n` field is stored through a temporary fixed `qbs` over its bytes.
                ExprKind::New { fields, .. } => fields
                    .iter()
                    .any(|(f, v)| v.uses_strings(p) || matches!(p.field(self.ty, *f).ty, Ty::FixedStr(_))),
                ExprKind::RefCompare { lhs, rhs, .. } => lhs.uses_strings(p) || rhs.uses_strings(p),
                ExprKind::Record(from) => from.uses_strings(p),
            }
    }
}

impl Facts for Place {
    /// An element's index may raise error 9; a member's base may be an element.
    fn may_raise(&self) -> bool {
        Place::may_raise(self)
    }

    fn uses_strings(&self, p: &Program) -> bool {
        self.indexes().iter().any(|v| v.uses_strings(p))
    }
}

impl Facts for Arg {
    /// Finding a place passed by reference may raise (its index); a copy as its value does; finding a member
    /// array may (an index on the way to it).
    fn may_raise(&self) -> bool {
        match self {
            Arg::Ref(place) => Facts::may_raise(place),
            // A missing index or key raises error 9, on the way in and on the way back.
            Arg::Item(_) => true,
            Arg::Temp(v, _) | Arg::Value(v) => v.may_raise(),
            Arg::Array(array) => array.may_raise(),
            Arg::Null => false,
        }
    }

    /// A string copy (a temporary), a place whose index involves strings, or a `STRING * n` element or member,
    /// which is passed as a temporary fixed `qbs` over its bytes (`qbs_new_fixed(…,n,1)`, design D6).
    fn uses_strings(&self, p: &Program) -> bool {
        match self {
            Arg::Ref(place) => {
                place.uses_strings(p)
                    || (!matches!(place, Place::Var(_)) && matches!(p.place_ty(place), Ty::FixedStr(_)))
            }
            // A string item's copy is a `qbs` of its own, freed after the call.
            Arg::Item(place) => place.uses_strings(p),
            Arg::Temp(v, _) | Arg::Value(v) => v.uses_strings(p),
            Arg::Array(array) => array.indexes().iter().any(|v| v.uses_strings(p)),
            Arg::Null => false,
        }
    }
}

impl Facts for StmtArg {
    fn may_raise(&self) -> bool {
        match self {
            StmtArg::Value(v) => v.may_raise(),
            StmtArg::Place(place) => Facts::may_raise(place),
            // The index check of the element the bytes start at.
            StmtArg::Block { index, .. } => !index.is_empty(),
            StmtArg::Bytes(place) | StmtArg::Rest(place) => Facts::may_raise(place),
            StmtArg::Word(_) | StmtArg::Absent => false,
        }
    }

    /// A string value, or a place that is a string or whose index involves strings.
    fn uses_strings(&self, p: &Program) -> bool {
        match self {
            StmtArg::Value(v) => v.uses_strings(p),
            StmtArg::Place(place) | StmtArg::Bytes(place) | StmtArg::Rest(place) => {
                place.uses_strings(p) || p.place_ty(place).is_string()
            }
            StmtArg::Block { index, .. } => index.iter().any(|i| i.uses_strings(p)),
            StmtArg::Word(_) | StmtArg::Absent => false,
        }
    }
}

/// Whether the operator itself may raise: `\` and `MOD` by 0 (error 11), `^` with a negative base and a non-integer
/// exponent (error 5).
fn op_may_raise(op: BinOp) -> bool {
    match op {
        BinOp::IDiv | BinOp::Mod | BinOp::Pow => true,
        BinOp::Add
        | BinOp::Sub
        | BinOp::Mul
        | BinOp::Div
        | BinOp::Eq
        | BinOp::Ne
        | BinOp::Lt
        | BinOp::Gt
        | BinOp::Le
        | BinOp::Ge
        | BinOp::And
        | BinOp::Or
        | BinOp::Xor
        | BinOp::Eqv
        | BinOp::Imp
        | BinOp::AndAlso
        | BinOp::OrElse => false,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PrintItem {
    Str(Expr),
    /// Printed as `STR$` of the value plus one space.
    Num(Expr),
    /// Move to the next print zone.
    Zone,
}

/// An allocation that runs inside a statement of items, just before one of its parts ([`Op::Print`],
/// [`Op::PrintUsing`], [`Op::Write`], [`Op::Input`], [`Op::Read`]): what [`Op::Allocate`] does, at that point (the
/// array used without `DIM` below `$DYNAMIC` that the part names first; design D1 of `m4-names-implicit-arrays`).
/// Its error is pending as any error of the part is: the part checks it where it checks its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Allocation {
    pub array: ArrayRef,
    pub bounds: Vec<(Expr, Expr)>,
    pub mode: AllocMode,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// Send output to (and read input from) the console instead of a window.
    SelectConsole,
    /// A store, by the rule of its place (see the crate documentation).
    Assign { place: Place, value: Expr },
    /// Copy the whole value of one place of a user type into another of the same type (design D9 of
    /// `m2-defxxx-common-arrays`): every member, a `STRING` member as a string of its own; a place copied to
    /// itself keeps its value. **The copy is not guarded** (measured, `verification\v24_h_whole`, `v24_x210`):
    /// an index outside its bounds raises error 9 and the copy is made with the array's first element in the
    /// place of the element named, on either side; any other error an index raises leaves its placeholder index.
    ///
    /// `to` is found first, then `from`. For a type without a `STRING` in it each is found once. **For a type
    /// that holds strings ([`holds_strings`]) both are found again for every part of the value**, in
    /// declaration order: a `STRING` member is a part, a member of a user type that holds strings gives its own
    /// parts in its place, any other member is one part (measured, `v24_x306`, `x307`: a FUNCTION in an index is
    /// called once per part; the old compiler's behaviour, listed for review in `SOMEDAY.md`). A member array
    /// goes element by element where its elements are parts: each element of a `STRING` member array is a
    /// part, each element of one of a user type that holds strings gives its own parts, and any other member
    /// array is one part, all its elements together (measured, `v24_x310`).
    CopyWhole { from: Place, to: Place },
    /// Give an array bounds and elements, zero or empty (design D4 of `m2-defxxx-common-arrays`): one lower and
    /// one upper bound per dimension, each an `I64`. In this order (measured, `studies\00` §5):
    ///
    /// 1. a static array raises error 10, and nothing else happens: the bounds are not evaluated;
    /// 2. with [`AllocMode::Dim`], an array that is allocated raises error 10 unless an error is pending, and
    ///    nothing else happens;
    /// 3. the bounds are evaluated in order, lower before upper, first dimension first. **A raising bound does not
    ///    stop the operation**: it goes on with the placeholder value;
    /// 4. a dimension with no element (its upper bound one below its lower bound) raises error 5, and the
    ///    operation goes on: the array is then allocated with these bounds and no element;
    /// 5. a dimension whose upper bound is lower still, and a size the machine cannot hold, end the program ("Out
    ///    of memory"; no handler runs);
    /// 6. the array has the new bounds. Its elements are new; with [`AllocMode::Preserve`] the first elements by
    ///    flat position (first dimension fastest) keep their values, as many as the smaller of the old and the
    ///    new number of elements; with [`AllocMode::Retain`] each element whose indexes lie within both the old
    ///    and the new bounds of every dimension keeps its value at the same indexes. "Old" is the array as it is
    ///    after step 3: a FUNCTION in a bound may have given it other bounds or erased it (`DIVERGENCES-QB64PE.md`
    ///    D-018; the old compiler takes it before step 3 and frees a block twice).
    ///
    /// The array may be static or dynamic. Always may raise.
    ///
    /// The array may be a dynamic member array ([`ArrayRef::Member`] of a [`Member`] that is `dynamic`; design D5
    /// of `m3-typefields`): step 3 comes first, with its error 5 of step 4, and the place it is part of is found
    /// after it, once, and not guarded: an index outside its bounds on the way raises error 9 and the member of
    /// the element at position 0 of that dimension stands in, as it does for an index not evaluated because an
    /// error is pending (measured, `verification\v65_a2`). Step 1 does not apply (it is never static); its number
    /// of dimensions may differ from the one it had after step 3, which gives it new elements whatever the mode.
    Allocate {
        array: ArrayRef,
        bounds: Vec<(Expr, Expr)>,
        mode: AllocMode,
    },
    /// Set every element of an array that is static, or whose bounds stay ([`Sizing::Fixed`]), to zero, an empty
    /// string or NUL bytes; its bounds stay.
    ///
    /// Of a member array ([`ArrayRef::Member`]): the place it is part of is found once, then its elements are
    /// cleared. **Not guarded** (measured, `verification\v24_x312`): an index outside its bounds on the way
    /// raises error 9 and the member array of the element at position 0 of that dimension is cleared, as it is
    /// after any other error an index raises.
    Clear { array: ArrayRef },
    /// Release the elements of a dynamic array: it is not allocated afterwards (every use raises error 9) until an
    /// [`Op::Allocate`] runs. Of an array that is not allocated it does nothing. Of a dynamic member array the
    /// place is found as for [`Op::Allocate`].
    Release { array: ArrayRef },
    /// A variable that is no array gets its type's first value: zero, an empty string, list or map, NUL bytes, no
    /// record, a value of such members (`DIM` in the edition `next` where it may run again).
    Reset { var: VarId },
    /// `ERASE` of an array parameter: [`Op::Clear`] when the array passed in this call is a static one,
    /// [`Op::Release`] when it is dynamic.
    EraseParam { array: VarId },
    /// Copy every element of the array `from` into the array `to` (`to() = from()`; design D3 of
    /// `m3-whole-array-assign`; measured, `studies\00` §5, the `v36` paragraph). Both have one element type and
    /// number of dimensions; each is an array variable or a member array. In this order:
    ///
    /// 1. `to`'s place is found, then `from`'s, each once (an [`ArrayRef::Member`] with indexes on the way: an
    ///    index outside its bounds raises error 9, and the member of the element at position 0 stands in);
    /// 2. **if an error was raised so far, nothing is copied** (`DIVERGENCES-QB64PE.md` D-004: the old compiler copies a
    ///    `STRING` member array through the one of element 0);
    /// 3. both arrays must be allocated (a static array always is, also after `ERASE`) and have, in every
    ///    dimension, the same lower bound and number of elements; else error 9, and nothing is copied, but for
    ///    two array variables of an owner type, which copy the target's number of elements after the error when
    ///    the source has that many, as the old compiler does (`DIVERGENCES-QB64PE.md` D-022: it also does when the source
    ///    has fewer, reading past it);
    /// 4. the same block on both sides (`a() = a()`) copies nothing;
    /// 5. every element is copied deep, by kind: a `STRING` as a string of its own, a user type as
    ///    [`Op::CopyWhole`] copies a value, an owner value with the bounds and elements of each of its dynamic
    ///    member arrays.
    ///
    /// The target keeps its bounds. Always may raise.
    CopyArray { from: ArrayRef, to: ArrayRef },
    /// Copy elements of the array `from` into the array `to` (`_ARRAYCOPY`; design D4 of `m3-arraycopy`; measured,
    /// `studies\00` §5, the `v41` paragraph). Both have one element type: a number type, `_OFFSET`, `STRING * n` or
    /// `STRING`; each is an array variable or a member array. `ranges` is the source's lower and upper bound per
    /// dimension, none for the whole array; `starts` the destination's first indexes, one per dimension, none for
    /// the whole array; each an `I64`. In this order:
    ///
    /// 1. `from`'s place is found, then `to`'s, each once (an [`ArrayRef::Member`] with indexes on the way: an index
    ///    outside its bounds raises error 9, and the member of the element at position 0 stands in; a dynamic
    ///    member that a `REDIM` gave another number of dimensions than declared raises error 9 and is not copied);
    /// 2. every lower bound, then every upper bound, then every start is evaluated, first dimension first. **A
    ///    raising bound or start does not stop the copy**, which goes on with its value;
    /// 3. **if finding a place raised, nothing is copied** (`DIVERGENCES-QB64PE.md` D-004: the old compiler copies
    ///    through the member of element 0);
    /// 4. both arrays must be allocated (a static array always is, also after `ERASE`); every range must lie in
    ///    the source with its lower bound not above its upper; the elements must fit in the destination: from the
    ///    starts, or, with no starts, at the indexes the range gives them (with no ranges either: one dimension,
    ///    the source's own indexes; several, the same bounds on both sides). Else error 9 and nothing is copied;
    /// 5. the elements are copied as if all were read before any is written (the two may overlap or be one
    ///    array): a range's elements to the starts, each coordinate mapped by itself; a whole source in its order
    ///    of elements from the starts; a `STRING` as a string of its own.
    ///
    /// Always may raise.
    ArrayCopy {
        from: ArrayRef,
        to: ArrayRef,
        ranges: Vec<(Expr, Expr)>,
        starts: Vec<Expr>,
    },
    /// Items in order, to the program's destination of text, to the file with a number (an `I32`) or to the
    /// printer ([`PrintTo`]); a raising item skips the rest, including the line end. In a file a
    /// [`PrintItem::Zone`] is 14 columns wide, on the console 10 (the runtime's). Each of `allocs` runs just
    /// before the item of its index (an [`Allocation`]).
    Print {
        to: PrintTo,
        items: Vec<PrintItem>,
        newline: bool,
        allocs: Vec<(usize, Allocation)>,
    },
    /// Formatted output (design D1 of `m3-console-files`; measured, `studies\00` §5, the `v30` paragraph), in this
    /// order:
    ///
    /// 1. to a file: the number is evaluated; an error pending after it ends the statement;
    /// 2. `before` is printed item by item as an [`Op::Print`] with no line end prints it; a raising item ends
    ///    the statement;
    /// 3. `format` (a string) is evaluated, once. An error pending after it ends the statement, with nothing
    ///    more printed to a file and with step 5 on the screen and the printer;
    /// 4. each value in turn: a [`UsingValue::Str`] or [`UsingValue::Num`] is formatted by the next field of the
    ///    format and added to the statement's text (the format starts again when values are left; a field of
    ///    the other kind raises error 13, a format with no field error 5); a [`UsingValue::Blanks`] prints the
    ///    text so far, then its blanks, and empties the text. An error pending after a value goes to step 5;
    /// 5. the text is printed: with a line end if `newline` and no error is pending, else with none. An error
    ///    stays pending.
    ///
    /// **The statement is one unit**: no other rule of the IR for a pending error applies inside it. At least
    /// one value. Always may raise. Each of `allocs` runs just before its part: the parts are numbered `before`'s
    /// items first, then the format, then the values.
    PrintUsing {
        to: PrintTo,
        before: Vec<PrintItem>,
        format: Expr,
        values: Vec<UsingValue>,
        newline: bool,
        allocs: Vec<(usize, Allocation)>,
    },
    /// Name parts of the record buffer of the random file with this number (an `I32`) by strings, in order from
    /// the buffer's first byte (design D3 of `m3-console-files`; measured, `studies\00` §5): each part a place of
    /// type `Str` and a width (an `I32`). The file number is evaluated first; then, part by part, the indexes of
    /// the place before the width, and the part is made a field. **Not guarded:** a raising value does not stop
    /// the operation; the runtime makes no part a field while an error is pending, and a part that goes beyond
    /// the record raises error 50 and ends the naming there (the parts before it are fields). A file that is
    /// not open raises error 52, one that is not random error 54, a negative width error 5; an index outside
    /// its bounds error 9. Always may raise.
    Field { file: Expr, parts: Vec<(Place, Expr)> },
    /// Copy bytes from a memory block into a variable (`_MEMGET block, offset, variable`; design D4 of `m3-mem`).
    /// The block is a place of type `_MEM`, the offset an `_OFFSET`, the target a variable, element, member, whole
    /// array or whole member array of any type but `_BIT` (a variable-length string: its characters, as many as it
    /// holds). In order: the offset is evaluated; a block never set raises error 309; a freed one (its lock's id
    /// changed) 308, a region not within the block 300, and nothing is copied; else the target's bytes are copied.
    /// These errors end the program: no handler runs (measured, `verification\v32_d*`). Always may raise.
    MemGet {
        block: Place,
        offset: Expr,
        target: Reference,
    },
    /// Copy bytes into a memory block (`_MEMPUT`): a [`MemValue::Str`] is evaluated first, then the offset, the
    /// checks of [`Op::MemGet`], and the value's bytes are written (a typed value is evaluated there). Always may
    /// raise.
    MemPut {
        block: Place,
        offset: Expr,
        value: MemValue,
    },
    /// An operation of a list or a map as a statement (design D6 of `lists-and-maps`): the place's indexes and
    /// the arguments in order, then the operation unless an error is pending. Always may raise (design D7).
    CollOp { place: Place, op: CollOp, args: Vec<Expr> },
    /// `list.ToArray a()` (`to_array`) or `list.FromArray a()`: the place's indexes, then the copy unless an error
    /// is pending (`sema`'s `StmtKind::ListArray`). `array` is an array variable of one dimension. May raise.
    ListArray {
        place: Place,
        to_array: bool,
        array: ArrayRef,
    },
    /// Fill bytes of a memory block with a value's bytes, repeated (`_MEMFILL`): a [`MemValue::Str`] is evaluated
    /// first, then the offset and the count (both `_OFFSET`s); a typed value is an argument of the runtime's call
    /// beside them, evaluated after them, as the old compiler's Windows build does (the crate documentation). The
    /// runtime raises error 309 for a block never set, 308 for a freed one, 301 for a negative count or a value of
    /// no bytes, 300 for a region not within the block. Always may raise.
    MemFill {
        block: Place,
        offset: Expr,
        bytes: Expr,
        value: MemValue,
    },
    /// Put a string's characters into the string at a place, at its left or (`right`) at its right, without
    /// changing its length: padded with blanks, or cut at its end. The place is of type `Str` or `FixedStr`
    /// and is found before the value is evaluated; with an error pending after the value nothing is stored.
    /// When the string is a field of a file's record buffer, its part of the buffer is set too, and every
    /// field string of that file is read from the buffer again.
    Lset { right: bool, target: Place, value: Expr },
    /// The items ([`PrintItem::Str`] in double quotes, [`PrintItem::Num`] without blanks) separated by commas, to
    /// the console or to a file, then a line end if `newline`; without it the last item is followed by a comma
    /// too. A raising item skips the rest. Each of `allocs` runs just before the item of its index, after the
    /// separator of the item before it.
    Write {
        to: Option<Expr>,
        items: Vec<PrintItem>,
        newline: bool,
        allocs: Vec<(usize, Allocation)>,
    },
    /// Read one field per target, or (`line`) one whole line into the single string target, from a file or the
    /// console. A numeric target takes the field's value in its own type; a value outside the type's range raises
    /// error 6. The targets are stored in order, each by the rule of its place; see the crate documentation for the
    /// pending-error checks. At least one target; none is of a user type. Each of `allocs` runs just before the
    /// target of its index: from a file before its read, from the console in the phase that evaluates the targets'
    /// indexes, after the prompt and before the line is read.
    Input {
        from: Source,
        line: bool,
        targets: Vec<Place>,
        allocs: Vec<(usize, Allocation)>,
    },
    /// Read the next item of the program's data ([`Program::data`]) into each target in turn, each stored by the
    /// rule of its place. A numeric target takes the item's value in its own type. No point of it checks for a
    /// pending error: see the crate documentation. At least one target; none is of a user type. Each of `allocs`
    /// runs just before the target of its index.
    Read {
        targets: Vec<Place>,
        allocs: Vec<(usize, Allocation)>,
    },
    /// Make the next [`Op::Read`] start at item `at` of [`Program::data`] (at its end: nothing is left to read).
    /// `label` is the BASIC label, in upper case, that gave the position; `None` for the start of the data (`at`
    /// is 0). The emitter may name the position after it.
    Restore { at: usize, label: Option<String> },
    /// End the program (`END`), with the "press any key" prompt of a program with a console. With a code (a number,
    /// `END n`), a pending error is serviced first, then the code is the process's exit code (its low 32 bits).
    End(Option<Expr>),
    /// End the program at once (`SYSTEM`); the code as for [`Op::End`].
    System(Option<Expr>),
    /// End the program at once (`STOP`): as [`Op::System`] without a code, but without its test for `SUB _GL`.
    Stop,
    /// A SUB call; one argument per parameter. Always may raise.
    Call { proc: ProcId, args: Vec<Arg> },
    /// `CALL ABSOLUTE` (design D3 of `qbasic-testcases`): the machine code at `offset` (`_UNSIGNED INTEGER`) in the
    /// `DEF SEG` segment, run by libqb's emulator, with each argument's offset in `dblock` pushed ([`AbsArg`]).
    /// Always may raise.
    CallAbsolute { args: Vec<AbsArg>, offset: Expr },
    /// A built-in statement that is one call of the runtime (design D2 of `m2-builtin-statements`): the built-in by
    /// its table entry, which also says which form was written, and one slot per argument or choice of its template
    /// in template order ([`builtins::stmt_slots`]). The values are evaluated in order; the call is made also after
    /// a raising one. Always may raise.
    Builtin { id: BuiltinId, args: Vec<StmtArg> },
    /// Leave the procedure (`EXIT SUB`, `EXIT FUNCTION`); a FUNCTION returns its result variable's value.
    Exit,
    /// Make the statements from a label the program's error handler, or (`None`) remove it. One handler for the
    /// whole program, also when set inside a procedure.
    SetHandler(Option<LabelId>),
    /// Keep the active handler (none too) at the front of the program's list of kept handlers, then make the
    /// statements from a label of the main module the handler (`ON ERROR GOTO _NEWHANDLER label`). `SetHandler(None)`
    /// empties the list.
    NewHandler(LabelId),
    /// Make the handler kept last the handler again and drop it from the list; with none kept, no handler
    /// (`ON ERROR GOTO _LASTHANDLER`).
    LastHandler,
    /// `RUN` (design D5 of `m4-statements-metacommands`): resets the screen and the runtime as `sub_run_init` does
    /// and clears every variable as `CLEAR` does, then starts the program again ([`RunTarget`]).
    Run(RunTarget),
    /// `PALETTE USING` (design D11 of `m4-statements-metacommands`): the palette from the elements of `array` (of
    /// `bits` 16 or 32), from the element `index` gives or the array's first.
    PaletteUsing { array: VarId, index: Vec<Expr>, bits: u8 },
    /// Raise the runtime error with this number (an `I32`).
    Raise(Expr),
    /// `ERROR n, message$`: [`Op::Raise`] with a message of its own, a `Str` (spec `language/error-handling`, "ERROR with
    /// a message"). Nothing is raised once a part of it has raised an error.
    RaiseText(Expr, Expr),
    /// An entry of the runtime's log at `level` with the message `msg` (a `Str`), naming the statement's file,
    /// procedure and line (`_LOGINFO msg$` and the others; design D2 of `m4-handlers-logging-checking`).
    Log { level: LogLevel, msg: Expr },
    /// End the running handler and continue as stated; outside a handler it raises error 20.
    Resume(Resume),
    /// Continue at a label of this body; not taken while an error is pending.
    Jump(LabelId),
    /// Continue at a label of this body when `cond` (a number) is zero or non-zero as `when` says; otherwise go on
    /// with the next operation. `on_error` says what a pending error does.
    Branch {
        cond: Expr,
        when: When,
        to: LabelId,
        on_error: OnError,
    },
    /// The start of a `TRY` block: an error still pending, from statements with checking off before it, is handled
    /// here, since the block takes none of it.
    TryStart,
    /// From here the body runs `level` `CATCH` parts deep, and an error is waited for as `takes` says: at the start
    /// of a `TRY` part, at the end of a `CATCH` part, and before a jump that leaves either. Where a `CATCH` part ends,
    /// `ERR` is again what it was before it (design D4 and D5 of `try-catch`).
    TryState { level: u32, takes: Takes },
    /// The end of a `TRY` part, or a jump out of it: an error still pending, from statements with checking off, goes
    /// to [`Stmt::catch`]. One that goes to no `FINALLY` part ([`ErrorTo::Finally`]) is handled here.
    TryEnd,
    /// The start of the `CATCH` part that makes the body `level` parts deep: the pending error becomes `ERR` and is
    /// pending no more. `takes` as for [`Op::TryState`].
    Catch { level: u32, takes: Takes },
    /// A way out of a block with a `FINALLY` part: continue at the part, which starts at `to`, and after it at the way
    /// `way` of its [`Op::FinallyEnd`]; 0 is the statement after that. `slot` is how many `FINALLY` parts of the body
    /// stand around the block (design D2 of `try-finally`).
    Leave { slot: u32, way: u32, to: LabelId },
    /// The start of a `FINALLY` part: a pending error waits until the part ends, and the state is that of
    /// [`Op::TryState`].
    Finally { slot: u32, level: u32, takes: Takes },
    /// The end of the `FINALLY` part that starts at `at`: the error that waits goes on to [`Stmt::catch`], out of the
    /// procedure, or, when nothing takes it, to the report that ends the program. Without one the program continues at
    /// the label of the way it came, or after this statement.
    FinallyEnd { slot: u32, at: LabelId, ways: Vec<LabelId> },
    /// Evaluate and store each value in order, every store made also after a raising value; then the statement
    /// rule as for [`Op::Assign`]. (A `FOR` header: all its limits are stored before an error is serviced.)
    AssignAll(Vec<(VarId, Expr)>),
    /// The next value of a `FOR` that counts exactly ([`sema::StmtKind::For`](qb64rust_sema::StmtKind::For)): `value +
    /// step` into the temporary `next`, and into `fits` -1 when the type of the counter, `counter`, holds the sum and 0
    /// when not: for a fraction, when it is infinite there. An integer `next` has that type, a fraction may be wider. It
    /// raises no error of its own.
    NextCount {
        value: Expr,
        step: Expr,
        next: VarId,
        counter: Ty,
        fits: VarId,
    },
    /// Continue at a label of this body; a [`Op::Return`] without label comes back after this statement. One
    /// stack of pending `GOSUB`s for the whole program. Not taken while an error is pending.
    Gosub(LabelId),
    /// Back to after the last pending [`Op::Gosub`], also one made in another body (`None`), or forget it and
    /// continue at a label of the main module (`Some`). Raises error 3 when no `GOSUB` is pending.
    Return(Option<LabelId>),
    /// Set the handler of an event (design D3 of `m3-events`): the operands are evaluated in order, then the event's
    /// handler is replaced. The handler runs when the runtime services the event at a statement boundary (not
    /// while an error handler runs, not while the same event's handler runs): a label of the main module as a
    /// `GOSUB` from there, whatever body set it up, or a SUB with the argument evaluated here. A timer number that
    /// is not allocated, or a key outside 1 to 31, raises error 5. Always may raise.
    OnEvent { event: Event, handler: EventHandler },
    /// `KEY ON`, `KEY OFF`, `KEY LIST` or `KEY n, text$`; a soft key's number outside its range raises error 5.
    /// Always may raise.
    Key(KeyForm),
}

/// The handler of an [`Op::OnEvent`].
#[derive(Clone, Debug, PartialEq)]
pub enum EventHandler {
    /// A label of the main module ([`Body::labels`] of [`Program::main`]).
    Label(LabelId),
    /// A SUB with no parameter or one of an integer type, and its argument (an `I64`) for it.
    Sub { proc: ProcId, arg: Option<Expr> },
}

impl Op {
    /// Whether this operation may raise a runtime error.
    pub fn may_raise(&self) -> bool {
        match self {
            Op::SelectConsole
            | Op::End(None)
            | Op::System(None)
            | Op::Stop
            | Op::Exit
            | Op::SetHandler(_)
            | Op::NewHandler(_)
            | Op::LastHandler
            | Op::Jump(_)
            | Op::Gosub(_)
            | Op::Restore { .. }
            | Op::TryStart
            | Op::TryState { .. }
            | Op::TryEnd
            | Op::Catch { .. }
            | Op::Leave { .. }
            | Op::Finally { .. }
            | Op::FinallyEnd { .. }
            | Op::Reset { .. }
            | Op::EraseParam { .. } => false,
            // The place a member array is part of may be an element.
            Op::Clear { array } | Op::Release { array } => array.may_raise(),
            // `RESUME` outside a handler raises error 20, `RETURN` with no `GOSUB` pending error 3.
            Op::Call { .. }
            | Op::CallAbsolute { .. }
            | Op::Builtin { .. }
            | Op::OnEvent { .. }
            | Op::Key(_)
            | Op::Raise(_)
            | Op::RaiseText(..)
            | Op::Resume(_)
            | Op::Run(_)
            | Op::PaletteUsing { .. }
            | Op::Return(_)
            | Op::Allocate { .. }
            | Op::CopyArray { .. }
            | Op::ArrayCopy { .. }
            | Op::MemGet { .. }
            | Op::MemPut { .. }
            | Op::MemFill { .. }
            | Op::CollOp { .. }
            | Op::ListArray { .. } => true,
            Op::Assign { place, value } => place.may_raise() || value.may_raise(),
            Op::CopyWhole { from, to } => from.may_raise() || to.may_raise(),
            Op::AssignAll(stores) => stores.iter().any(|(_, v)| v.may_raise()),
            Op::NextCount { value, step, .. } => value.may_raise() || step.may_raise(),
            Op::Branch { cond, .. } => cond.may_raise(),
            Op::Log { msg, .. } => msg.may_raise(),
            Op::End(Some(code)) | Op::System(Some(code)) => code.may_raise(),
            // A file may not be open, a console input may meet the end of the input, the data may be used up; a
            // format may have no field for a value; a printer may not be there.
            Op::Print {
                to: PrintTo::File(_) | PrintTo::Printer,
                ..
            }
            | Op::PrintUsing { .. }
            | Op::Field { .. }
            | Op::Lset { .. }
            | Op::Write { to: Some(_), .. }
            | Op::Input { .. }
            | Op::Read { .. } => true,
            Op::Print {
                to: PrintTo::Screen,
                items,
                allocs,
                ..
            }
            | Op::Write {
                to: None,
                items,
                allocs,
                ..
            } => {
                !allocs.is_empty()
                    || items.iter().any(|i| match i {
                        PrintItem::Str(v) | PrintItem::Num(v) => v.may_raise(),
                        PrintItem::Zone => false,
                    })
            }
        }
    }

    /// What this operation stores into the program's variables (design D5 of `value-trace`), in the order it
    /// stores; empty for an operation that stores nothing. Every operation is placed here: the `match` has no `_`
    /// arm, so a new operation does not compile until it says what it stores.
    ///
    /// A call of a FUNCTION of the program inside one of the operation's values ([`ExprKind::CallProc`]) is not
    /// listed. It is a call wherever it stands, with the arguments of [`Store::Call`].
    pub fn stores(&self, p: &Program) -> Vec<Store<'_>> {
        fn bulk(allocs: &[(usize, Allocation)]) -> Vec<Store<'_>> {
            allocs
                .iter()
                .map(|(_, a)| Store::Bulk(Target::Array(&a.array)))
                .collect()
        }
        match self {
            Op::SelectConsole
            | Op::End(_)
            | Op::System(_)
            | Op::Stop
            | Op::Exit
            | Op::SetHandler(_)
            | Op::NewHandler(_)
            | Op::LastHandler
            | Op::Raise(_)
            | Op::RaiseText(..)
            | Op::Log { .. }
            | Op::Resume(_)
            | Op::Jump(_)
            | Op::Branch { .. }
            | Op::Gosub(_)
            | Op::Return(_)
            | Op::OnEvent { .. }
            | Op::Key(_)
            | Op::Restore { .. }
            | Op::TryStart
            | Op::TryState { .. }
            | Op::TryEnd
            | Op::Catch { .. }
            | Op::Leave { .. }
            | Op::Finally { .. }
            | Op::FinallyEnd { .. }
            // It reads the array.
            | Op::PaletteUsing { .. }
            // It frees the elements and stores none.
            | Op::Release { .. } => Vec::new(),
            Op::Assign { place, value } => match value.ty {
                // The bytes of a whole value: a block a built-in gives, or a user type read by `_MEMGET`.
                Ty::User(_) => vec![Store::Bulk(Target::Place(place))],
                // An enum never reaches the IR (the lowering makes it `LONG`); its arm stands beside `LONG`'s.
                numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | collection_types!() | ref_types!() => {
                    vec![Store::ByName(Target::Place(place))]
                }
            },
            Op::AssignAll(stores) => stores.iter().map(|(v, _)| Store::ByName(Target::Var(*v))).collect(),
            Op::NextCount { next, fits, .. } => {
                [next, fits].map(|v| Store::ByName(Target::Var(*v))).into()
            }
            Op::Lset { target, .. } => vec![Store::ByName(Target::Place(target))],
            Op::Input { targets, allocs, .. } | Op::Read { targets, allocs } => {
                let mut out = bulk(allocs);
                out.extend(targets.iter().map(|t| Store::ByName(Target::Place(t))));
                out
            }
            Op::MemGet { target, .. } => match target {
                Reference::Place(place) => vec![Store::ByName(Target::Place(place))],
                Reference::Array(array) => vec![Store::Bulk(Target::Array(array))],
            },
            Op::CopyWhole { to, .. } => vec![Store::Whole(to)],
            // The list's or map's items change: counted, with the count read again after (design D14 of
            // `lists-and-maps`).
            Op::CollOp { place, .. } => vec![Store::Bulk(Target::Place(place))],
            Op::ListArray {
                place, to_array, array, ..
            } => {
                if *to_array {
                    vec![Store::Bulk(Target::Array(array))]
                } else {
                    vec![Store::Bulk(Target::Place(place))]
                }
            }
            Op::Call { proc, args } => {
                if p.proc(*proc).external.is_some() {
                    vec![Store::Address]
                } else {
                    vec![Store::Call { proc: *proc, args }]
                }
            }
            Op::Clear { array } | Op::Allocate { array, .. } => vec![Store::Bulk(Target::Array(array))],
            Op::EraseParam { array } => vec![Store::Bulk(Target::Var(*array))],
            Op::Reset { var } => match p.var(*var).ty {
                numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) => vec![Store::ByName(Target::Var(*var))],
                Ty::User(_) | collection_types!() | ref_types!() => vec![Store::Bulk(Target::Var(*var))],
            },
            Op::CopyArray { to, .. } | Op::ArrayCopy { to, .. } => vec![Store::Bulk(Target::Array(to))],
            Op::Print { allocs, .. } | Op::PrintUsing { allocs, .. } | Op::Write { allocs, .. } => bulk(allocs),
            // `RUN` clears every variable. `FIELD` makes each string a part of the file's record buffer.
            Op::MemPut { .. } | Op::MemFill { .. } | Op::CallAbsolute { .. } | Op::Run(_) | Op::Field { .. } => {
                vec![Store::Address]
            }
            Op::Builtin { id, args } => builtin_stores(*id, args),
        }
    }
}

/// One store of an operation ([`Op::stores`]), by its group (design D5 of `value-trace`).
#[derive(Clone, Debug, PartialEq)]
pub enum Store<'a> {
    /// A store into one variable, element or member, by its name.
    ByName(Target<'a>),
    /// A store into every member of the value at a place: a copy of a whole user type.
    Whole(&'a Place),
    /// A call of a SUB of the program: it may store into each [`Arg::Ref`] and [`Arg::Array`] argument.
    Call { proc: ProcId, args: &'a [Arg] },
    /// A store into many elements at once, or into the bytes of a whole value.
    Bulk(Target<'a>),
    /// A store at an address, which no name of the operation stands for.
    Address,
}

/// What a [`Store`] stores into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target<'a> {
    Var(VarId),
    Place(&'a Place),
    Array(&'a ArrayRef),
}

/// [`Op::stores`] of a built-in statement, by the runtime's entry it calls.
fn builtin_stores(id: BuiltinId, args: &[StmtArg]) -> Vec<Store<'_>> {
    use builtins::StmtRule;
    let places = || {
        args.iter()
            .filter_map(|a| match a {
                StmtArg::Place(place) => Some(Store::ByName(Target::Place(place))),
                StmtArg::Value(_)
                | StmtArg::Block { .. }
                | StmtArg::Bytes(_)
                | StmtArg::Rest(_)
                | StmtArg::Word(_)
                | StmtArg::Absent => None,
            })
            .collect()
    };
    let callname = id.get().callname;
    match builtins::stmt_find(id).map(|form| form.rule) {
        // `SWAP a, b`, `MID$(a$, …) = …`, `ASC(a$, …) = …`: each place given is stored into.
        Some(StmtRule::Swap | StmtRule::MidAssign | StmtRule::AscAssign) => places(),
        // `GET #` reads into its variable: one place, a whole array, or the file's `FIELD` buffer. `PUT #` stores
        // nothing.
        Some(StmtRule::File) if callname == "sub_get" => match args.get(2) {
            Some(StmtArg::Bytes(place)) => vec![Store::ByName(Target::Place(place))],
            Some(StmtArg::Block { array, .. }) => vec![Store::Bulk(Target::Var(*array))],
            Some(StmtArg::Value(_) | StmtArg::Place(_) | StmtArg::Rest(_) | StmtArg::Word(_) | StmtArg::Absent)
            | None => vec![Store::Address],
        },
        // A graphics `GET` writes the screen's bytes from an element to the array's end.
        Some(StmtRule::Graphics) if callname == "sub_graphics_get" => vec![Store::Address],
        Some(StmtRule::Plain) if matches!(callname, "sub_poke" | "sub_bload" | "sub__memcopy" | "sub_clear") => {
            vec![Store::Address]
        }
        Some(StmtRule::Plain | StmtRule::Close | StmtRule::File | StmtRule::Graphics | StmtRule::Log(_)) | None => {
            Vec::new()
        }
    }
}

/// When an [`Op::Branch`] is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    Zero,
    NonZero,
}

/// What a pending error does to an [`Op::Branch`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnError {
    /// Not taken while an error is pending (`IF`, `WHILE`, `DO`, `LOOP` conditions).
    Skip,
    /// Taken or not by the value, which after a raising condition is the placeholder (`ELSEIF`, measured).
    UseValue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stmt {
    pub span: Span,
    pub line: u32,
    /// In an included file, the line of the main file that `_ERRORLINE` gives there: that of the `$INCLUDE` that
    /// brought the outermost included file in; `None` in the main file.
    pub include_line: Option<u32>,
    pub ops: Vec<Op>,
    pub may_raise: bool,
    /// Made by the lowering for a block, standing for no source statement of its own: the jump at the end of a
    /// `THEN` part and the end of a `CASE`. A coverage build gives it no counter (design D1 of `cws-whole-game`).
    pub own: bool,
    /// No `$CHECKING:OFF` is in force (a statement the lowering made for a block: at the block's header). Below OFF
    /// the statement is written without its event check and its index checks (design D3, D4 of
    /// `m4-handlers-logging-checking`).
    pub checked: bool,
    /// Where `RESUME NEXT` goes after an error that this statement's boundary services, when not to the statement
    /// after it: with the fix `resume-after-block` (spec `compiler/fixes`), the end of the block whose header's
    /// condition this statement tests (`IF`, `ELSEIF`, `WHILE`, `DO WHILE`, `DO UNTIL`). `None` otherwise, the rule
    /// of the module comment.
    pub next: Option<LabelId>,
    /// A statement of a file where the extension `TRYCATCH` is on: once an error is pending, an assignment stores
    /// nothing (spec `language/try-blocks`, "A failing statement stores nothing") and a built-in statement is not
    /// carried out. False for what the lowering makes for a block.
    pub keeps: bool,
    /// The part of the innermost `TRY` block of the body that takes the statement's error (design D3 of `try-catch` and of
    /// `try-finally`): an error that a block takes goes on there instead of being serviced. In a procedure, one of a
    /// statement that has none leaves the procedure when a caller waits for it ([`Takes`]).
    pub catch: Option<ErrorTo>,
}

/// Where the error of a statement in a part of a `TRY` block goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorTo {
    /// To the `CATCH` part that starts at the label, always.
    Catch(LabelId),
    /// To the `FINALLY` part that starts at the label, from which it goes on ([`Op::FinallyEnd`]): when someone waits for
    /// it. Otherwise it is handled where it was raised.
    Finally(LabelId),
}

impl ErrorTo {
    pub fn label(self) -> LabelId {
        match self {
            ErrorTo::Catch(l) | ErrorTo::Finally(l) => l,
        }
    }
}

/// Who waits for an error, of the parts of the body that are open (design D3 of `try-finally`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// None of this body: whoever waits around it, if anyone.
    Around,
    /// Only `FINALLY` parts, which wait for every error where [`Settings::errors_end`] is set, and otherwise for one that
    /// goes to a `CATCH` around the body.
    Finally,
    /// The `CATCH` of a `TRY` part.
    Catch,
}

/// A sequence of statements: the main module's, or a procedure's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    /// The body's own labels in source order, then the labels the lowering made.
    pub labels: Vec<Label>,
    pub stmts: Vec<Stmt>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Program {
    /// Every variable, of every storage class.
    pub vars: Vec<Var>,
    /// Procedures in definition order.
    pub procs: Vec<Proc>,
    pub main: Body,
    /// The user types; a type's layout is the emitter's.
    pub types: Vec<UserType>,
    /// The enums, for the tables of [`ExprKind::EnumLookup`] (design D8 of `extensions-switch-enum`). A value of
    /// one is a `LONG` here.
    pub enums: Vec<qb64rust_sema::Enum>,
    /// The item type of each list type, by its `ListId` (design D3 of `lists-and-maps`); an enum's is `LONG`.
    pub lists: Vec<Ty>,
    /// The key type and the item type of each map type, by its `MapId`.
    pub maps: Vec<(Ty, Ty)>,
    /// The shared record types, by their `RefId` (design D3 of `ref-type`); an enum's field is `LONG`.
    pub refs: Vec<RefType>,
    /// The program's data: the items of every `DATA` statement, in the order [`Op::Read`] takes them. How they are
    /// stored in the executable is the emitter's.
    pub data: Vec<DataItem>,
    /// Allocations of arrays of [`Storage::Global`] in `Dim` mode with these bounds (each pair a dimension's),
    /// run when the program starts after every array's own start (`sema`'s [`qb64rust_sema::Program`]'s
    /// `start_allocations`: `STATIC a(n)` beside a shared array of the name). The array is allocated already
    /// when it is static, and its program then ends at the start with error 10, before any handler is set.
    pub start_allocations: Vec<(VarId, StartBounds)>,
    /// The first values of `STATIC` scalars (`sema`'s [`qb64rust_sema::Program`]'s `start_values`): each a literal,
    /// stored when the program starts after the variable's allocation, and again where `CLEAR` resets it.
    pub start_values: Vec<(VarId, Expr)>,
    /// The variables and arrays of [`Storage::Global`] whose values `CHAIN` hands to the program it starts, in the
    /// order they are written (`COMMON`). The program started reads them by its own list, before its first
    /// statement. None is a `_BIT` or holds strings in a `TYPE`, but for an array without a number of dimensions.
    pub commons: Vec<VarId>,
    /// A call passes an element of a resizable array, or a member of one, by reference: a resize of the array is then
    /// error 10 until the call has ended.
    pub lends: bool,
    /// The `DECLARE LIBRARY` blocks in file order; [`External::library`] indexes it. A `DYNAMIC` library is loaded,
    /// and each of its functions found, when the program starts: a library that cannot be loaded raises error
    /// 259, a function it does not hold error 260, before the first statement (measured, `verification\v37_j`).
    pub libraries: Vec<Library>,
    pub settings: Settings,
    /// The platform the program is built for, as `sema` was given it. A backend takes the size of a pointer
    /// from it ([`Program::pointer_bytes`], design D1 of `wasm-pointer-width`).
    pub platform: qb64rust_base::Platform,
    /// What the program's strings hold (OpenSpec change `utf8-strings`, design D2), which [`ExprKind::Text`] reads.
    pub strings: qb64rust_base::StringEncoding,
    /// The helper headers of the standard modules the program imports, by name (design D6 of `utf8-strings`).
    pub helpers: Vec<&'static str>,
}

/// What a program needs around its statements (design D3 of `m2-console-screenhide`): where its text goes at the
/// start, and the optional parts of the runtime its built-ins use. How a backend provides them (start-up variables,
/// build flags) is the backend's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// The program has a console: [`Op::SelectConsole`] may be used, and text sent to the console reaches
    /// standard output.
    pub console: bool,
    /// The program has a window. Without one, the console is the only place for its text.
    pub window: bool,
    /// The window is hidden when the program starts. Recorded for a program without a window too, as the old
    /// compiler does.
    pub window_hidden: bool,
    /// Assertions are checked (`$ASSERTS`): an `_ASSERT` whose condition is 0 raises an error.
    pub asserts: bool,
    /// Whether the user may resize the window and how the screen is scaled to it (`$RESIZE`).
    pub resize: Resize,
    /// The optional parts of the runtime the program's built-ins need, in order.
    pub runtime_parts: std::collections::BTreeSet<RuntimePart>,
    /// The program calls `_COMPILEDATE$` or `_COMPILETIME$`: its executable is never reused from a build cache.
    pub compile_stamp: bool,
    /// The executable carries an icon (`$EXEICON`). Its file is the driver's to find, from the checked program.
    pub exe_icon: bool,
    /// The executable carries a version resource and a manifest (`$VERSIONINFO`).
    pub version_info: Option<VersionInfo>,
    /// `$ERRORLOCATION:ON`: the program records each statement's line before it runs, so that a critical error's
    /// message names it (design D6 of `m4-builtins-remaining`). How is the backend's (`error_track_line` in C++).
    pub error_location: bool,
    /// The edition `next`: an error that no `TRY` block takes runs the open `FINALLY` parts, and then the program reports
    /// it and ends (design D3 and D7 of `try-finally`). In the edition `qb64pe` it is handled where it was raised, and
    /// the program may go on.
    pub errors_end: bool,
    /// The edition `next`: each part of a statement is evaluated once, from left to right, and the store comes last
    /// (OpenSpec change `next-evaluation-order`). In the edition `qb64pe` the parts keep the order of QB64pe's Windows
    /// build.
    pub source_order: bool,
    /// The fixes the program is built with (spec `compiler/fixes`), as `sema` was given them.
    pub fixes: qb64rust_base::fixes::Fixes,
}

impl Program {
    pub fn user_type(&self, id: TypeId) -> &UserType {
        &self.types[id.0 as usize]
    }

    /// The size of a pointer in the built program, in bytes: 8 on Windows and Linux, 4 on the wasm target.
    pub fn pointer_bytes(&self) -> u32 {
        self.platform.pointer_bytes()
    }

    /// Whether `t` is the predefined type `_MEM`, a memory block (design D1 of `m3-mem`): the runtime's block,
    /// 56 bytes (40 where a pointer is 4 bytes), whose members are its address, size, lock, type value, element
    /// size, image and sound.
    pub fn is_mem(&self, t: Ty) -> bool {
        matches!(t, Ty::User(id) if self.types.get(id.0 as usize).is_some_and(|u| u.name == qb64rust_sema::MEM_TYPE))
    }

    /// The member of a place of user type `base`.
    pub fn member(&self, base: Ty, m: MemberId) -> &Member {
        let Ty::User(t) = base else {
            panic!("a member of a place of type {base:?}");
        };
        &self.user_type(t).members[m.0 as usize]
    }

    /// The type of a place.
    pub fn place_ty(&self, p: &Place) -> Ty {
        match p {
            Place::Var(v) => self.var(*v).ty,
            Place::Element { array, .. } => self.array_ty(array),
            Place::Member { base, member } => self.member(self.place_ty(base), *member).ty,
            Place::Item { base, .. } => self.item_ty(self.place_ty(base)),
            Place::Field { record, field } => self.field(record.ty, *field).ty,
        }
    }

    /// The field `field` of the shared record type `t`.
    pub fn field(&self, t: Ty, field: FieldId) -> &RefField {
        let Ty::Ref { id, .. } = t else {
            panic!("a field of a value of type {t:?}")
        };
        &self.refs[id.0 as usize].fields[field.0 as usize]
    }

    /// The item type of a list, or the value type of a map.
    pub fn item_ty(&self, coll: Ty) -> Ty {
        match coll {
            Ty::List(id) => self.lists[id.0 as usize],
            Ty::Map(id) => self.maps[id.0 as usize].1,
            t @ (numeric_types!() | Ty::Str | Ty::FixedStr(_) | Ty::Enum(_) | Ty::User(_) | ref_types!()) => {
                panic!("an item of a place of type {t:?}")
            }
        }
    }

    /// The type of an array's elements.
    pub fn array_ty(&self, a: &ArrayRef) -> Ty {
        match a {
            ArrayRef::Var(v) => self.var(*v).ty,
            ArrayRef::Member { base, member } => self.member(self.place_ty(base), *member).ty,
        }
    }

    /// The member an [`ArrayRef::Member`] names: `member` of a place `base`.
    pub fn member_of(&self, base: &Place, member: MemberId) -> &Member {
        self.member(self.place_ty(base), member)
    }

    pub fn var(&self, id: VarId) -> &Var {
        &self.vars[id.0 as usize]
    }

    pub fn proc(&self, id: ProcId) -> &Proc {
        &self.procs[id.0 as usize]
    }

    pub fn library(&self, id: LibraryId) -> &Library {
        &self.libraries[id.0 as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expr(ty: Ty, kind: ExprKind) -> Expr {
        Expr {
            span: Span::new(FileId(0), 0, 0),
            ty,
            qb: ty,
            kind,
        }
    }

    fn var(name: &str, storage: Storage, shape: Shape) -> Var {
        Var {
            name: name.into(),
            ty: Ty::I32,
            storage,
            shape,
            conventional: false,
            instance: 0,
            sizing: Sizing::Old,
        }
    }

    /// A program with a variable `G`, an array `A` and a SUB `S (P)`.
    fn program() -> Program {
        Program {
            vars: vec![
                var("G", Storage::Global, Shape::Scalar),
                var("A", Storage::Global, Shape::Static { bounds: vec![(0, 3)] }),
                var("P", Storage::Param(ProcId(0)), Shape::Scalar),
            ],
            procs: vec![Proc {
                name: "S".into(),
                kind: ProcKind::Sub,
                params: vec![VarId(2)],
                copied: Vec::new(),
                result: None,
                body: Body::default(),
                file: FileId(0),
                line: 1,
                end_file: FileId(0),
                end_line: 2,
                external: None,
            }],
            ..Program::default()
        }
    }

    /// One operation of each group of design D5 of `value-trace`, and `Release` in none.
    #[test]
    fn stores_places_each_operation_in_its_group() {
        let p = program();
        let g = Place::Var(VarId(0));
        let a = ArrayRef::Var(VarId(1));
        let one = || expr(Ty::I32, ExprKind::Int(1));
        // By name.
        let assign = Op::Assign {
            place: g.clone(),
            value: one(),
        };
        assert_eq!(assign.stores(&p), [Store::ByName(Target::Place(&g))]);
        let limits = Op::AssignAll(vec![(VarId(0), one())]);
        assert_eq!(limits.stores(&p), [Store::ByName(Target::Var(VarId(0)))]);
        // Every member of a value.
        let copy = Op::CopyWhole {
            from: g.clone(),
            to: g.clone(),
        };
        assert_eq!(copy.stores(&p), [Store::Whole(&g)]);
        // A call.
        let args = vec![Arg::Ref(g.clone())];
        let call = Op::Call {
            proc: ProcId(0),
            args: args.clone(),
        };
        assert_eq!(
            call.stores(&p),
            [Store::Call {
                proc: ProcId(0),
                args: &args
            }]
        );
        let reset = Op::Reset { var: VarId(0) };
        assert_eq!(reset.stores(&p), [Store::ByName(Target::Var(VarId(0)))]);
        // Bulk stores.
        let clear = Op::Clear { array: a.clone() };
        assert_eq!(clear.stores(&p), [Store::Bulk(Target::Array(&a))]);
        assert_eq!(
            Op::EraseParam { array: VarId(1) }.stores(&p),
            [Store::Bulk(Target::Var(VarId(1)))]
        );
        // Stores at an address.
        assert_eq!(Op::Run(RunTarget::Restart).stores(&p), [Store::Address]);
        let absolute = Op::CallAbsolute {
            args: Vec::new(),
            offset: one(),
        };
        assert_eq!(absolute.stores(&p), [Store::Address]);
        // None.
        assert_eq!(Op::Release { array: a.clone() }.stores(&p), []);
        assert_eq!(Op::Stop.stores(&p), []);
    }

    /// A built-in statement is placed by the runtime's entry it calls.
    #[test]
    fn stores_of_built_in_statements() {
        let p = program();
        let g = Place::Var(VarId(0));
        let one = || StmtArg::Value(expr(Ty::I32, ExprKind::Int(1)));
        let form = |name: &str, callname: &str| {
            builtins::stmt_lookup(name, false)
                .into_iter()
                .map(|f| f.id)
                .find(|id| id.get().callname == callname)
                .unwrap_or_else(|| panic!("no statement {name} that calls {callname}"))
        };
        let swap = Op::Builtin {
            id: form("SWAP", "sub_stub"),
            args: vec![StmtArg::Place(g.clone()), StmtArg::Place(g.clone())],
        };
        let by_name = Store::ByName(Target::Place(&g));
        assert_eq!(swap.stores(&p), [by_name.clone(), by_name.clone()]);
        let poke = Op::Builtin {
            id: form("POKE", "sub_poke"),
            args: vec![one(), one()],
        };
        assert_eq!(poke.stores(&p), [Store::Address]);
        // `GET #1, , g` stores into `g`; `GET #1` into the file's `FIELD` buffer; `PUT #1, , g` stores nothing.
        let file = |name: &str, callname: &str, variable: StmtArg| Op::Builtin {
            id: form(name, callname),
            args: vec![one(), StmtArg::Absent, variable],
        };
        assert_eq!(file("GET", "sub_get", StmtArg::Bytes(g.clone())).stores(&p), [by_name]);
        assert_eq!(file("GET", "sub_get", StmtArg::Absent).stores(&p), [Store::Address]);
        assert_eq!(file("PUT", "sub_put", StmtArg::Bytes(g.clone())).stores(&p), []);
        let block = StmtArg::Block {
            array: VarId(1),
            index: Vec::new(),
        };
        assert_eq!(
            file("GET", "sub_get", block).stores(&p),
            [Store::Bulk(Target::Var(VarId(1)))]
        );
    }
}
