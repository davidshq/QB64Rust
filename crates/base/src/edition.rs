//! The edition of a project (spec `compiler/editions`; OpenSpec change `edition-next`, design D1): the language a
//! project is written in, named by `edition` under `[project]` in `qb64rust.toml`. An edition only sets defaults:
//! the project's `[fixes]`, `[extensions]`, `encoding` and `explicit` keys go over it.

use crate::extensions::{Extensions, Group};
use crate::fixes::Fixes;
use crate::{SourceEncoding, StringEncoding};

/// One edition. Its name never changes once released.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Edition {
    /// QB64pe 4.7.0's language: the edition of a project that names none.
    #[default]
    Qb64pe,
    /// The modern language. What it turns on may grow with each release (design D7).
    Next,
}

/// What the whole program is held to beyond the language's own rules.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Strict {
    /// The program is checked as if it began with `OPTION _EXPLICIT`.
    pub explicit: bool,
    /// A named label that nothing uses is an error, not the warning `unused-label`.
    pub used_labels: bool,
    /// The older forms of QB64pe that the edition `next` leaves out are errors (spec `compiler/editions`, "Forms the
    /// next edition leaves out").
    pub no_old_forms: bool,
    /// The forms that QB64pe refuses, no extension covers, and the edition `next` allows: a parameter's `TYPE` below
    /// its procedure, `_ANDALSO`, `_ORELSE` and `_NEGATE` in a `CONST`, and a `+` before a number (spec
    /// `compiler/editions`, "Forms only the next edition allows").
    pub next_forms: bool,
}

/// What an edition sets before the project's own keys are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditionDefaults {
    pub fixes: Fixes,
    pub extensions: Extensions,
    /// `None`: code page 437, unless a file says otherwise.
    pub encoding: Option<SourceEncoding>,
    /// What the program's strings hold. `None`: code page 437, unless the project's `strings` key or the main file's
    /// `$STRINGS` line says otherwise (OpenSpec change `utf8-input`, design D6).
    pub strings: Option<StringEncoding>,
    /// The whole program is checked as if it began with `OPTION _EXPLICIT`.
    pub explicit: bool,
    /// A named label that nothing uses is an error ([`Strict`]). No key changes it.
    pub used_labels: bool,
    /// The older forms that `next` leaves out are errors ([`Strict`]). No key changes it.
    pub no_old_forms: bool,
    /// The forms only `next` allows ([`Strict`]). No key changes it.
    pub next_forms: bool,
}

/// Every edition, in the order `qb64rust --list-editions` prints them, with its name and a line on what it turns
/// on.
pub const EDITIONS: [(Edition, &str, &str); 2] = [
    (
        Edition::Next,
        "next",
        "the modern language: every fix, the extensions of QB64RUST, UTF-8 source, UTF-8 strings, declared variables \
         (OPTION _EXPLICIT), a type for every declaration, no unused labels and none of the older forms it leaves out",
    ),
    (
        Edition::Qb64pe,
        "qb64pe",
        "QB64pe 4.7.0's language, the default: no fix, no extension, code page 437",
    ),
];

impl EditionDefaults {
    /// What the edition holds the program to.
    pub fn strict(&self) -> Strict {
        Strict {
            explicit: self.explicit,
            used_labels: self.used_labels,
            no_old_forms: self.no_old_forms,
            next_forms: self.next_forms,
        }
    }
}

impl Edition {
    pub fn name(self) -> &'static str {
        EDITIONS.iter().find(|e| e.0 == self).map_or("", |e| e.1)
    }

    pub fn description(self) -> &'static str {
        EDITIONS.iter().find(|e| e.0 == self).map_or("", |e| e.2)
    }

    /// The edition of a name, as written in `qb64rust.toml` or after `--edition`; letter case counts.
    pub fn from_name(name: &str) -> Option<Edition> {
        EDITIONS.iter().find(|e| e.1 == name).map(|e| e.0)
    }

    /// The names for an error message: `"next" or "qb64pe"`.
    pub fn names() -> String {
        let quoted: Vec<String> = EDITIONS.iter().map(|e| format!("\"{}\"", e.1)).collect();
        quoted.join(" or ")
    }

    pub fn defaults(self) -> EditionDefaults {
        match self {
            Edition::Qb64pe => EditionDefaults {
                fixes: Fixes::OFF,
                extensions: Extensions::OFF,
                encoding: None,
                strings: None,
                explicit: false,
                used_labels: false,
                no_old_forms: false,
                next_forms: false,
            },
            Edition::Next => EditionDefaults {
                fixes: Fixes::ALL,
                extensions: Extensions::OFF.with_group(Group::Qb64Rust, true),
                encoding: Some(SourceEncoding::Utf8),
                strings: Some(StringEncoding::Utf8),
                explicit: true,
                used_labels: true,
                no_old_forms: true,
                next_forms: true,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extensions::GROUPS;

    #[test]
    fn edition_names_round_trip() {
        for &(edition, name, description) in &EDITIONS {
            assert_eq!(edition.name(), name);
            assert_eq!(edition.description(), description);
            assert_eq!(Edition::from_name(name), Some(edition));
        }
        assert_eq!(Edition::from_name("Next"), None);
        assert_eq!(Edition::from_name("2027"), None);
        assert_eq!(Edition::default(), Edition::Qb64pe);
        assert_eq!(Edition::names(), "\"next\" or \"qb64pe\"");
    }

    #[test]
    fn edition_defaults() {
        let next = Edition::Next.defaults();
        assert_eq!(next.fixes, Fixes::ALL);
        for &f in GROUPS[0].2 {
            assert!(next.extensions.is_on(f));
        }
        assert_eq!(next.encoding, Some(SourceEncoding::Utf8));
        assert_eq!(next.strings, Some(StringEncoding::Utf8));
        assert!(next.explicit && next.used_labels && next.no_old_forms && next.next_forms);
        let old = Edition::Qb64pe.defaults();
        assert_eq!(old.fixes, Fixes::OFF);
        assert_eq!(old.extensions, Extensions::OFF);
        assert_eq!(old.encoding, None);
        assert_eq!(old.strings, None);
        assert!(!old.explicit && !old.used_labels && !old.no_old_forms && !old.next_forms);
    }
}
