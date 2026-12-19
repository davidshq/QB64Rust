//! Modules (OpenSpec change `modules`; spec `language/modules`): finding a module's file, import cycles, and a
//! module file built as a program. Each test writes its files into a temporary folder.

use crate::support::{self, COMPILER_LIMIT, run};
use qb64rust_base::extensions::Extensions;
use qb64rust_base::fixes::Fixes;
use qb64rust_driver::{FileLoader, Frontend, frontend_at};
use std::path::Path;
use std::process::Command;

const ON: &str = "$EXTENSIONS:MODULES\n";

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The front end of `main` (a path under `dir`, as written), with `project` as the project's folder when given.
fn front(dir: &Path, main: &str, project: Option<&Path>) -> Frontend {
    let path = dir.join(main);
    let root = dir.join("no-compiler-root");
    frontend_at(
        qb64rust_base::Platform::host(),
        main,
        std::fs::read(&path).unwrap(),
        |file| {
            let loader = FileLoader::new(&root, file, &path);
            Box::new(match project {
                Some(p) => loader.with_project(p, None, Extensions::OFF),
                None => loader,
            })
        },
        None,
        Fixes::OFF,
    )
}

fn messages(fe: &Frontend) -> Vec<String> {
    fe.diagnostics.list().iter().map(|d| d.message.clone()).collect()
}

/// The modules the program imports: each one's name as declared and its file's name as shown.
fn modules(fe: &Frontend) -> Vec<(String, String)> {
    fe.parsed
        .modules
        .iter()
        .map(|m| (m.name.clone(), fe.map.file(m.file).name.replace('\\', "/")))
        .collect()
}

/// A module file of the name, with nothing else in it.
fn module(name: &str) -> String {
    format!("{ON}MODULE {name}\n")
}

/// A module's SUB called with parentheses where `CALLPARENS` is on (spec `language/procedures`, "A SUB call with
/// parentheses", scenario "A module's SUB"), and the old form refused there with the form to write. The module
/// itself has the extension off: its own calls keep the old form.
#[test]
fn a_module_sub_with_parentheses() {
    let d = tempfile::tempdir().unwrap();
    let words = format!(
        "{ON}MODULE Words\nEXPORT Show\nSUB Show (a AS LONG, b AS LONG)\n    Twice a + b\nEND SUB\n\
         SUB Twice (n AS LONG)\n    PRINT 2 * n\nEND SUB\n"
    );
    write(&d.path().join("words.bas"), &words);
    let on = "$EXTENSIONS:MODULES, CALLPARENS\nIMPORT Words\n";
    write(
        &d.path().join("main.bas"),
        &format!("{on}Words.Show(3, 4)\nCALL Words.Show(1, 2)\n"),
    );
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(messages(&fe), Vec::<String>::new());
    write(&d.path().join("main.bas"), &format!("{on}Words.Show 3, 4\n"));
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(
        messages(&fe),
        ["a call takes its arguments in parentheses: `Words.Show(3, 4)`"]
    );
}

