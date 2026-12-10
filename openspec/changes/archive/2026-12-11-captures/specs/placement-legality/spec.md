# Spec Delta

## ADDED Requirements

### Requirement: Accept a Placement where a Stone was captured

A Placement SHALL be legal on a Point whose Stone has been captured, unless another rule forbids it.

#### Scenario: Emptied Point

- **WHEN** a Stone has been captured and the Placement is on its Point, with a Liberty
- **THEN** it is legal

### Requirement: Reject Self-Capture

A Placement that would leave the Player's own Stones without Liberties, after any Capture it makes, SHALL be reported as `self-capture`.

#### Scenario: Surrounded Point

- **WHEN** the Placement's Point is surrounded by the other Player's Stones, and it captures nothing
- **THEN** it is reported as `self-capture`

#### Scenario: Own last Liberty

- **WHEN** the Placement takes the last Liberty of the Player's own connected Stones
- **THEN** it is reported as `self-capture`

#### Scenario: Capturing makes room

- **WHEN** the Placement's Point is surrounded, and it captures one of the surrounding Stones
- **THEN** it is legal

#### Scenario: Joining Stones that have a Liberty

- **WHEN** the Placement's Point has no empty neighbor, but it joins the Player's own Stones that have another Liberty
- **THEN** it is legal

#### Scenario: Recorded Self-Capture

- **WHEN** a Game Record contains a Self-Capture
- **THEN** the check fails with an error naming the move number
