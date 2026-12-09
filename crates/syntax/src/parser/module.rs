//! `MODULE`, `EXPORT` and `IMPORT`, in a file with the extension `MODULES` on (spec `language/modules`; OpenSpec
//! change `modules`, design D2). The three stand at the head of a file: `MODULE` first, then `EXPORT` and `IMPORT`
//! lines, before any other statement. Which file an import names, and whether the names exist, is the loader's
//! and `sema`'s to judge.

use super::{Parser, name_part};
use crate::SyntaxKind::*;

/// What a name in one of the three statements may not have: a dot or a type suffix. `what` names it in the
/// message (`a module's name`).
fn plain_name(p: &mut Parser, what: &str) {
    let text = p.nth_text(0);
    if text.contains(&b'.') {
        p.error(format!("{what} has no dot"));
    } else if name_part(text) != text {
        p.error(format!("{what} is written without a type suffix"));
    }
}

/// `MODULE name`: the file's first statement, once.
pub(super) fn module_stmt(p: &mut Parser) {
    let word = p.module_word("MODULE");
    p.start_node(ModuleStmt);
    let span = p.current_span();
    if let Some(line) = p.module_line {
        p.error(format!(
            "a file is one module: it has a `{word}` line already, at line {line}"
        ));
    } else if p.included {
        p.error("an included file cannot be a module: a program `IMPORT`s it, and does not include it");
    } else if !p.first_statement {
        p.error(format!("`{word}` must be the file's first statement"));
    }
    if p.module_line.is_none() {
        p.module_line = Some(p.line_of(span));
    }
    p.allow_feature_word = true;
    p.bump(); // MODULE
    if p.at(Ident) {
        plain_name(p, "a module's name");
        p.bump();
    } else {
        p.syntax_error(format!("expected the module's name after `{word}`"));
    }
    p.recover();
    p.finish_node();
}

/// `EXPORT name, ...`, below the `MODULE` line of a module file.
pub(super) fn export_stmt(p: &mut Parser) {
    let word = p.module_word("EXPORT");
    let module = p.module_word("MODULE");
    p.start_node(ExportStmt);
    if p.module_line.is_none() {
        p.error(format!("`{word}` stands in a module file, below its `{module}` line"));
    } else if p.past_head {
        p.error(format!(
            "the `{word}` list stands at the top of the module, below its `{module}` line and before its other \
             statements"
        ));
    }
    p.allow_feature_word = true;
    p.bump(); // EXPORT
    loop {
        if !p.at(Ident) {
            p.syntax_error("expected a name to export");
            break;
        }
        plain_name(p, "an exported name");
        p.bump();
        if !p.at(Comma) {
            break;
        }
        p.bump();
    }
    p.recover();
    p.finish_node();
}

