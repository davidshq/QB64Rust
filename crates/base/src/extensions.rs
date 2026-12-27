//! The extensions switch (spec `compiler/extensions`; OpenSpec change `extensions-switch-enum`, design D1):
//! named language extensions that QB64pe 4.7.0 does not accept. A file turns them on with `$EXTENSIONS` lines,
//! and `qb64rust.toml` may set a default for the files of its folder. A feature that is off changes nothing.

/// One language extension. Its name never changes once released.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Feature {
    /// `ENUM`, a checked type with named members (spec `language/enums`).
    Enum,
    /// `MODULE`, `EXPORT` and `IMPORT`: a file that keeps its own names (spec `language/modules`).
    Modules,
    /// `LIST OF` and `MAP OF … TO`: lists and maps (spec `language/collections`). It reserves no word, so it has
    /// no underscore spelling.
    Collections,
    /// A SUB is called as `Show(3, 4)`: the parentheses are the call's (spec `language/procedures`, "A SUB call
    /// with parentheses"). It reserves no word, so it has no underscore spelling.
    CallParens,
    /// `DIM n AS LONG = 5` and `FOR i AS INTEGER = 1 TO 3`: a variable declared with its first value (spec
    /// `language/arrays-and-types`, "A DIM item with a value" and "A STATIC item with a value"; `language/control-flow`,
    /// "A FOR line that declares its counter"), and `CONST n AS LONG = 3` (`language/constants`, "A CONST with a
    /// type"). It reserves no word, so it has no underscore spelling.
    DimInit,
    /// `n += 1`, `n -= 1` and `n *= 2`: an assignment that names its target once (spec
    /// `language/compound-assignment`). It reserves no word, so it has no underscore spelling.
    OpAssign,
    /// `$"{n} items"`: a string whose braces hold expressions (spec `language/string-interpolation`). It
    /// reserves no word, so it has no underscore spelling.
    Interpolation,
    /// `RETURN value` in a FUNCTION, several results after `RETURNS`, and a bare `RETURN` that leaves a SUB;
    /// `GOSUB` is off where it is on (spec `language/procedures`). It reserves no word, so it has no underscore
    /// spelling.
    ReturnValue,
    /// Every argument of a SUB or FUNCTION is a copy, and `BYREF`, before the parameter and before the argument,
    /// lets it change the caller's variable (spec `language/procedures`, "Arguments are copies where PARAMS is
    /// on"). It reserves no word, so it has no underscore spelling.
    Params,
    /// `REF TYPE`, `NEW` and `NOTHING`: a record that is shared, not copied (spec `language/shared-records`). It
    /// reserves its three words, so it has an underscore spelling.
    RefTypes,
    /// `TRY … CATCH … FINALLY … END TRY` for BASIC's own run-time errors, `ERROR n, message$`, and a failing statement that
    /// stores nothing (spec `language/try-blocks`). It reserves its three words, so it has an underscore spelling.
    TryCatch,
}