/// A `REF TYPE` a module exports (OpenSpec change `ref-type`, design D3): named with the module's name and bare, made
/// by the importing file, beside a type of the same name in that file. A type the module hides is the error at
/// the export that needs it, and a file with `REFTYPES` off cannot use the type (spec `language/shared-records`,
/// "Shared records with the feature off").
#[test]
fn a_shared_record_type_from_a_module() {
    let d = tempfile::tempdir().unwrap();
    let on = "$EXTENSIONS:MODULES, REFTYPES, DIMINIT\n";
    let world = |exports: &str| {
        format!(
            "{on}MODULE World\nEXPORT {exports}\nREF TYPE City\n    n AS LONG\n    army AS Army OR NOTHING\nEND TYPE\n\
             REF TYPE Army\n    men AS LONG\nEND TYPE\nDIM SHARED best AS City OR NOTHING\n\
             SUB Show (c AS City)\n    PRINT c.n\nEND SUB\n"
        )
    };
    let file = d.path().join("world.bas");
    let main = d.path().join("main.bas");
    write(&file, &world("City, Army, Show, best"));
    write(
        &main,
        &format!(
            "{on}IMPORT World\nIMPORT Show FROM World\nREF TYPE City\n    x AS LONG\nEND TYPE\n\
             DIM mine AS City = NEW City(x = 1)\nPRINT mine.x\n\
             DIM c AS World.City = NEW World.City(n = 2, army = NEW World.Army(men = 3))\nShow c\n\
             World.best = c\nIF World.best <> NOTHING THEN PRINT World.best.n\n"
        ),
    );
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(messages(&fe), Vec::<String>::new());

    write(
        &main,
        "$EXTENSIONS:MODULES\nIMPORT World\nDIM c AS World.City\nPRINT World.best.n\n",
    );
    let fe = front(d.path(), "main.bas", None);
    let off = "`City` is a shared record type (`REF TYPE`), which this file does not turn on: add the line \
               `$EXTENSIONS:REFTYPES` before its first statement";
    assert_eq!(messages(&fe), [off, off]);

    write(&file, &world("Show, best"));
    write(&main, &format!("{on}IMPORT World\n"));
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(
        messages(&fe),
        [
            "`City` must be exported because `Show` is",
            "`City` must be exported because `best` is"
        ]
    );
}

/// "An exported variable", scenarios "Read in a procedure" and "A member of an exported record": a SUB of the
/// main file and a SUB of another module read `Game.score` and `Game.player.moves`, and the main file's top level
/// sets them. Found by the guide's `grow-gem-hunt` (OpenSpec change `guide-topics`): both were "not declared".
#[test]
fn an_exported_variable_in_a_procedure() {
    let d = tempfile::tempdir().unwrap();
    let game = format!(
        "{ON}MODULE Game\nEXPORT score, Rec, player\nTYPE Rec\n    moves AS INTEGER\nEND TYPE\n\
         DIM SHARED score AS INTEGER\nDIM SHARED player AS Rec\n"
    );
    write(&d.path().join("game.bas"), &game);
    let board = format!(
        "{ON}MODULE Board\nIMPORT Game\nEXPORT Show\nSUB Show\n    PRINT Game.score; Game.player.moves\nEND SUB\n"
    );
    write(&d.path().join("board.bas"), &board);
    let main = format!(
        "{ON}IMPORT Game\nIMPORT Board\nOPTION _EXPLICIT\nGame.score = 5\nGame.player.moves = Game.score + 1\n\
         Board.Show\nShow\nSUB Show\n    Game.player.moves = Game.player.moves + Game.score\n    \
         PRINT Game.player.moves\nEND SUB\n"
    );
    write(&d.path().join("main.bas"), &main);
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(messages(&fe), Vec::<String>::new());
}

/// "Beside the importing file": `Words.BAS`, letter case ignored.
#[test]
fn beside_the_importing_file() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("main.bas"), &format!("{ON}IMPORT Words\n"));
    write(&d.path().join("Words.BAS"), &module("Words"));
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(
        modules(&fe),
        [("Words".to_string(), "Words.BAS".to_string())],
        "{:?}",
        messages(&fe)
    );
}

/// "In the project's folder": `src\main.bas` imports `Words`, which stands beside the settings file only.
#[test]
fn in_the_project_folder() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("src/main.bas"), &format!("{ON}IMPORT Words\n"));
    write(&d.path().join("words.bas"), &module("Words"));
    let fe = front(d.path(), "src/main.bas", Some(d.path()));
    let found = modules(&fe);
    assert_eq!(found.len(), 1, "{:?}", messages(&fe));
    assert!(found[0].1.ends_with("words.bas"), "{found:?}");
    // Without the project's folder the file is not found, and the error names the folder searched.
    let fe = front(d.path(), "src/main.bas", None);
    assert!(fe.parsed.modules.is_empty());
    let all = messages(&fe).join("\n");
    assert!(
        all.contains("no file `words.bas` for the module `Words`: looked in `src`"),
        "{all}"
    );
}

