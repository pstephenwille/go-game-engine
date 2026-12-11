# game-end Specification

## Purpose

Decides whether a Game has ended and how, with the same answer in the browser and on the server.

## Requirements

### Requirement: End a Game by consecutive Passes

A Game SHALL have ended when its last two Moves are a Black Pass and then a White Pass, reported as `passes`.

#### Scenario: White passes last

- **WHEN** Black passes and then White passes
- **THEN** the Game has ended by `passes`

#### Scenario: Black passes last

- **WHEN** White passes and then Black passes
- **THEN** the Game has not ended

#### Scenario: White passes again

- **WHEN** White passes, Black passes and White passes again
- **THEN** the Game has ended by `passes`

#### Scenario: Placement between Passes

- **WHEN** Black passes, White places a Stone, Black places a Stone and White passes
- **THEN** the Game has not ended

### Requirement: End a Game by Resignation

A Game SHALL have ended when a Player resigns, reported as `resignation` with the Color that resigned.

#### Scenario: Either Player resigns

- **WHEN** Black or White resigns on their turn
- **THEN** the Game has ended by `resignation`, naming their Color

### Requirement: Allow no Move after Game End

A Game Record with a Move after Game End SHALL be an error naming that Move's number.

#### Scenario: Move after Game End

- **WHEN** a Game Record has any Move after a Resignation, or after the Passes that ended the Game
- **THEN** the engine fails with an error naming that Move's number
