# Spec Delta

## ADDED Requirements

### Requirement: Reject a Placement that breaks Situational Superko

A Placement that would return the Board to an earlier state in the Game with the same Player's turn next SHALL be reported as `situational-superko`.

#### Scenario: Retaking at once

- **WHEN** a Player captures one Stone, and the Placement would capture the capturing Stone and restore the Board
- **THEN** it is reported as `situational-superko`

#### Scenario: Retaking after the Board has changed

- **WHEN** both Players have placed Stones elsewhere since the Capture
- **THEN** the same Placement is legal

#### Scenario: Earlier state several Moves back

- **WHEN** the Placement would restore the Board of six Moves before, with the same Player's turn next
- **THEN** it is reported as `situational-superko`

#### Scenario: Same Board, other Player's turn

- **WHEN** the Placement would restore an earlier Board, but with the other Player's turn next
- **THEN** it is legal

#### Scenario: Recorded repetition

- **WHEN** a Game Record contains a Placement that breaks Situational Superko
- **THEN** the check fails with an error naming the move number