/// "A named file": `FROM "lib/words.bas"`, from the importing file's folder.
#[test]
fn a_named_file() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("main.bas"),
        &format!("{ON}IMPORT Words FROM \"lib/words.bas\"\n"),
    );
    write(&d.path().join("lib/words.bas"), &module("Words"));
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(
        modules(&fe),
        [("Words".to_string(), "lib/words.bas".to_string())],
        "{:?}",
        messages(&fe)
    );
    // A file that is not there.
    write(
        &d.path().join("main.bas"),
        &format!("{ON}IMPORT Words FROM \"nope.bas\"\n"),
    );
    let fe = front(d.path(), "main.bas", None);
    assert!(
        messages(&fe).contains(&"no file `nope.bas`".to_string()),
        "{:?}",
        messages(&fe)
    );
}

/// "Not found": the error names the file and each folder searched, the project's too, and says that the name is
/// no standard module.
#[test]
fn not_found() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("src/main.bas"), &format!("{ON}IMPORT Words\n"));
    let fe = front(d.path(), "src/main.bas", Some(d.path()));
    let all = messages(&fe).join("\n");
    let project = d.path().display().to_string();
    assert!(
        all.contains(&format!(
            "no file `words.bas` for the module `Words`: looked in `src`, `{project}`, and `Words` is no standard \
             module"
        )),
        "{all}"
    );
}

/// "A standard module" of "Finding the module's file" (OpenSpec change `utf8-strings`, design D6): `IMPORT Text`
/// with no `text.bas` in the folders searched imports the module that ships inside the compiler, shown under
/// `internal\support\modules\`. The front end is given no compiler folder (spec `language/modules`, "A standard
/// module", scenario "Without a compiler folder").
#[test]
fn a_standard_module() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("main.bas"),
        &format!("{ON}IMPORT Text\nPRINT Text.Count(\"ab\")\n"),
    );
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(
        modules(&fe),
        [("Text".to_string(), "internal/support/modules/text.bas".to_string())],
        "{:?}",
        messages(&fe)
    );
    assert!(messages(&fe).is_empty(), "{:?}", messages(&fe));
    // Under an alias, and with every extension of the project off: the module's own lines turn on what it uses.
    write(
        &d.path().join("main.bas"),
        &format!("{ON}IMPORT Text AS T\nPRINT T.Count(\"ab\")\n"),
    );
    let fe = front(d.path(), "main.bas", Some(d.path()));
    assert!(messages(&fe).is_empty(), "{:?}", messages(&fe));
}

/// "The project's own file wins": a `text.bas` beside the importing file is imported, not the standard module.
#[test]
fn the_projects_own_file_wins() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("main.bas"), &format!("{ON}IMPORT Text\n"));
    write(&d.path().join("text.bas"), &module("Text"));
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(
        modules(&fe),
        [("Text".to_string(), "text.bas".to_string())],
        "{:?}",
        messages(&fe)
    );
}

/// "Imported by a module": module `Words` imports `Text` and calls it; `Text` is no name of the main file, which
/// does not import it.
#[test]
fn a_standard_module_imported_by_a_module() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("words.bas"),
        &format!(
            "{ON}MODULE Words\nEXPORT Letters\nIMPORT Text\nFUNCTION Letters& (s AS STRING)\n    \
             Letters& = Text.Count(s)\nEND FUNCTION\n"
        ),
    );
    write(
        &d.path().join("main.bas"),
        &format!("{ON}IMPORT Words\nPRINT Words.Letters(\"ab\")\n"),
    );
    let fe = front(d.path(), "main.bas", None);
    assert!(messages(&fe).is_empty(), "{:?}", messages(&fe));
    assert_eq!(fe.parsed.modules.len(), 2);
    write(
        &d.path().join("main.bas"),
        &format!("{ON}IMPORT Words\nPRINT Text.Count(\"ab\")\n"),
    );
    let fe = front(d.path(), "main.bas", None);
    assert!(!messages(&fe).is_empty(), "`Text` is a name of the main file");
}

