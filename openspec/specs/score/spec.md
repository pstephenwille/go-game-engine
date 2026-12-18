# score Specification

## Purpose

Works out the score from a Game Record, so that both Players see the same one.

## Requirements

### Requirement: Score by Area Scoring

A Player's score SHALL be the number of their Stones on the Board plus the number of empty Points surrounded only by their Stones.

#### Scenario: Surrounded Points

- **WHEN** a Player's Stones wall off part of the Board
- **THEN** the empty Points inside count toward that Player, and each is reported

#### Scenario: Points beside both Players

- **WHEN** connected empty Points touch Stones of both Colors
- **THEN** they count toward neither Player

#### Scenario: Stone left inside

- **WHEN** a Stone is left on the Board inside the other Player's wall
- **THEN** it counts toward its own Player, and the empty Points it touches count toward neither

#### Scenario: Captured Stones

- **WHEN** Stones have been captured
- **THEN** they do not count

#### Scenario: Diagonal gap

- **WHEN** empty Points inside and outside a wall touch only diagonally
- **THEN** the wall still surrounds the Points inside

#### Scenario: Only one Color

- **WHEN** only Black has Stones on the Board
- **THEN** every empty Point counts toward Black

#### Scenario: Empty Board

- **WHEN** the Board has no Stones
- **THEN** no Point counts toward either Player

### Requirement: Add Komi

White's score SHALL also include a Komi of 7.5.

#### Scenario: Empty Board

- **WHEN** the Board has no Stones
- **THEN** White wins by 7.5

### Requirement: Name the winner

The engine SHALL report the Player with the higher score as the winner, and by how much.

#### Scenario: Black ahead on the Board by more than Komi

- **WHEN** Black's score is higher than White's, with Komi
- **THEN** Black wins by the difference

#### Scenario: Black ahead on the Board by less than Komi

- **WHEN** Black's Stones and Points outnumber White's by less than 7.5
- **THEN** White wins by the difference

### Requirement: Remove Dead Stones before scoring

When the last candidates are accepted, the candidates of the Dead Stone Proposal and of White's Acceptance, each with every Stone connected to it, SHALL be removed before Area Scoring and reported as the Dead Stones.

#### Scenario: Accepted Dead Stone inside a wall

- **WHEN** White accepts a proposal whose candidate is a White Stone inside Black's wall
- **THEN** that Stone does not count, the Points around it count toward Black, and it is reported as a Dead Stone

#### Scenario: One candidate in a group

- **WHEN** the candidate is one Stone of a connected White group
- **THEN** the whole group is removed and reported

#### Scenario: Disputed proposal

- **WHEN** White disputes the proposal
- **THEN** no Stones are removed and none are reported

#### Scenario: Both Players' candidates accepted

- **WHEN** White accepts the proposal and identifies a Black Stone, and Black accepts
- **THEN** the proposal's White Stone and White's Black Stone are both removed and reported

#### Scenario: White's candidates disputed

- **WHEN** White accepts the proposal and identifies a Black Stone, and Black disputes
- **THEN** no Stones are removed and none are reported
