//! The built-in table, generated at build time from `tools/builtins/builtins.json` (`studies\10` §3).
//!
//! Only data lives here. Which built-ins the compiler supports, and how each is typed and lowered, is decided by
//! `sema` and `ir`; in the first slice that is `INSTR` alone.

pub mod collections;
pub mod passing;
pub mod template;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Function,
    Sub,
}

#[derive(Debug)]
pub struct Builtin {
    /// Name as registered by the old compiler (mixed case, e.g. `InStr`, `_Trim`).
    pub name: &'static str,
    pub kind: Kind,
    /// The C entry point in libqb (empty when the old compiler special-cases the call).
    pub callname: &'static str,
    /// Decoded argument type names, one per argument slot (`LONG`, `STRING`, `any-numeric`, ...).
    pub arg_types: &'static [&'static str],
    /// For each slot, whether it is optional; `None` when the `specialformat` is a statement syntax that is not
    /// a plain slot list.
    pub optional: Option<&'static [bool]>,
    pub specialformat: Option<&'static str>,
    /// Return type name for functions.
    pub ret: Option<&'static str>,
    /// The suffix the name must be written with (`$` for `LEFT$`, `CHR$`); `None` when it is written bare.
    pub musthave: Option<&'static str>,
    /// The suffix the name may be written with or without (`$` of `_CONNECTIONADDRESS`); `None` for most.
    pub mayhave: Option<&'static str>,
    /// The optional part of libqb the old compiler links when a program uses the built-in (`DEPENDENCY_ICON`);
    /// `None` for most.
    pub dependency: Option<&'static str>,
}

/// A constant of the file QB64pe includes before a program's first line (`beforefirstline.bi`): known in every
/// program without a declaration.
#[derive(Debug)]
pub struct AutoConstant {
    /// The name in upper case, without its suffix.
    pub name: &'static str,
    /// The type suffix its `CONST` line gives it (`##` of `_E##`); empty for most.
    pub suffix: &'static str,
    /// The text of its expression, as written (`_ONE_KB * _ONE_KB`, `CHR$(13) + CHR$(10)`). Where the file has a
    /// `$IF`, the branch of a Windows 64-bit build.
    pub value: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/builtins_table.rs"));

/// QB64pe's auto-included file `afterlastline.bm`, byte for byte (QB64pe's MIT licence; copied from the reference
/// clone by `tools\builtins\extract_builtins.py`; design D7 of `m3-network-embed`): the BASIC functions of the
/// language (`_ENCODEURL$`, `_DECODEURL$`) and the helper libqb's network part calls.
pub const AFTER_LAST_LINE: &[u8] = include_bytes!("afterlastline.bm");

/// The name the old compiler's `#line` directives give the file, relative to its own folder.
pub const AFTER_LAST_LINE_NAME: &str = "internal\\support\\include\\afterlastline.bm";

/// QB64pe's `aftermain.bas`, byte for byte (QB64pe's MIT licence; copied from the clone by
/// `tools\builtins\extract_builtins.py`; design D7 of `m4-builtins-remaining`): an `END` with `$INCLUDEONCE`, which
/// the old compiler includes after the main module and before the `IncAfterMain` files of the `$USELIBRARY`
/// libraries, so that the main module never runs into them. Parsed only when a library has such a file.
pub const AFTER_MAIN: &[u8] = include_bytes!("aftermain.bas");
pub const AFTER_MAIN_NAME: &str = "internal\\support\\include\\aftermain.bas";

/// libqb's default palettes, for the colour functions of the `CONST` evaluator (design D5 of
/// `m3-constant-evaluation`).
pub mod palettes;

/// QB64pe's `color0.bi` and `color32.bi`, byte for byte (QB64pe's MIT licence; copied by
/// `tools\builtins\extract_builtins.py`; design D8 of `m3-constant-evaluation`): the constants `$COLOR:0` and
/// `$COLOR:32` include before a program's first line, with the names the old compiler gives them.
pub const COLOR0: &[u8] = include_bytes!("color0.bi");
pub const COLOR32: &[u8] = include_bytes!("color32.bi");
pub const COLOR0_NAME: &str = "internal\\support\\color\\color0.bi";
pub const COLOR32_NAME: &str = "internal\\support\\color\\color32.bi";

/// A standard module: a module that ships inside the compiler (spec `language/modules`, "A standard module";
/// OpenSpec change `utf8-strings`, design D6).
#[derive(Debug)]
pub struct StandardModule {
    /// The module's name, as its `MODULE` line spells it.
    pub name: &'static str,
    /// The name a message shows for its file.
    pub file: &'static str,
    /// Its text, which is ASCII.
    pub text: &'static [u8],
    /// The helper header of the code generator that a program importing it gets, by name.
    pub helper: Option<&'static str>,
}

/// The standard modules, found after the importing file's folder and the project's folder.
pub const STANDARD_MODULES: &[StandardModule] = &[StandardModule {
    name: "Text",
    file: "internal\\support\\modules\\text.bas",
    text: include_bytes!("text.bas"),
    helper: Some("text"),
}];

/// The standard module of a name, letter case ignored.
pub fn standard_module(name: &str) -> Option<&'static StandardModule> {
    STANDARD_MODULES.iter().find(|m| m.name.eq_ignore_ascii_case(name))
}