/// "A module's procedure with a built-in's name" (user, 2026-12-09): an exported `Left$` is called as
/// `Words.Left$`; imported bare it is an error; a hidden `Mid$` keeps the error of a built-in's name.
#[test]
fn a_procedure_with_a_builtins_name() {
    let d = tempfile::tempdir().unwrap();
    let words = |export: &str| {
        format!(
            "{ON}MODULE Words\nEXPORT {export}\nFUNCTION Left$ (s AS STRING, n AS LONG)\n    \
             Left$ = \"<\" + LEFT$(s, n) + \">\"\nEND FUNCTION\nFUNCTION Mid$ (s AS STRING)\n    Mid$ = s\n\
             END FUNCTION\n"
        )
    };
    write(&d.path().join("words.bas"), &words("Left, Mid"));
    write(
        &d.path().join("main.bas"),
        &format!("{ON}IMPORT Words\nPRINT Words.Left$(\"abc\", 2); LEFT$(\"abc\", 1); Words.Mid$(\"x\")\n"),
    );
    let fe = front(d.path(), "main.bas", None);
    assert!(messages(&fe).is_empty(), "{:?}", messages(&fe));
    write(
        &d.path().join("main.bas"),
        &format!("{ON}IMPORT Words\nIMPORT Left FROM Words\n"),
    );
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(
        messages(&fe),
        ["`Left` has the name of a built-in, so it is called only as `Words.Left`"]
    );
    write(&d.path().join("words.bas"), &words("Left"));
    write(&d.path().join("main.bas"), &format!("{ON}IMPORT Words\n"));
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(
        messages(&fe),
        ["`Mid$`: a procedure may not have the name of a keyword or a built-in"]
    );
}

/// "Without a compiler folder": `qb64rust -z` checks a program that imports `Text` from a folder that holds only
/// the program.
#[test]
fn a_standard_module_needs_no_folder() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("main.bas"),
        &format!("{ON}IMPORT Text\nPRINT Text.Count(\"ab\")\n"),
    );
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_qb64rust"));
    let o = run(
        cmd.current_dir(d.path()).args(["-z", "--no-settings", "main.bas"]),
        None,
        COMPILER_LIMIT,
        "compiler",
    );
    #[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    assert_eq!(o.status.code(), Some(0), "{out}");
}

/// "Another module's name" and "Not a module".
#[test]
fn a_file_that_is_another_module_or_none() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("main.bas"),
        &format!("{ON}IMPORT Words FROM \"text.bas\"\n"),
    );
    write(&d.path().join("text.bas"), &module("Text"));
    let fe = front(d.path(), "main.bas", None);
    let all = messages(&fe).join("\n");
    assert!(all.contains("`text.bas` is the module `Text`, not `Words`"), "{all}");
    write(&d.path().join("main.bas"), &format!("{ON}IMPORT Words\n"));
    write(&d.path().join("words.bas"), "PRINT 1\n");
    let fe = front(d.path(), "main.bas", None);
    let all = messages(&fe).join("\n");
    assert!(
        all.contains("`words.bas` is not a module: its first statement is not `MODULE Words`"),
        "{all}"
    );
}

/// "Two files that match", on a file system that tells letter case apart.
#[cfg(target_os = "linux")]
#[test]
fn two_files_that_match() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("main.bas"), &format!("{ON}IMPORT Words\n"));
    write(&d.path().join("words.bas"), &module("Words"));
    write(&d.path().join("Words.bas"), &module("Words"));
    let fe = front(d.path(), "main.bas", None);
    let all = messages(&fe).join("\n");
    assert!(
        all.contains("two files could be the module `Words`: `Words.bas` and `words.bas`"),
        "{all}"
    );
}

