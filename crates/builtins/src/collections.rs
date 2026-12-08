//! The operations of a list and a map (OpenSpec change `lists-and-maps`, design D6): one table, which `sema`
//! resolves from, the formatter spells from and the language server completes and hovers from. An operation is
//! written after a list or map place and a dot (`names.Add "Ann"`, `ages.Count`), so no row reserves a name.

/// An operation of a list or a map.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CollOp {
    Add,
    Insert,
    Remove,
    Clear,
    Count,
    Find,
    Has,
    Sort,
    Reverse,
    ToArray,
    FromArray,
    Keys,
    Values,
}

/// What an operation belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    List,
    Map,
}

/// One parameter of an operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Param {
    /// A list's index, an `_INTEGER64`.
    Index,
    /// A value of the item's type.
    Item,
    /// A value of the map's key type.
    Key,
    /// A whole array of the item's type, `a()`.
    Array,
}

/// One row of [`COLLECTION_OPS`].
#[derive(Debug)]
pub struct CollRow {
    pub op: CollOp,
    pub owner: Owner,
    /// The name as written in the reference and by the formatter.
    pub name: &'static str,
    /// Whether it gives a value (`Count`) rather than being a statement (`Add`).
    pub value: bool,
    pub params: &'static [Param],
    /// The form shown in an error about its arguments (`Insert index, value`).
    pub form: &'static str,
    /// Its one-line description.
    pub doc: &'static str,
}

const fn row(
    op: CollOp,
    owner: Owner,
    name: &'static str,
    value: bool,
    params: &'static [Param],
    form: &'static str,
    doc: &'static str,
) -> CollRow {
    CollRow {
        op,
        owner,
        name,
        value,
        params,
        form,
        doc,
    }
}

use CollOp as O;
use Owner::{List, Map};
use Param as P;

/// Eleven operations of a list and six of a map, each owner's in the order of the reference page.
pub const COLLECTION_OPS: &[CollRow] = &[
    row(
        O::Add,
        List,
        "Add",
        false,
        &[P::Item],
        "Add value",
        "Puts the value after the last item.",
    ),
    row(
        O::Insert,
        List,
        "Insert",
        false,
        &[P::Index, P::Item],
        "Insert index, value",
        "Puts the value before the item at the index, from 0 to the count.",
    ),
    row(
        O::Remove,
        List,
        "Remove",
        false,
        &[P::Index],
        "Remove index",
        "Takes the item at the index out.",
    ),
    row(O::Clear, List, "Clear", false, &[], "Clear", "Takes every item out."),
    row(
        O::Count,
        List,
        "Count",
        true,
        &[],
        "Count",
        "The number of items, a LONG.",
    ),
    row(
        O::Find,
        List,
        "Find",
        true,
        &[P::Item],
        "Find(value)",
        "The index of the first item equal to the value, or -1.",
    ),
    row(
        O::Has,
        List,
        "Has",
        true,
        &[P::Item],
        "Has(value)",
        "-1 when an item is equal to the value, else 0.",
    ),
    row(
        O::Sort,
        List,
        "Sort",
        false,
        &[],
        "Sort",
        "Orders the items from smallest to largest.",
    ),
    row(
        O::Reverse,
        List,
        "Reverse",
        false,
        &[],
        "Reverse",
        "Turns the order of the items around.",
    ),
    row(
        O::ToArray,
        List,
        "ToArray",
        false,
        &[P::Array],
        "ToArray a()",
        "Makes the dynamic array hold the items, from index 0.",
    ),
    row(
        O::FromArray,
        List,
        "FromArray",
        false,
        &[P::Array],
        "FromArray a()",
        "Makes the list hold the array's elements.",
    ),
    row(
        O::Has,
        Map,
        "Has",
        true,
        &[P::Key],
        "Has(key)",
        "-1 when the key is there, else 0.",
    ),
    row(
        O::Remove,
        Map,
        "Remove",
        false,
        &[P::Key],
        "Remove key",
        "Takes the key and its value out.",
    ),
    row(O::Clear, Map, "Clear", false, &[], "Clear", "Takes every key out."),
    row(
        O::Count,
        Map,
        "Count",
        true,
        &[],
        "Count",
        "The number of keys, a LONG.",
    ),
    row(
        O::Keys,
        Map,
        "Keys",
        true,
        &[],
        "Keys",
        "A list of the keys, in the order they were added.",
    ),
    row(
        O::Values,
        Map,
        "Values",
        true,
        &[],
        "Values",
        "A list of the values, in the order of their keys.",
    ),
];

/// The row of the operation `name` (any letter case) of `owner`.
pub fn find_op(owner: Owner, name: &str) -> Option<&'static CollRow> {
    COLLECTION_OPS
        .iter()
        .find(|r| r.owner == owner && r.name.eq_ignore_ascii_case(name))
}

/// The name of `op` as written in the reference and by the formatter (`Add`, `Count`).
pub fn op_name(op: CollOp) -> &'static str {
    COLLECTION_OPS.iter().find(|r| r.op == op).map_or("", |r| r.name)
}

/// The rows of `owner`, in table order.
pub fn ops_of(owner: Owner) -> impl Iterator<Item = &'static CollRow> {
    COLLECTION_OPS.iter().filter(move |r| r.owner == owner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eleven_list_operations_and_six_map_operations() {
        assert_eq!(ops_of(Owner::List).count(), 11);
        assert_eq!(ops_of(Owner::Map).count(), 6);
    }

    #[test]
    fn a_name_is_found_in_any_letter_case() {
        assert_eq!(find_op(Owner::List, "aDd").map(|r| r.op), Some(CollOp::Add));
        assert!(find_op(Owner::Map, "Add").is_none());
        assert_eq!(find_op(Owner::Map, "REMOVE").map(|r| r.params), Some(&[Param::Key][..]));
    }
}
