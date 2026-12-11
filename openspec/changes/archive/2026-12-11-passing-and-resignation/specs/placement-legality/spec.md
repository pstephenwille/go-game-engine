# Spec Delta

## ADDED Requirements

### Requirement: Count a Pass in Situational Superko

The state after a Pass SHALL count as an earlier state in the Game.

#### Scenario: Passing to allow a retake

- **WHEN** a Player captures one Stone, both Players pass without ending the Game, and the retaking Placement would restore an earlier Board with the same Player's turn next
- **THEN** it is reported as `situational-superko`

### Requirement: Reject a Placement after Game End

A Placement after Game End SHALL be reported as `game-ended`.

#### Scenario: Placement after Game End

- **WHEN** the Game has ended and the Placement is on an empty Point
- **THEN** it is reported as `game-ended`