/// `IMPORT name [AS alias] [FROM "path"]`, or `IMPORT item, ... FROM name`, at the head of the main file or a
/// module file.
pub(super) fn import_stmt(p: &mut Parser) {
    let word = p.module_word("IMPORT");
    p.start_node(ImportStmt);
    if p.included {
        p.error(format!(
            "an included file cannot `{word}`: the main file can, and its imports cover the files it includes"
        ));
    } else if p.past_head {
        p.error(format!(
            "`{word}` lines stand at the top of the file, before its other statements"
        ));
    }
    p.allow_feature_word = true;
    p.bump(); // IMPORT
    if !p.at(Ident) {
        p.syntax_error(format!("expected a module's name after `{word}`"));
        p.recover();
        p.finish_node();
        return;
    }
    if p.nth(1) == Some(StringLit) {
        // `IMPORT PYTHON "pandas" AS pd` (`studies\53`): the form stays free.
        let span = p.current_span();
        p.error_at(span, "importing a library of another language is not supported");
        p.rest_into_error_node();
        p.finish_node();
        return;
    }
    let mut items = 0;
    loop {
        if !p.at(Ident) {
            p.syntax_error("expected a name");
            break;
        }
        p.start_node(ImportItem);
        plain_name(p, "an imported name");
        p.bump();
        p.finish_node();
        items += 1;
        if !p.at(Comma) {
            break;
        }
        p.bump();
    }
    let mut alias = false;
    if p.at_word("AS") {
        if items > 1 {
            p.error("`AS` gives one module another name; this line names several");
        }
        p.start_node(ImportAlias);
        p.bump(); // AS
        if p.at(Ident) {
            plain_name(p, "an alias");
            p.bump();
            alias = true;
        } else {
            p.syntax_error("expected the module's other name after `AS`");
        }
        p.finish_node();
    }
    let mut from = false;
    if p.at_word("FROM") {
        p.start_node(ImportFrom);
        p.bump(); // FROM
        from = true;
        if p.at(StringLit) {
            if items > 1 {
                p.error("a module's file names one module; this line names several");
            }
            p.bump();
        } else if p.at(Ident) {
            if alias {
                p.error("`AS` gives a module another name; names brought in with `FROM` keep their own");
            }
            plain_name(p, "a module's name");
            p.bump();
        } else {
            p.syntax_error("expected a module's name or its file after `FROM`");
        }
        p.finish_node();
    }
    if p.at_word("FROM") {
        p.error(format!(
            "a line has one `FROM`: name the module's file on a line of its own, `{word} Words FROM \"words.bas\"`"
        ));
    } else if items > 1 && !from {
        p.error("several names are brought in with `FROM` and the module's name: `IMPORT a, b FROM Words`");
    }
    p.recover();
    p.finish_node();
}

#[cfg(test)]
mod tests {
    use crate::ast;
    use crate::tree::TreeId;
    use qb64rust_base::{FileId, show_bytes};

    /// The file's errors, after the line `head`.
    fn errors_with(head: &str, src: &str) -> Vec<String> {
        let src = format!("{head}{src}");
        let tree = crate::parser::parse_tree(TreeId(0), FileId(0), src.as_bytes());
        tree.diagnostics.list().iter().map(|d| d.message.clone()).collect()
    }

    /// The file's errors, after a `$EXTENSIONS:MODULES` line.
    fn errors(src: &str) -> Vec<String> {
        errors_with("$EXTENSIONS:MODULES\n", src)
    }

    type Parts = (Vec<String>, String, Option<String>, Option<String>, bool);

    /// The parts of the file's first `IMPORT` line: its items, its module, its alias and its path, as text, and
    /// whether it is bare.
    fn import(line: &str) -> Parts {
        let src = format!("$EXTENSIONS:MODULES\n{line}\n");
        let tree = crate::parser::parse_tree(TreeId(0), FileId(0), src.as_bytes());
        assert!(
            tree.diagnostics.list().is_empty(),
            "{line}: {:?}",
            tree.diagnostics.list()
        );
        let text = |t: crate::tree::Tok| show_bytes(&src.as_bytes()[t.span.start as usize..t.span.end as usize]);
        let stmt = tree.root().child_nodes().find_map(ast::ImportStmt::cast).unwrap();
        (
            stmt.items().map(text).collect(),
            stmt.module().map(text).unwrap(),
            stmt.alias().map(text),
            stmt.path().map(text),
            stmt.is_bare(),
        )
    }

    fn s(v: &str) -> String {
        v.to_string()
    }

    #[test]
    fn import_forms() {
        assert_eq!(
            import("IMPORT Words"),
            (vec![s("Words")], s("Words"), None, None, false)
        );
        assert_eq!(
            import("import words as w"),
            (vec![s("words")], s("words"), Some(s("w")), None, false)
        );
        let path = Some(s("\"lib/words.bas\""));
        assert_eq!(
            import("IMPORT Words FROM \"lib/words.bas\""),
            (vec![s("Words")], s("Words"), None, path, false)
        );
        assert_eq!(
            import("IMPORT Words AS W FROM \"w.bas\""),
            (vec![s("Words")], s("Words"), Some(s("W")), Some(s("\"w.bas\"")), false)
        );
        assert_eq!(
            import("IMPORT Tidy, Pad FROM Words"),
            (vec![s("Tidy"), s("Pad")], s("Words"), None, None, true)
        );
        assert_eq!(
            import("IMPORT Tidy FROM Words"),
            (vec![s("Tidy")], s("Words"), None, None, true)
        );
    }

