//! The layout of lists and maps (task 6.1 of OpenSpec change `lists-and-maps`, design D13): the scenarios of spec
//! `compiler/format`, "Layout of a list or map type", "Layout of items and list literals" and "Operations spelled
//! as the language names them". QB64pe rejects such a file, so the expected texts follow the spec, not a recording.

use qb64rust_base::SourceMap;
use qb64rust_base::layout::Settings;
use qb64rust_syntax::{LoadError, Loader, parse_settled};

struct NoFiles;

impl Loader for NoFiles {
    fn load(
        &mut self,
        _: &mut SourceMap,
        _: qb64rust_base::FileId,
        _: &[u8],
    ) -> Result<qb64rust_base::FileId, LoadError> {
        Err(LoadError::NotFound)
    }
}

/// `src` (LF line ends) after the line `$EXTENSIONS:COLLECTIONS`, formatted with the default settings; the
/// lines after that one, with LF line ends.
fn format(src: &str) -> String {
    let mut map = SourceMap::new();
    let whole = format!("$EXTENSIONS:COLLECTIONS\n{src}").replace('\n', "\r\n");
    let file = map.add("p.bas", whole.into_bytes());
    let parsed = parse_settled(&mut map, file, &mut NoFiles);
    let (program, diags) = qb64rust_sema::check(&map, &parsed);
    assert!(
        !diags.has_errors() && !parsed.diagnostics().has_errors(),
        "{:?} {:?}",
        diags.list(),
        parsed.diagnostics().list()
    );
    let out = qb64rust_format::format_file(&map, &parsed, &program, file, &Settings::default(), true);
    let text: String = out.iter().map(|&b| char::from(b)).collect();
    let text = text.replace("\r\n", "\n");
    text.split_once('\n')
        .map(|(_, rest)| rest.to_string())
        .unwrap_or_default()
}

/// Scenario "A declaration with the defaults".
#[test]
fn a_declaration_with_the_defaults() {
    assert_eq!(
        format("dim ages as map  of string to long\n"),
        "Dim ages As Map Of String To Long\n"
    );
}

/// Scenario "A FUNCTION's result".
#[test]
fn a_function_result() {
    assert_eq!(
        format("function pair (a as string) returns list of string\npair.add a\nend function\n"),
        "Function pair (a As String) Returns List Of String\n    pair.Add a\nEnd Function\n"
    );
}

/// Scenario "A variable named map": `of` and `Map` are names, written as their declarations spell them.
#[test]
fn a_variable_named_map() {
    assert_eq!(
        format("dim names as list of long\nOF = 3\nDim Map(5) As Integer\nmap(1) = of\n"),
        "Dim names As List Of Long\nOF = 3\nDim Map(5) As Integer\nMap(1) = OF\n"
    );
}

/// Scenario "An item and a literal".
#[test]
fn an_item_and_a_literal() {
    assert_eq!(
        format(
            "dim grid as list of list of long, names as list of string\ni = 0\nx = grid [ 0 ] [i+1]\nnames = [ \"a\" ,\"b\" ]\n"
        ),
        "Dim grid As List Of List Of Long, names As List Of String\ni = 0\nx = grid[0][i + 1]\nnames = [\"a\", \"b\"]\n"
    );
}

/// Scenario "An operation in another case": the operation as the table spells it, the variable as its `DIM`.
#[test]
fn an_operation_in_another_case() {
    assert_eq!(
        format("dim Names as list of string\nnames.ADD \"x\"\nn = NAMES.count\n"),
        "Dim Names As List Of String\nNames.Add \"x\"\nn = Names.Count\n"
    );
}

/// Scenario "A record's member of the same name": the member's spelling, not the operation's.
#[test]
fn a_record_member_of_the_same_name() {
    assert_eq!(
        format("type Box\ncount as long\nend type\ndim b as Box\nb.COUNT = 1\n"),
        "Type Box\n    count As Long\nEnd Type\nDim b As Box\nb.count = 1\n"
    );
}

/// An item as a target, in `PRINT` and as an argument; a `FOR EACH` over a list and over a literal.
#[test]
fn items_in_statements_and_for_each() {
    assert_eq!(
        format(
            "dim names as list of string, ages as map of string to long\nnames [ 0 ] = \"a\"\nages [\"b\"] =3\nprint names [0] ;ages[ \"b\" ]\nshow names [0]\nfor each n$ in names : print n$ : next\nfor each v in [ 1,2 ]\nnext v\nsub show (s as string)\nend sub\n"
        ),
        "Dim names As List Of String, ages As Map Of String To Long\nnames[0] = \"a\"\nages[\"b\"] = 3\nPrint names[0]; ages[\"b\"]\nshow names[0]\nFor Each n$ In names: Print n$: Next\nFor Each v In [1, 2]\nNext v\nSub show (s As String)\nEnd Sub\n"
    );
}

/// A `FOR EACH` line that declares its variable (OpenSpec change `next-declarations`).
#[test]
fn a_for_each_line_with_a_type() {
    assert_eq!(
        format(
            "$extensions:diminit\ndim names as list of string\nfor each n as string in names : print N : next N\nfor each v  as list of long in [ [1] ]\nnext\n"
        ),
        "$extensions:diminit\nDim names As List Of String\nFor Each n As String In names: Print n: Next n\nFor Each v As List Of Long In [[1]]\nNext\n"
    );
}

/// An operation after an item, a member and a map, and a map's `Keys`.
#[test]
fn operations_after_an_item_a_member_and_a_map() {
    assert_eq!(
        format(
            "type Team\nmembers as list of string\nend type\ndim t as Team, grid as list of list of long\ndim ages as map of string to long, k as list of string\nt.members.add \"x\"\ngrid.ADD [1]\nn = grid[0].COUNT\nIF ages.has(\"a\") THEN k = ages.keys\n"
        ),
        "Type Team\n    members As List Of String\nEnd Type\nDim t As Team, grid As List Of List Of Long\nDim ages As Map Of String To Long, k As List Of String\nt.members.Add \"x\"\ngrid.Add [1]\nn = grid[0].Count\nIf ages.Has(\"a\") Then k = ages.Keys\n"
    );
}
