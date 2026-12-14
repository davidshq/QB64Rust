# Spec Delta: language/control-flow

## ADDED Requirements

### Requirement: GOSUB where RETURNVALUE is on
Where the language extension `RETURNVALUE` is on, `GOSUB`, `ON … GOSUB` and `RETURN` in the main module
SHALL be refused as `language/procedures`, "GOSUB is off where RETURNVALUE is on", says. `GOTO` and
`ON … GOTO` SHALL work as this spec says.

#### Scenario: ON n GOSUB
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds `ON n GOSUB a, b`
- **THEN** the compile fails at that line
