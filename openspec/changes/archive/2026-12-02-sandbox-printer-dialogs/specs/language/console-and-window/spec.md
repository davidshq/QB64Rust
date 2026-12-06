# Spec Delta

## MODIFIED Requirements

### Requirement: Dialogs and the window's place are compiled
The dialogs (`_MESSAGEBOX` as statement and function, `_OPENFILEDIALOG$`, `_SAVEFILEDIALOG$`,
`_SELECTFOLDERDIALOG$`, `_COLORCHOOSERDIALOG`, `_INPUTBOX$`), `_NOTIFYPOPUP`, `_SCREENMOVE`, `_SCREENCLICK` and
`_SCREENPRINT` SHALL compile, in every form the old compiler accepts, to its runtime calls, and the forms it
rejects SHALL be its errors. The dialogs run only in the sandbox family, each answered by a script, and the value
each returns is compared with QB64pe's. `_NOTIFYPOPUP`, `_SCREENMOVE`, `_SCREENCLICK` and
`_SCREENPRINT` run only in the sandbox family, in the test VM, each program reading back what it did (spec
`testing/desktop-sandbox`; `tests\sandbox\notifypopup_err`, `screenmove_readback`, `screenclick_mousebutton`,
`screenprint_inkey`).

#### Scenario: Optional arguments of a dialog
- **WHEN** a program has `_MESSAGEBOX "t", "m"`, `r& = _MESSAGEBOX("t", "m", "yesno", "warning")`, `f$ =
  _OPENFILEDIALOG$("t")` and `f$ = _SELECTFOLDERDIALOG$`
- **THEN** each compiles, and the call-site check finds each call equal to the old compiler's

#### Scenario: The window moved
- **WHEN** a program has `_SCREENMOVE 10, 20` and `_SCREENMOVE _MIDDLE`
- **THEN** each compiles, and the call-site check finds each call equal to the old compiler's

#### Scenario: A colour and a line of text asked for
- **WHEN** a program has `c& = _COLORCHOOSERDIALOG`, `c& = _COLORCHOOSERDIALOG("t", &HFF0000)`,
  `a$ = _INPUTBOX$` and `a$ = _INPUTBOX$("t", "m", "d")`
- **THEN** each compiles, and the call-site check finds each call equal to the old compiler's

#### Scenario: A notification
- **WHEN** a program has `_NOTIFYPOPUP`, `_NOTIFYPOPUP "t"` and `_NOTIFYPOPUP "t", "m", "warning"`
- **THEN** each compiles, and the call-site check finds each call equal to the old compiler's

#### Scenario: A click and keys on the desktop
- **WHEN** a program has `_SCREENCLICK 10, 20`, `_SCREENCLICK 10, 20, 2` and `_SCREENPRINT "abc"`
- **THEN** each compiles, and the call-site check finds each call equal to the old compiler's

#### Scenario: A dialog answered in the sandbox family
- **WHEN** the sandbox family's program for `_COLORCHOOSERDIALOG` opens the dialog with the default `&HFF0000` and
  the answering script presses OK
- **THEN** the value it returns is the one QB64pe's build returned, as recorded