/// "The same module twice" in one file.
#[test]
fn the_same_module_twice() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("main.bas"), &format!("{ON}IMPORT Words\nIMPORT words\n"));
    write(&d.path().join("words.bas"), &module("Words"));
    let fe = front(d.path(), "main.bas", None);
    let all = messages(&fe).join("\n");
    assert!(all.contains("`words` is imported already, at line 2"), "{all}");
}

/// "No import cycle": two modules that import each other, and a module that imports itself.
#[test]
fn no_import_cycle() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("main.bas"), &format!("{ON}IMPORT Player\n"));
    write(
        &d.path().join("player.bas"),
        &format!("{ON}MODULE Player\nIMPORT Enemy\n"),
    );
    write(
        &d.path().join("enemy.bas"),
        &format!("{ON}MODULE Enemy\nIMPORT Player\n"),
    );
    let fe = front(d.path(), "main.bas", None);
    let all = messages(&fe).join("\n");
    assert!(
        all.contains(
            "`Player` imports `Enemy`, which imports `Player`: two modules cannot import each other; move what they \
             share into a module of its own"
        ),
        "{all}"
    );
    write(
        &d.path().join("player.bas"),
        &format!("{ON}MODULE Player\nIMPORT Player\n"),
    );
    let fe = front(d.path(), "main.bas", None);
    assert!(
        messages(&fe).contains(&"`Player` imports itself".to_string()),
        "{:?}",
        messages(&fe)
    );
}

/// "A module file is not a program": the build fails at the `MODULE` line, and no executable is written.
#[test]
fn a_module_file_is_not_a_program() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("words.bas"), &module("Words"));
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_qb64rust"));
    cmd.env(support::OBJECTS_LOCK_ENV, support::objects_lock());
    let o = run(
        cmd.current_dir(d.path()).arg("words.bas"),
        None,
        COMPILER_LIMIT,
        "compiler",
    );
    #[expect(clippy::disallowed_methods, reason = "the compiler's own messages")]
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    assert_eq!(o.status.code(), Some(1), "{out}");
    assert!(
        out.contains("words.bas:2:1: error: `words.bas` is a module, not a program: a program `IMPORT`s it"),
        "{out}"
    );
    assert!(!d.path().join(format!("words{}", std::env::consts::EXE_SUFFIX)).exists());
}

/// "Name length": a FUNCTION with a name of 40 characters, called as `Words.` and that name; and "Used from an
/// included file": `lib.bm`, included by the file that imports `Words`, calls it too.
#[test]
fn long_name_and_included_file() {
    let d = tempfile::tempdir().unwrap();
    let long = "A".repeat(40);
    write(
        &d.path().join("words.bas"),
        &format!("{ON}MODULE Words\nEXPORT {long}\nFUNCTION {long}$\n    {long}$ = \"x\"\nEND FUNCTION\n"),
    );
    write(
        &d.path().join("lib.bm"),
        &format!("{ON}SUB Show\n    PRINT Words.{long}$\nEND SUB\n"),
    );
    write(
        &d.path().join("main.bas"),
        &format!("{ON}IMPORT Words\nPRINT Words.{long}$\nShow\n'$INCLUDE:'lib.bm'\n"),
    );
    let fe = front(d.path(), "main.bas", None);
    assert!(messages(&fe).is_empty(), "{:?}", messages(&fe));
}

/// "A module's name clashes only with a name that can stand before a dot", inside the module: no name of it starts
/// with its own name and a dot.
#[test]
fn own_name_inside_the_module() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("words.bas"),
        &format!("{ON}MODULE Words\nDIM SHARED words.count AS LONG\n"),
    );
    write(&d.path().join("main.bas"), &format!("{ON}IMPORT Words\n"));
    let fe = front(d.path(), "main.bas", None);
    let want = "`words.count` has the name of this module, `Words`; rename this name";
    assert!(messages(&fe).iter().any(|m| m == want), "{:?}", messages(&fe));
}