/// Every feature, in the order `qb64rust --list-extensions` prints them: the feature, its name, whether it adds
/// words (and so has an underscore spelling), and a line on what it adds.
pub const FEATURES: [(Feature, &str, bool, &str); 11] = [
    (
        Feature::Enum,
        "ENUM",
        true,
        "ENUM blocks: a checked type with named members, ENUMNAME$, ENUMVALID and FOR EACH",
    ),
    (
        Feature::Modules,
        "MODULES",
        true,
        "MODULE, EXPORT and IMPORT: a file that keeps its own names and offers the ones it exports",
    ),
    (
        Feature::Collections,
        "COLLECTIONS",
        false,
        "LIST OF and MAP OF: lists and maps, their items in square brackets and their operations after a dot, and \
         FOR EACH over a string's characters",
    ),
    (
        Feature::CallParens,
        "CALLPARENS",
        false,
        "a SUB is called with its arguments in parentheses and no CALL, as Show(3, 4)",
    ),
    (
        Feature::DimInit,
        "DIMINIT",
        false,
        "a variable declared with its value, as DIM n AS LONG = 5 or STATIC calls AS LONG = 0, a FOR counter \
         declared in its loop, as FOR i AS INTEGER = 1 TO 3, and a CONST with a type, as CONST n AS LONG = 3",
    ),
    (
        Feature::OpAssign,
        "OPASSIGN",
        false,
        "the compound assignments +=, -= and *=, as n += 1, which store what n = n + (1) stores",
    ),
    (
        Feature::Interpolation,
        "INTERPOLATION",
        false,
        "interpolated strings, as $\"{n} items\": each expression in braces stands in the text, a number as \
         _TOSTR$ gives it",
    ),
    (
        Feature::ReturnValue,
        "RETURNVALUE",
        false,
        "RETURN with a FUNCTION's results, as RETURN a, b, several results named after RETURNS, and a bare \
         RETURN that leaves a SUB; GOSUB is off",
    ),
    (
        Feature::Params,
        "PARAMS",
        false,
        "every argument of a SUB or FUNCTION is a copy; BYREF before the parameter and the argument shares the \
         caller's variable, as Fill BYREF cities()",
    ),
    (
        Feature::RefTypes,
        "REFTYPES",
        true,
        "REF TYPE, NEW and NOTHING: a record that is shared, not copied, as c.owner.cash; AS City OR NOTHING may \
         refer to none",
    ),
    (
        Feature::TryCatch,
        "TRYCATCH",
        true,
        "TRY, CATCH, FINALLY and END TRY: a block that takes every error ON ERROR traps, mistakes in the program \
         too, with a part that runs either way; ERROR n, message$; a statement that fails stores nothing",
    ),
];

/// A name for several features.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    /// Every extension of QB64Rust's own, which QB64pe does not have.
    Qb64Rust,
}

/// Every group, in the order `--list-extensions` prints them, with its name and its features.
pub const GROUPS: [(Group, &str, &[Feature]); 1] = [(
    Group::Qb64Rust,
    "QB64RUST",
    &[
        Feature::Enum,
        Feature::Modules,
        Feature::Collections,
        Feature::CallParens,
        Feature::DimInit,
        Feature::OpAssign,
        Feature::Interpolation,
        Feature::ReturnValue,
        Feature::Params,
        Feature::RefTypes,
        Feature::TryCatch,
    ],
)];

/// How a feature that adds words is spelled in a file where it is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Spelling {
    /// `ENUM`, `ENUMNAME$`, `ENUMVALID`.
    Plain,
    /// `_ENUM`, `_ENUMNAME$`, `_ENUMVALID`; the plain words stay ordinary names.
    Underscore,
}

/// What is wrong with one item of a `$EXTENSIONS` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemError {
    /// Nothing between two commas, or after `!`.
    Empty,
    /// A name that is no feature and no group, as written.
    Unknown(String),
}

impl Feature {
    /// The feature's name, in capitals as on a `$EXTENSIONS` line.
    pub fn name(self) -> &'static str {
        FEATURES[self.index()].1
    }

    /// Whether the feature adds words, and so has an underscore spelling.
    pub fn adds_words(self) -> bool {
        FEATURES[self.index()].2
    }

    /// The line `--list-extensions` prints after the name.
    pub fn description(self) -> &'static str {
        FEATURES[self.index()].3
    }

    /// The feature of a name, letter case ignored.
    pub fn from_name(name: &str) -> Option<Feature> {
        FEATURES.iter().find(|f| f.1.eq_ignore_ascii_case(name)).map(|f| f.0)
    }

    fn index(self) -> usize {
        match self {
            Feature::Enum => 0,
            Feature::Modules => 1,
            Feature::Collections => 2,
            Feature::CallParens => 3,
            Feature::DimInit => 4,
            Feature::OpAssign => 5,
            Feature::Interpolation => 6,
            Feature::ReturnValue => 7,
            Feature::Params => 8,
            Feature::RefTypes => 9,
            Feature::TryCatch => 10,
        }
    }

    /// The two bits of the feature in [`Extensions`].
    fn shift(self) -> u32 {
        2 * crate::to_u32(self.index())
    }
}

impl Group {
    /// The group's name, in capitals.
    pub fn name(self) -> &'static str {
        GROUPS[self.index()].1
    }

    /// The features the group turns on.
    pub fn features(self) -> &'static [Feature] {
        GROUPS[self.index()].2
    }

    /// The group of a name, letter case ignored.
    pub fn from_name(name: &str) -> Option<Group> {
        GROUPS.iter().find(|g| g.1.eq_ignore_ascii_case(name)).map(|g| g.0)
    }

    fn index(self) -> usize {
        match self {
            Group::Qb64Rust => 0,
        }
    }
}

