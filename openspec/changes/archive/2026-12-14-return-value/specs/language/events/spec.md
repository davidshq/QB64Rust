# Spec Delta: language/events

## ADDED Requirements

### Requirement: Event handlers where RETURNVALUE is on
Where the language extension `RETURNVALUE` is on, the `GOSUB label` form of `ON TIMER`, `ON KEY` and
`ON STRIG` SHALL be refused as `language/procedures`, "GOSUB is off where RETURNVALUE is on", says. The form
with a SUB's name SHALL work as this spec says.

#### Scenario: A key with a label
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds `ON KEY(1) GOSUB h`
- **THEN** the compile fails at that line