/// A module file `words.bas` that exports `Tidy`, `Pad` and `Count` and hides `Strip`, and `lists.bas` that exports
/// `Count`.
fn bare_modules(dir: &Path) {
    write(
        &dir.join("words.bas"),
        &format!(
            "{ON}MODULE Words\nEXPORT Tidy, Pad, Count\nCONST Count = 1\nFUNCTION Strip$ (s AS STRING)\n    Strip$ = s\nEND \
             FUNCTION\nFUNCTION Tidy$ (s AS STRING)\n    Tidy$ = Strip$(s)\nEND FUNCTION\nFUNCTION Pad$ (s AS STRING)\n    \
             Pad$ = s\nEND FUNCTION\n"
        ),
    );
    write(
        &dir.join("lists.bas"),
        &format!("{ON}MODULE Lists\nEXPORT Count\nCONST Count = 2\n"),
    );
}

/// "A bare FUNCTION" and "A bare name of a module not imported whole": `Tidy$` bare, `Words.Pad$` qualified.
#[test]
fn bare_names() {
    let d = tempfile::tempdir().unwrap();
    bare_modules(d.path());
    write(
        &d.path().join("main.bas"),
        &format!("{ON}IMPORT Tidy FROM Words\nPRINT Tidy$(\"a\"); Words.Pad$(\"b\"); Words.Tidy$(\"c\")\n"),
    );
    let fe = front(d.path(), "main.bas", None);
    assert!(messages(&fe).is_empty(), "{:?}", messages(&fe));
}

/// The errors of "Names imported bare": "The program's own name", "Two modules with one name", and a name the module
/// does not export.
#[test]
fn bare_name_errors() {
    let d = tempfile::tempdir().unwrap();
    bare_modules(d.path());
    write(
        &d.path().join("main.bas"),
        &format!(
            "{ON}IMPORT Tidy, Strip FROM Words\nIMPORT Count FROM Lists\nPRINT Tidy$(\"a\")\nFUNCTION Tidy$ (s AS \
             STRING)\n    Tidy$ = s\nEND FUNCTION\n"
        ),
    );
    let fe = front(d.path(), "main.bas", None);
    let all = messages(&fe);
    for want in [
        "`Tidy` is defined in this file already, by `FUNCTION Tidy$` at line 5",
        "`Words` does not export `Strip`",
    ] {
        assert!(all.iter().any(|m| m == want), "{want}: {all:?}");
    }
    write(
        &d.path().join("main.bas"),
        &format!("{ON}IMPORT Count FROM Words\nIMPORT Count FROM Lists\nPRINT Count\n"),
    );
    let fe = front(d.path(), "main.bas", None);
    let all = messages(&fe);
    let want = "`Count` is imported from `Words` already";
    assert!(all.iter().any(|m| m == want), "{want}: {all:?}");
}

/// "The group turns modules on" (spec `compiler/extensions`): `$EXTENSIONS:QB64RUST` in the program, and the module
/// turns `MODULES` on by its own line.
#[test]
fn the_group_turns_modules_on() {
    let d = tempfile::tempdir().unwrap();
    write(
        &d.path().join("words.bas"),
        &format!("{ON}MODULE Words\nEXPORT Hello\nSUB Hello\n    PRINT \"hi\"\nEND SUB\n"),
    );
    write(
        &d.path().join("main.bas"),
        "$EXTENSIONS:QB64RUST\nIMPORT Words\nWords.Hello\n",
    );
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(messages(&fe), Vec::<String>::new());
    assert_eq!(modules(&fe).len(), 1);
}

