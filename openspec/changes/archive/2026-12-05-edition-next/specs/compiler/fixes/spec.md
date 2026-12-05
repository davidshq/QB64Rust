## MODIFIED Requirements

### Requirement: Default off
A program with no `qb64rust.toml` above it, or whose file has no `[fixes]` table, SHALL be built with the fixes
its edition sets (spec `compiler/editions`): every fix off for the edition `qb64pe`, which is the edition of a
file with no `edition` key, and every fix on for the edition `next`. A `[fixes]` table SHALL go over the edition:
its `all` key replaces the edition's default, and a single fix's key replaces both.

#### Scenario: No file
- **WHEN** `p.bas` has no `qb64rust.toml` in its folder or above
- **THEN** it is built with every fix off

#### Scenario: The next edition
- **WHEN** `qb64rust.toml` holds `[project]` and `edition = "next"`, and no `[fixes]` table
- **THEN** the program is built with every fix on

#### Scenario: The next edition with the fixes off
- **WHEN** `qb64rust.toml` holds `edition = "next"` under `[project]`, and `all = false` under `[fixes]`
- **THEN** the program is built with every fix off