/// The standard module whose file a message shows as `file`.
pub fn standard_module_file(file: &str) -> Option<&'static StandardModule> {
    STANDARD_MODULES.iter().find(|m| m.file == file)
}

/// The auto-included constant of this name (without suffix, any case) and its place in the file's order; a
/// constant's expression names only constants before it.
pub fn auto_constant(name: &[u8]) -> Option<(usize, &'static AutoConstant)> {
    // Asked for every name of a program: each of these constants starts with an underscore, almost no name does.
    if name.first() != Some(&b'_') {
        return None;
    }
    AUTO_CONSTANTS
        .iter()
        .enumerate()
        .find(|(_, c)| c.name.as_bytes().eq_ignore_ascii_case(name))
}

/// Index of a built-in in [`BUILTINS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BuiltinId(pub u16);

impl BuiltinId {
    pub fn get(self) -> &'static Builtin {
        &BUILTINS[self.0 as usize]
    }
}

/// The function-form entry for a name, compared without regard to ASCII case.
pub fn find_function(name: &[u8]) -> Option<BuiltinId> {
    BUILTINS
        .iter()
        .position(|b| b.kind == Kind::Function && b.name.as_bytes().eq_ignore_ascii_case(name))
        .map(|i| BuiltinId(u16::try_from(i).expect("fewer than 65536 built-ins")))
}

/// The function-form entry for a name that is written with `$` (`string`) or without it: `VARPTR` and `VARPTR$`
/// are two functions. A function that may have its `$` (`_CONNECTIONADDRESS`) is found either way.
pub fn find_function_form(name: &[u8], string: bool) -> Option<BuiltinId> {
    BUILTINS
        .iter()
        .position(|b| {
            b.kind == Kind::Function
                && b.name.as_bytes().eq_ignore_ascii_case(name)
                && ((b.musthave == Some("$")) == string || (string && b.mayhave == Some("$")))
        })
        .map(|i| BuiltinId(u16::try_from(i).expect("fewer than 65536 built-ins")))
}

/// The built-in statements a statement starting with `name` (a word as written, suffix included) may be, with
/// their templates, in table order: SUB entries with a `specialformat` whose name matches, with the required
/// suffix if the entry has one (`TIME$ = …`) and without one otherwise (`LINE …`).
pub fn statement_templates(name: &[u8]) -> Vec<(&'static Builtin, Vec<template::Item>)> {
    let end = name
        .iter()
        .position(|&b| !(b.is_ascii_alphanumeric() || b == b'_'))
        .unwrap_or(name.len());
    let (bare, suffix) = name.split_at(end);
    BUILTINS
        .iter()
        .filter(|b| b.kind == Kind::Sub && b.name.as_bytes().eq_ignore_ascii_case(bare))
        .filter(|b| b.musthave.map_or(b"".as_slice(), str::as_bytes) == suffix)
        .filter_map(|b| {
            let t = b.specialformat?;
            Some((b, template::parse(t).expect("templates are checked by build.rs")))
        })
        .collect()
}

