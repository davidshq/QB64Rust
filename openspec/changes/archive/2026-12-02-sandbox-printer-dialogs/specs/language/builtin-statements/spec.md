# Spec Delta

## MODIFIED Requirements

### Requirement: LPRINT
`LPRINT` SHALL compile in every form console `PRINT` has (items, `;` and `,`, `TAB` and `SPC`, `USING`), to the
runtime calls the old compiler writes for the printer. It runs only in the sandbox family, which prints its pages
to a file and compares them with QB64pe's (spec `testing/desktop-sandbox`).

#### Scenario: Items and zones
- **WHEN** `LPRINT "a"; 1, "b"` and `LPRINT` are compiled by both compilers
- **THEN** the runtime calls are the same

#### Scenario: TAB to the printer
- **WHEN** `LPRINT TAB(5); "x"` is compiled by both compilers
- **THEN** the runtime calls are the same

#### Scenario: A page printed
- **WHEN** the sandbox family's program runs `LPRINT` with items, zones and `TAB`, then ends
- **THEN** the printed page's summary matches the one recorded from QB64pe's build
