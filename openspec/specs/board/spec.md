# board Specification

## Purpose

Works out which Stones are on the Board from a Game Record, so that anything showing a Game agrees with the rules.

## Requirements

### Requirement: Report the Stones on the Board

The engine SHALL report every Stone on the Board after a Game Record's Moves, each with its Point and Color. Black places first, and the Colors alternate, except that every Dispute gives Black the next Turn.

#### Scenario: No Moves

- **WHEN** a Game Record has no Moves
- **THEN** no Stones are reported

#### Scenario: Two Placements

- **WHEN** a Game Record has two Placements
- **THEN** a black Stone is reported at the first one's Point, and a white Stone at the second's

### Requirement: Capture Stones without Liberties

After a Placement, the other Player's Stones that have no Liberties SHALL be off the Board.

#### Scenario: One Stone

- **WHEN** Black takes a white Stone's last Liberty
- **THEN** that Stone is no longer reported

#### Scenario: Edge and corner

- **WHEN** Black takes the last Liberty of a white Stone at the edge or in a corner
- **THEN** that Stone is no longer reported

#### Scenario: Connected Stones

- **WHEN** Black takes the last Liberty that several connected white Stones share
- **THEN** none of them is reported

#### Scenario: Two groups at once

- **WHEN** one Placement takes the last Liberty of two separate white groups
- **THEN** neither is reported

#### Scenario: A Liberty left

- **WHEN** connected white Stones still have one Liberty
- **THEN** all of them are reported

#### Scenario: Larger Boards

- **WHEN** Black takes the last Liberty of a white Stone at the far edge or corner of a 13×13 or 19×19 Board
- **THEN** that Stone is no longer reported

#### Scenario: Diagonal neighbors

- **WHEN** two white Stones touch only diagonally and Black captures one
- **THEN** the other is still reported

#### Scenario: Capture before Self-Capture

- **WHEN** a Placement with no Liberties of its own takes a white Stone's last Liberty
- **THEN** the white Stone is no longer reported, and the new Stone is

### Requirement: Leave the Stones alone on a Pass or Resignation

A Pass or a Resignation SHALL change no Stones, and a Pass SHALL give the turn to the other Player.

#### Scenario: Placement after a Pass

- **WHEN** Black passes as the first Move and White then places a Stone
- **THEN** only that Stone is reported, and it is white