/// The SUB entries with a libqb entry point for a statement name (without suffix, any case), in table order: one
/// per form (`OPEN` has two, `SHELL` three). `string` says whether the name is written with `$` (`MID$`). The
/// `sub_stub` entries, whose statements the old compiler writes itself, are left out.
pub fn find_statements(name: &[u8], string: bool) -> Vec<BuiltinId> {
    BUILTINS
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            b.kind == Kind::Sub
                && b.callname != "sub_stub"
                && b.name.as_bytes().eq_ignore_ascii_case(name)
                && (b.musthave == Some("$")) == string
        })
        .map(|(i, _)| BuiltinId(u16::try_from(i).expect("fewer than 65536 built-ins")))
        .collect()
}

/// The `sub_stub` entry of a statement the old compiler writes itself (`CLOSE`, `SWAP`, `MID$`): its identity in the
/// IR. `string` says whether the name is written with `$`.
pub fn find_stub(name: &[u8], string: bool) -> Option<BuiltinId> {
    BUILTINS
        .iter()
        .position(|b| {
            b.kind == Kind::Sub
                && b.callname == "sub_stub"
                && b.name.as_bytes().eq_ignore_ascii_case(name)
                && (b.musthave == Some("$")) == string
        })
        .map(|i| BuiltinId(u16::try_from(i).expect("fewer than 65536 built-ins")))
}

impl Builtin {
    /// The entry's template: its `specialformat`, or one argument per slot separated by commas where it has none
    /// (as the old compiler builds it, `qb64pe.bas` `seperateargs`).
    pub fn template(&self) -> Vec<template::Item> {
        match self.specialformat {
            Some(t) => template::parse(t).expect("templates are checked by build.rs"),
            None => {
                let mut items = Vec::new();
                for i in 0..self.arg_types.len() {
                    if i > 0 {
                        items.push(template::Item::Punct(b','));
                    }
                    items.push(template::Item::Arg);
                }
                items
            }
        }
    }
}

/// Whether `name` (without suffix, any case) is declared by QB64pe's always-included BASIC files (`_TRUE`,
/// `_CHR_CR`, `_LOG_TRACE`, ...; `tools\builtins\builtins.json` `auto_include`).
pub fn is_auto_include_name(name: &[u8]) -> bool {
    let upper = name.to_ascii_uppercase();
    AUTO_INCLUDE_NAMES
        .binary_search_by(|n| n.as_bytes().cmp(&upper[..]))
        .is_ok()
}

/// How a name is written after its letters, as the suffix rules of the table tell spellings apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Written {
    /// No suffix.
    Bare,
    /// `$`.
    Dollar,
    /// Any other type suffix.
    Other,
}

/// Whether `name` (without suffix, any case) written so calls a built-in function of the table: written with the
/// suffix the function must have, or bare or with the one it may have.
pub fn calls_function(name: &[u8], written: Written) -> bool {
    find_any(name).any(|b| {
        b.kind == Kind::Function
            && match (b.musthave, b.mayhave) {
                (None, Some("$")) => written != Written::Other,
                (None, _) => written == Written::Bare,
                (Some("$"), _) => written == Written::Dollar,
                (Some(_), _) => false,
            }
    })
}