/// The known names, features then groups, comma-separated, for an error message.
pub fn known_names() -> String {
    FEATURES
        .iter()
        .map(|f| f.1)
        .chain(GROUPS.iter().map(|g| g.1))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The set of features on in one file, each with its spelling: two bits per feature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Extensions(u32);

impl Extensions {
    /// Every feature off: QB64pe's language.
    pub const OFF: Extensions = Extensions(0);

    /// The feature's spelling where it is on, `None` where it is off.
    pub fn spelling(self, feature: Feature) -> Option<Spelling> {
        match (self.0 >> feature.shift()) & 3 {
            1 => Some(Spelling::Plain),
            2 => Some(Spelling::Underscore),
            _ => None,
        }
    }

    /// Whether the feature is on, with either spelling.
    pub fn is_on(self, feature: Feature) -> bool {
        self.spelling(feature).is_some()
    }

    /// The set with one feature set to a spelling, or off with `None`. A feature that adds no words is on
    /// with [`Spelling::Plain`] only.
    #[must_use]
    pub fn with(self, feature: Feature, spelling: Option<Spelling>) -> Extensions {
        let bits = match spelling {
            None => 0,
            Some(Spelling::Underscore) if feature.adds_words() => 2,
            Some(_) => 1,
        };
        Extensions((self.0 & !(3 << feature.shift())) | (bits << feature.shift()))
    }

    /// The set with every feature of a group turned on with its plain words, or off.
    #[must_use]
    pub fn with_group(self, group: Group, on: bool) -> Extensions {
        group
            .features()
            .iter()
            .fold(self, |set, &f| set.with(f, on.then_some(Spelling::Plain)))
    }

    /// The set after one item of a `$EXTENSIONS` line: a feature's or a group's name, letter case ignored and
    /// blanks around it ignored, with `!` before it to turn it off and, for a feature that adds words, `_`
    /// before the name for the underscore spelling. The last item that names a feature decides.
    pub fn apply(self, item: &str) -> Result<Extensions, ItemError> {
        let item = item.trim();
        let (on, name) = match item.strip_prefix('!') {
            Some(rest) => (false, rest.trim_start()),
            None => (true, item),
        };
        if name.is_empty() {
            return Err(ItemError::Empty);
        }
        if let Some(feature) = Feature::from_name(name) {
            return Ok(self.with(feature, on.then_some(Spelling::Plain)));
        }
        if let Some(group) = Group::from_name(name) {
            return Ok(self.with_group(group, on));
        }
        if let Some(feature) = name.strip_prefix('_').and_then(Feature::from_name)
            && feature.adds_words()
        {
            return Ok(self.with(feature, on.then_some(Spelling::Underscore)));
        }
        Err(ItemError::Unknown(name.to_string()))
    }

    /// The set as bits, for the build cache's key.
    pub fn bits(self) -> u32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for (i, &(feature, name, _, description)) in FEATURES.iter().enumerate() {
            assert_eq!(feature.index(), i);
            assert_eq!(feature.name(), name);
            assert_eq!(feature.description(), description);
            assert_eq!(Feature::from_name(name), Some(feature));
            assert_eq!(Feature::from_name(&name.to_lowercase()), Some(feature));
        }
        for (i, &(group, name, features)) in GROUPS.iter().enumerate() {
            assert_eq!(group.index(), i);
            assert_eq!(group.name(), name);
            assert_eq!(group.features(), features);
            assert_eq!(Group::from_name("qb64rust"), Some(Group::Qb64Rust));
        }
        assert_eq!(Feature::from_name("ENUMS"), None);
        assert_eq!(Feature::from_name("_ENUM"), None);
        assert_eq!(
            known_names(),
            "ENUM, MODULES, COLLECTIONS, CALLPARENS, DIMINIT, OPASSIGN, INTERPOLATION, RETURNVALUE, PARAMS, REFTYPES, \
             TRYCATCH, QB64RUST"
        );
        assert!(Feature::Enum.adds_words());
        assert!(Feature::Modules.adds_words());
        assert!(!Feature::Collections.adds_words());
        assert!(!Feature::CallParens.adds_words());
        assert!(!Feature::DimInit.adds_words());
        assert!(!Feature::OpAssign.adds_words());
        assert!(!Feature::Interpolation.adds_words());
        assert!(!Feature::ReturnValue.adds_words());
        assert!(!Feature::Params.adds_words());
        assert!(Feature::RefTypes.adds_words());
        assert!(Feature::TryCatch.adds_words());
        assert_eq!(Feature::from_name("params"), Some(Feature::Params));
        assert_eq!(Feature::from_name("reftypes"), Some(Feature::RefTypes));
        assert_eq!(Feature::from_name("returnvalue"), Some(Feature::ReturnValue));
        assert_eq!(Feature::from_name("interpolation"), Some(Feature::Interpolation));
        assert_eq!(Feature::from_name("opassign"), Some(Feature::OpAssign));
        assert_eq!(Feature::from_name("callparens"), Some(Feature::CallParens));
        assert_eq!(Feature::from_name("diminit"), Some(Feature::DimInit));
        assert_eq!(Feature::from_name("modules"), Some(Feature::Modules));
        assert_eq!(Feature::from_name("MODULE"), None);
        assert_eq!(Feature::from_name("collections"), Some(Feature::Collections));
        assert_eq!(
            Group::Qb64Rust.features(),
            &[
                Feature::Enum,
                Feature::Modules,
                Feature::Collections,
                Feature::CallParens,
                Feature::DimInit,
                Feature::OpAssign,
                Feature::Interpolation,
                Feature::ReturnValue,
                Feature::Params,
                Feature::RefTypes,
                Feature::TryCatch
            ]
        );
    }

    #[test]
    fn the_set() {
        let off = Extensions::OFF;
        assert_eq!(off, Extensions::default());
        assert_eq!(off.spelling(Feature::Enum), None);
        let plain = off.with(Feature::Enum, Some(Spelling::Plain));
        assert_eq!(plain.spelling(Feature::Enum), Some(Spelling::Plain));
        assert!(plain.is_on(Feature::Enum));
        let under = plain.with(Feature::Enum, Some(Spelling::Underscore));
        assert_eq!(under.spelling(Feature::Enum), Some(Spelling::Underscore));
        assert_ne!(under.bits(), plain.bits());
        assert_eq!(under.with(Feature::Enum, None), off);
        let both = plain.with(Feature::Modules, Some(Spelling::Plain));
        let all = both
            .with(Feature::Collections, Some(Spelling::Plain))
            .with(Feature::CallParens, Some(Spelling::Plain))
            .with(Feature::DimInit, Some(Spelling::Plain))
            .with(Feature::OpAssign, Some(Spelling::Plain))
            .with(Feature::Interpolation, Some(Spelling::Plain))
            .with(Feature::ReturnValue, Some(Spelling::Plain))
            .with(Feature::Params, Some(Spelling::Plain))
            .with(Feature::RefTypes, Some(Spelling::Plain))
            .with(Feature::TryCatch, Some(Spelling::Plain));
        assert_eq!(off.with_group(Group::Qb64Rust, true), all);
        assert_eq!(under.with_group(Group::Qb64Rust, false), off);
        // A feature that adds no words is on with its plain spelling only.
        let coll = off.with(Feature::Collections, Some(Spelling::Underscore));
        assert_eq!(coll.spelling(Feature::Collections), Some(Spelling::Plain));
        assert_eq!(coll.spelling(Feature::Modules), None);
        // The two features keep their own bits.
        let modules = off.with(Feature::Modules, Some(Spelling::Underscore));
        assert_eq!(modules.spelling(Feature::Modules), Some(Spelling::Underscore));
        assert_eq!(modules.spelling(Feature::Enum), None);
        assert_eq!(
            both.with(Feature::Enum, None),
            off.with(Feature::Modules, Some(Spelling::Plain))
        );
    }

    #[test]
    fn items() {
        let off = Extensions::OFF;
        let plain = off.with(Feature::Enum, Some(Spelling::Plain));
        let under = off.with(Feature::Enum, Some(Spelling::Underscore));
        let group = plain
            .with(Feature::Modules, Some(Spelling::Plain))
            .with(Feature::Collections, Some(Spelling::Plain))
            .with(Feature::CallParens, Some(Spelling::Plain))
            .with(Feature::DimInit, Some(Spelling::Plain))
            .with(Feature::OpAssign, Some(Spelling::Plain))
            .with(Feature::Interpolation, Some(Spelling::Plain))
            .with(Feature::ReturnValue, Some(Spelling::Plain))
            .with(Feature::Params, Some(Spelling::Plain))
            .with(Feature::RefTypes, Some(Spelling::Plain))
            .with(Feature::TryCatch, Some(Spelling::Plain));
        assert_eq!(off.apply("ENUM"), Ok(plain));
        assert_eq!(off.apply("  enum "), Ok(plain));
        assert_eq!(off.apply("_Enum"), Ok(under));
        assert_eq!(plain.apply("!ENUM"), Ok(off));
        assert_eq!(under.apply("!_ENUM"), Ok(off));
        assert_eq!(under.apply("! enum"), Ok(off));
        assert_eq!(off.apply("qb64rust"), Ok(group));
        // A group, then one of its features off: `$EXTENSIONS: qb64rust, !enum`.
        let rest = off
            .with(Feature::Modules, Some(Spelling::Plain))
            .with(Feature::Collections, Some(Spelling::Plain))
            .with(Feature::CallParens, Some(Spelling::Plain))
            .with(Feature::DimInit, Some(Spelling::Plain))
            .with(Feature::OpAssign, Some(Spelling::Plain))
            .with(Feature::Interpolation, Some(Spelling::Plain))
            .with(Feature::ReturnValue, Some(Spelling::Plain))
            .with(Feature::Params, Some(Spelling::Plain))
            .with(Feature::RefTypes, Some(Spelling::Plain))
            .with(Feature::TryCatch, Some(Spelling::Plain));
        assert_eq!(off.apply("qb64rust").and_then(|s| s.apply("!enum")), Ok(rest));
        assert_eq!(
            off.apply("_RefTypes").map(|s| s.spelling(Feature::RefTypes)),
            Ok(Some(Spelling::Underscore))
        );
        // A feature that adds no words has no underscore name (spec `compiler/extensions`, "A feature that
        // reserves no word has one spelling").
        assert_eq!(
            off.apply("Collections"),
            Ok(off.with(Feature::Collections, Some(Spelling::Plain)))
        );
        assert_eq!(
            off.apply("_COLLECTIONS"),
            Err(ItemError::Unknown("_COLLECTIONS".into()))
        );
        assert_eq!(off.apply("_DIMINIT"), Err(ItemError::Unknown("_DIMINIT".into())));
        assert_eq!(off.apply("_OPASSIGN"), Err(ItemError::Unknown("_OPASSIGN".into())));
        assert_eq!(
            off.apply("_INTERPOLATION"),
            Err(ItemError::Unknown("_INTERPOLATION".into()))
        );
        assert_eq!(
            off.apply("_RETURNVALUE"),
            Err(ItemError::Unknown("_RETURNVALUE".into()))
        );
        assert_eq!(off.apply("_PARAMS"), Err(ItemError::Unknown("_PARAMS".into())));
        assert_eq!(
            off.apply("_Modules"),
            Ok(off.with(Feature::Modules, Some(Spelling::Underscore)))
        );
        // The last item decides: `$EXTENSIONS:_ENUM, ENUM`.
        assert_eq!(off.apply("_ENUM").and_then(|s| s.apply("ENUM")), Ok(plain));
        // A group turns a feature on with its plain words.
        assert_eq!(under.apply("QB64RUST"), Ok(group));
        assert_eq!(off.apply(""), Err(ItemError::Empty));
        assert_eq!(off.apply(" ! "), Err(ItemError::Empty));
        assert_eq!(off.apply("ENUMS"), Err(ItemError::Unknown("ENUMS".into())));
        assert_eq!(off.apply("_QB64RUST"), Err(ItemError::Unknown("_QB64RUST".into())));
        assert_eq!(off.apply("!!ENUM"), Err(ItemError::Unknown("!ENUM".into())));
    }
}
