//! What a declaration means in the edition `next` (OpenSpec change `next-declarations`; specs `language/control-flow`,
//! `language/arrays-and-types`, `language/procedures`). The rules belong to the edition, so the verification suite,
//! which builds without one, cannot hold these programs. The longer ones are in `declarations\`, each with its reviewed
//! output. The compile errors are frontend tests (`tests\frontend\next_*.bas`).

use crate::source_order::{NEXT, prints_beside, prints_with};

/// "Two parts of an IF" and "A STATIC in a block": variables of one name in different blocks.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn each_block_has_its_own_variables() {
    prints_with(
        NEXT,
        include_str!("declarations/blocks.bas"),
        include_str!("declarations/blocks.out"),
    );
}

/// "Over a list" and "Over an enum", also over a map, a string and a record's list, in a SUB and in the edition `qb64pe`
/// with the extensions on.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_for_each_line_declares_its_variable() {
    let program = "$CONSOLE:ONLY\n\
        $EXTENSIONS:COLLECTIONS,ENUM,DIMINIT\n\
        ENUM Hue\n    Red\n    Green\nEND ENUM\n\
        TYPE Point\n    x AS LONG\nEND TYPE\n\
        DIM ages AS MAP OF STRING TO LONG, points AS LIST OF Point, p AS Point\n\
        ages[\"ann\"] = 30\n\
        p.x = 8: points.Add(p)\n\
        FOR EACH n AS LONG IN [3, 1, 2]: PRINT n;: NEXT\n\
        FOR EACH h AS Hue IN Hue: PRINT ENUMNAME$(h);: NEXT h\n\
        FOR EACH n AS STRING IN ages: PRINT n;: NEXT\n\
        FOR EACH c AS LONG IN \"AB\": PRINT c;: NEXT\n\
        FOR EACH q AS Point IN points: PRINT q.x: NEXT\n\
        Show\n\
        SYSTEM\n\
        SUB Show\n    FOR EACH n AS DOUBLE IN [1.5, 2.5]: PRINT n;: NEXT\n    PRINT\nEND SUB\n";
    let expected = " 3  1  2 RedGreenann 65  66  8 \n 1.5  2.5 \n";
    prints_with(NEXT, program, expected);
    prints_with("", program, expected);
}

/// "Changed by the body, in next": after its last pass a `FOR EACH` over an enum leaves what the body left.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_loop_over_an_enum_leaves_what_the_body_left() {
    let program = "$CONSOLE:ONLY\n\
        $EXTENSIONS:ENUM\n\
        ENUM Hue\n    Red\n    Green\n    Blue\nEND ENUM\n\
        DIM c AS Hue\n\
        FOR EACH c IN Hue: c = Hue.Red: NEXT\n\
        PRINT ENUMNAME$(c)\n\
        SYSTEM\n";
    prints_with(NEXT, program, "Red\n");
    prints_with("", program, "Blue\n");
}

/// The scenarios of "A DIM that runs again in the edition next": each kind of variable and array, in a loop of the main
/// module and of a SUB, after a jump back, and what keeps its value.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_dim_that_runs_again_sets_its_variables() {
    prints_with(
        NEXT,
        include_str!("declarations/dim_again.bas"),
        include_str!("declarations/dim_again.out"),
    );
}

/// The scenarios of "Fixed and resizable arrays", "REDIM", "ERASE" and "A parameter that may resize the caller's array"
/// that run, and "A resizable array in next" of `ToArray`.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_dim_says_whether_an_array_can_be_resized() {
    prints_with(
        NEXT,
        include_str!("declarations/resizable.bas"),
        include_str!("declarations/resizable.out"),
    );
}

/// The scenarios of "Resizing an array whose element is passed BYREF", with each way out of the call.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn an_array_is_not_resized_under_an_element_that_is_passed() {
    prints_with(
        NEXT,
        include_str!("declarations/lent.bas"),
        include_str!("declarations/lent.out"),
    );
    prints_with(
        NEXT,
        include_str!("declarations/lent_order.bas"),
        include_str!("declarations/lent_order.out"),
    );
}

/// A resizable array that a module exports is resized by the file that imports it, and by the module's SUB. A color
/// file of QB64pe's in the program is not held to the rules.
#[test]
#[ignore = "needs the QB64pe reference clone"]
fn a_module_exports_a_resizable_array() {
    prints_beside(
        NEXT,
        &[(
            "game.bas",
            "MODULE Game\nEXPORT names, Fill\nDIM SHARED names() AS STRING\n\
             SUB Fill (n AS LONG)\n    REDIM _PRESERVE names(n)\n    names(n) = \"last\"\nEND SUB\n",
        )],
        "$CONSOLE:ONLY\n$COLOR:32\nIMPORT Game\n\
         REDIM Game.names(2)\nGame.names(1) = \"one\"\nGame.Fill(4)\n\
         PRINT UBOUND(Game.names); Game.names(1); Game.names(4)\nSYSTEM\n",
        " 4 onelast\n",
    );
}