/// Procedures and calls in files with different settings (spec `language/procedures`, "Procedures and calls in
/// files with different settings" and "A call from a file where PARAMS is off"; OpenSpec change
/// `parameter-passing`, design 8): the file that defines a procedure decides how it takes its arguments. Each
/// argument of the main file's calls is "ref" (the procedure works on the caller's variable), "copy" or "array".
#[test]
fn params_on_and_off_across_files() {
    use qb64rust_sema::{Arg, StmtKind};
    let passes = |fe: &Frontend| -> Vec<Vec<&'static str>> {
        let calls = fe.program.stmts.iter().filter_map(|s| match &s.kind {
            StmtKind::Call { args, .. } => Some(args),
            _ => None,
        });
        calls
            .map(|args| {
                args.iter()
                    .map(|a| match a {
                        Arg::Ref(_) => "ref",
                        Arg::Temp(..) => "copy",
                        Arg::Array(_) => "array",
                        _ => "other",
                    })
                    .collect()
            })
            .collect()
    };
    let d = tempfile::tempdir().unwrap();
    let (words, main) = (d.path().join("words.bas"), d.path().join("main.bas"));
    // "An old procedure called from a new file": it changes `n&`, as it always did.
    write(
        &words,
        "$EXTENSIONS:MODULES\nMODULE Words\nEXPORT Bump\nSUB Bump (x AS LONG)\n    x = x + 1\nEND SUB\n",
    );
    write(
        &main,
        "$EXTENSIONS:MODULES, PARAMS\nIMPORT Words\nn& = 1\nWords.Bump n&\nPRINT n&\n",
    );
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(messages(&fe), Vec::<String>::new());
    assert_eq!(passes(&fe), [["ref"]]);
    // "A new procedure called from an old file": `Show` takes a copy, `Bump` and `Fill` the caller's variable,
    // with a plain argument.
    write(
        &words,
        "$EXTENSIONS:MODULES, PARAMS\nMODULE Words\nEXPORT Bump, Show, Fill\nSUB Bump (BYREF x AS LONG)\n    x = x + \
         1\nEND SUB\nSUB Show (x AS LONG)\n    x = x + 1\nEND SUB\nSUB Fill (BYREF a() AS LONG)\n    a(1) = 7\nEND SUB\n",
    );
    write(
        &main,
        "$EXTENSIONS:MODULES\nIMPORT Words\nn& = 1\nWords.Show n&\nWords.Bump n&\nDIM v&(1 TO 3)\nWords.Fill v&()\n",
    );
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(messages(&fe), Vec::<String>::new());
    assert_eq!(passes(&fe), [["copy"], ["ref"], ["array"]]);
    // "An expression from an old file".
    write(&main, "$EXTENSIONS:MODULES\nIMPORT Words\nWords.Bump n& + 1\n");
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(
        messages(&fe),
        ["a `BYREF` argument is a variable, an array element, a member or a whole array: `n& + 1` is none"]
    );
    // A new file writes `BYREF` where the header has it, also for another file's procedure.
    write(
        &main,
        "$EXTENSIONS:MODULES, PARAMS\nIMPORT Words\nWords.Bump BYREF n&\nWords.Bump n&\n",
    );
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(
        messages(&fe),
        ["the parameter `x` is `BYREF`: write `BYREF n&` to let the procedure change it"]
    );
}

/// A module's FUNCTION with several results (OpenSpec change `return-value`): the main file takes both with
/// `q&, r& = Words.DivMod(17, 5)`, and a call that takes one value is refused there too.
#[test]
fn a_module_function_with_two_results() {
    let d = tempfile::tempdir().unwrap();
    let on = "$EXTENSIONS:MODULES, RETURNVALUE\n";
    write(
        &d.path().join("words.bas"),
        &format!(
            "{on}MODULE Words\nEXPORT DivMod\nFUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, \
             remainder AS LONG)\n    RETURN a \\ b, a MOD b\nEND FUNCTION\n"
        ),
    );
    write(
        &d.path().join("main.bas"),
        &format!("{on}IMPORT Words\nq&, r& = Words.DivMod(17, 5)\nPRINT q&; r&\n"),
    );
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(messages(&fe), Vec::<String>::new());
    write(
        &d.path().join("main.bas"),
        &format!("{on}IMPORT Words\nPRINT Words.DivMod(17, 5)\n"),
    );
    let fe = front(d.path(), "main.bas", None);
    assert_eq!(
        messages(&fe),
        [
            "`Words.DivMod` returns 2 values, so only a statement that takes them may call it, as `a, b = \
             Words.DivMod(…)`"
        ]
    );
}
