# captures Specification

## Purpose

Counts the Stones each Color has captured, so that both Players see the same counts. Area Scoring ignores the counts.

## Requirements

### Requirement: Count Captures

The engine SHALL report, for each Color, how many of the other Player's Stones its Placements have captured.

#### Scenario: One Stone captured

- **WHEN** Black's Placement takes the last Liberty of one White Stone
- **THEN** Black has captured 1 Stone and White none

#### Scenario: A group captured

- **WHEN** White's Placement captures a group of two Black Stones
- **THEN** White has captured 2 Stones

### Requirement: Leave Dead Stones out

Dead Stones removed by an Acceptance SHALL NOT count as captured.

#### Scenario: Accepted Dead Stone

- **WHEN** White accepts a Dead Stone Proposal whose candidate is one White Stone
- **THEN** neither Color has captured any Stones