/// Whether `name` (without suffix, any case) is one of the FUNCTIONs of QB64pe's always-included BASIC files, by
/// the name a program calls it with: without `_IKW` (`_ENCODEURL` for `_IKW_EncodeURL$`, `afterlastline.bm`).
pub fn is_auto_include_function(name: &[u8]) -> bool {
    AUTO_INCLUDE_FUNCTIONS.iter().any(|f| {
        let called = f.strip_prefix("_IKW").unwrap_or(f);
        called.as_bytes().eq_ignore_ascii_case(name)
    })
}

/// Every entry (function or SUB form) for a name without suffix, compared without regard to ASCII case.
pub fn find_any(name: &[u8]) -> impl Iterator<Item = &'static Builtin> + '_ {
    BUILTINS
        .iter()
        .filter(move |b| b.name.as_bytes().eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    /// The copy of `afterlastline.bm` is QB64pe's file (its header line), with its functions.
    #[test]
    fn after_last_line_is_the_file() {
        let text = super::AFTER_LAST_LINE;
        assert!(text.starts_with(b"'==========================================================================\n"));
        assert!(text.windows(25).any(|w| w == b"' This file is automatica"));
        for name in [
            b"FUNCTION _IKW_EncodeURL$".as_slice(),
            b"FUNCTION _IKW_DecodeURL$",
            b"FUNCTION _WhatIsMyIP$",
        ] {
            assert!(text.windows(name.len()).any(|w| w == name), "{name:?}");
        }
    }

    use super::*;

    #[test]
    fn instr_has_three_slots_first_optional() {
        let b = find_function(b"instr").unwrap().get();
        assert_eq!(b.callname, "func_instr");
        assert_eq!(b.arg_types, &["LONG", "STRING", "STRING"]);
        assert_eq!(b.optional, Some(&[true, false, false][..]));
        assert_eq!(b.ret, Some("LONG"));
    }

    #[test]
    fn required_suffix() {
        assert!(find_any(b"left").all(|b| b.musthave == Some("$")));
        assert!(find_any(b"len").all(|b| b.musthave.is_none()));
        assert!(find_any(b"cls").next().is_some());
    }

    /// Design D6: every template parses and prints back to its string (`build.rs` checks the same).
    #[test]
    fn every_template_parses() {
        let mut n = 0;
        for b in BUILTINS {
            if let Some(t) = b.specialformat {
                let items = template::parse(t).unwrap_or_else(|e| panic!("{}: {e}", b.name));
                assert_eq!(template::print(&items), t, "{}", b.name);
                n += 1;
            }
        }
        assert_eq!(n, 172);
    }

    #[test]
    fn template_shapes() {
        use template::{Atom, Item};
        let line = statement_templates(b"line");
        assert_eq!(line.len(), 1);
        assert!(matches!(&line[0].1[..], [Item::Optional(_), Item::Punct(b'-'), ..]));
        let open = statement_templates(b"OPEN");
        assert_eq!(open.len(), 2, "the FOR … AS form and the legacy form");
        let Item::Choice(alts) = &template::parse("{Len =}").unwrap()[0] else {
            panic!("a choice");
        };
        assert_eq!(alts[0], vec![Atom::Word("Len".into()), Atom::Punct(b'=')]);
        assert_eq!(statement_templates(b"TIME$").len(), 1);
        assert!(statement_templates(b"TIME").is_empty(), "`TIME$ =` needs its `$`");
        assert!(statement_templates(b"PRINT").is_empty());
    }

    #[test]
    fn auto_include_names() {
        assert!(is_auto_include_name(b"_true"));
        assert!(is_auto_include_name(b"_CHR_CR"));
        assert!(is_auto_include_name(b"_LOG_TRACE"));
        assert!(is_auto_include_name(b"_WhatIsMyIP"));
        assert!(!is_auto_include_name(b"AQUA"), "only with $COLOR");
        assert!(!is_auto_include_name(b"_NOPE"));
    }

    #[test]
    fn auto_constants() {
        assert_eq!(AUTO_CONSTANTS.len(), 310);
        let value = |name: &[u8]| {
            let (_, c) = auto_constant(name).unwrap();
            (c.suffix, c.value)
        };
        assert_eq!(value(b"_true"), ("", "-1"));
        assert_eq!(value(b"_FALSE"), ("", "0"));
        // The branches of a Windows 64-bit build.
        assert_eq!(value(b"_SIZE_OF_OFFSET"), ("", "8"));
        assert_eq!(value(b"_OFFSET_MAX"), ("&&", "9223372036854775807"));
        assert_eq!(value(b"_STR_NAT_EOL"), ("", "CHR$(13) + CHR$(10)"));
        assert_eq!(value(b"_E"), ("##", "EXP(1.0##)"));
        // One that names others, which stand before it.
        assert_eq!(value(b"_ONE_MB"), ("", "_ONE_KB * _ONE_KB"));
        assert!(auto_constant(b"_ONE_KB").unwrap().0 < auto_constant(b"_ONE_MB").unwrap().0);
        // Names only: the `$COLOR` constants and the functions of the file included after the last line.
        assert!(auto_constant(b"AQUA").is_none());
        assert!(auto_constant(b"_WhatIsMyIP").is_none());
        for c in AUTO_CONSTANTS {
            assert!(
                c.name.starts_with('_'),
                "{}: `auto_constant` looks at names with `_` only",
                c.name
            );
            assert!(is_auto_include_name(c.name.as_bytes()), "{}", c.name);
        }
    }

    #[test]
    fn dependencies() {
        let icon = find_statements(b"_ICON", false);
        assert_eq!(icon.len(), 1);
        assert_eq!(icon[0].get().dependency, Some("DEPENDENCY_ICON"));
        assert_eq!(find_function(b"instr").unwrap().get().dependency, None);
        assert_eq!(BUILTINS.iter().filter(|b| b.dependency.is_some()).count(), 68);
    }

    #[test]
    fn table_is_complete() {
        assert_eq!(BUILTINS.len(), 455);
    }

    /// Every spelling the table gives a function calls it (design D6 of `m4-names-implicit-arrays`): what a name
    /// with one leading underscore that calls nothing ("Invalid array name") is told apart from. The functions of
    /// the always-included files are called by their name without `_IKW`.
    #[test]
    fn every_function_spelling_calls_its_function() {
        let mut spellings = 0;
        for b in BUILTINS.iter().filter(|b| b.kind == Kind::Function) {
            let written = match (b.musthave, b.mayhave) {
                (Some("$"), _) => vec![Written::Dollar],
                (Some(other), _) => panic!("{}: a required suffix other than `$`: {other}", b.name),
                (None, Some("$")) => vec![Written::Bare, Written::Dollar],
                (None, Some(other)) => panic!("{}: an optional suffix other than `$`: {other}", b.name),
                (None, None) => vec![Written::Bare],
            };
            for w in written {
                assert!(calls_function(b.name.as_bytes(), w), "{} {w:?}", b.name);
                spellings += 1;
            }
            assert!(!calls_function(b.name.as_bytes(), Written::Other), "{}", b.name);
        }
        assert!(spellings > 280, "{spellings}");
        assert!(calls_function(b"_connectionaddress", Written::Dollar));
        assert!(calls_function(b"_CONNECTIONADDRESS", Written::Bare));
        assert!(
            !calls_function(b"_CRC32", Written::Dollar),
            "measured: `verification\\v33_x29`"
        );
        assert!(
            !calls_function(b"_IIF", Written::Dollar),
            "measured: `verification\\v55_x55`"
        );
        assert_eq!(AUTO_INCLUDE_FUNCTIONS.len(), 3);
        for f in AUTO_INCLUDE_FUNCTIONS {
            let called = f.strip_prefix("_IKW").unwrap_or(f);
            assert!(is_auto_include_function(called.as_bytes()), "{f}");
        }
        assert!(is_auto_include_function(b"_EncodeURL"));
        assert!(!is_auto_include_function(b"_IKW_ENCODEURL"));
    }
}