    #[test]
    fn import_errors() {
        let one_from =
            "a line has one `FROM`: name the module's file on a line of its own, `IMPORT Words FROM \"words.bas\"`";
        assert_eq!(errors("IMPORT Tidy FROM Words FROM \"lib/words.bas\"\n"), [one_from]);
        assert_eq!(
            errors("IMPORT PYTHON \"pandas\" AS pd\n"),
            ["importing a library of another language is not supported"]
        );
        assert_eq!(
            errors("IMPORT a, b\n"),
            ["several names are brought in with `FROM` and the module's name: `IMPORT a, b FROM Words`"]
        );
        assert_eq!(
            errors("IMPORT a, b AS c\n"),
            ["`AS` gives one module another name; this line names several"]
        );
        assert_eq!(
            errors("IMPORT a AS c FROM Words\n"),
            ["`AS` gives a module another name; names brought in with `FROM` keep their own"]
        );
        assert_eq!(errors("IMPORT Words.Text\n"), ["an imported name has no dot"]);
        assert_eq!(
            errors("IMPORT Words$\n"),
            ["an imported name is written without a type suffix"]
        );
        let below = ["`IMPORT` lines stand at the top of the file, before its other statements"];
        assert_eq!(errors("PRINT 1\nIMPORT Words\n"), below);
        assert_eq!(errors("10 IMPORT Words\n"), below);
        // Comments, blank lines and metacommands do not end the head.
        assert!(errors("' imports\n\n$CONSOLE\nIMPORT Words\nIMPORT Lists\nPRINT 1\n").is_empty());
    }

    #[test]
    fn module_and_export() {
        assert!(errors("MODULE Words\nEXPORT Tidy, Pad\nEXPORT Rec\nIMPORT Lists\nDIM n AS LONG\n").is_empty());
        assert_eq!(
            errors("PRINT 1\nMODULE Words\n"),
            ["`MODULE` must be the file's first statement"]
        );
        assert_eq!(
            errors("MODULE Words\nMODULE Lists\n"),
            ["a file is one module: it has a `MODULE` line already, at line 2"]
        );
        assert_eq!(errors("MODULE Text.Utf8\n"), ["a module's name has no dot"]);
        assert_eq!(
            errors("MODULE Words\nDIM n AS LONG\nEXPORT n\n"),
            [
                "the `EXPORT` list stands at the top of the module, below its `MODULE` line and before its other \
                 statements"
            ]
        );
        assert_eq!(
            errors("EXPORT Tidy\n"),
            ["`EXPORT` stands in a module file, below its `MODULE` line"]
        );
        assert_eq!(
            errors("MODULE Words\nEXPORT Tidy$\n"),
            ["an exported name is written without a type suffix"]
        );
    }

    #[test]
    fn reserved_words() {
        let plain = |w: &str| {
            format!(
                "`{w}` is a reserved word in this file, since the extension `MODULES` is on; to keep the name, write \
                 `$EXTENSIONS:_MODULES`"
            )
        };
        assert_eq!(errors("import = 2\n"), [plain("import")]);
        assert_eq!(errors("DIM module AS LONG\n"), [plain("module")]);
        assert_eq!(errors("x = a.export\n"), [plain("a.export")]);
        // The underscore spelling: the plain words are names, and the underscore ones the statements.
        let under = |src: &str| errors_with("$EXTENSIONS:_MODULES\n", src);
        assert!(under("import = 2: module = 3: PRINT import + module\n").is_empty());
        assert!(under("_IMPORT Words\n").is_empty());
        assert_eq!(
            under("_import = 2\n"),
            ["`_import` is a reserved word in this file, since `$EXTENSIONS:_MODULES` turns modules on"]
        );
        // With the feature off nothing is reserved, and `IMPORT Words` is a statement `sema` judges.
        assert!(errors_with("", "import = 2: PRINT import\nIMPORT Words\nMODULE x\n").is_empty());
    }
}
