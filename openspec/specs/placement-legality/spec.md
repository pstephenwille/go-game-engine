# placement-legality Specification

## Purpose

Decides whether a Placement is legal in a game, with the same answer in the browser and on the server.

## Requirements

### Requirement: Accept a legal Placement

A Placement SHALL be legal when its Point is on the board and empty.

#### Scenario: First Placement

- **WHEN** a Game Record has no moves and the Placement is at column 5, row 5
- **THEN** it is legal

#### Scenario: Empty Point beside a stone

- **WHEN** there is a stone at column 5, row 5 and the Placement is at column 6, row 5
- **THEN** it is legal

#### Scenario: Corners

- **WHEN** a Game Record has no moves and the Placement is at any corner, such as column 1, row 9
- **THEN** it is legal

### Requirement: Reject a Placement off the board

A Placement whose Point is not on the board SHALL be reported as `point-off-board`.

#### Scenario: Just past an edge

- **WHEN** the board size is 9 and the Placement is at column 10, row 5 or column 5, row 10
- **THEN** it is reported as `point-off-board`

#### Scenario: Before the first line

- **WHEN** the Placement is at column 0, row 5
- **THEN** it is reported as `point-off-board`

#### Scenario: Very large number

- **WHEN** the Placement is at column 1,000,000,000,000, row 5
- **THEN** it is reported as `point-off-board`

#### Scenario: Between lines

- **WHEN** the Placement is at column 1.5, row 5
- **THEN** it is reported as `point-off-board`

#### Scenario: Board size comes from the Game Record

- **WHEN** a test's Game Record has board size 3 and the Placement is at column 4, row 1
- **THEN** it is reported as `point-off-board`

#### Scenario: Larger Boards

- **WHEN** the board size is 13 or 19 and the Placement is just past an edge, such as column 20 on a 19×19 Board
- **THEN** it is reported as `point-off-board`, while the far corner, such as column 19, row 19, is legal

### Requirement: Reject a Placement on a stone

A Placement on a Point that already has a stone SHALL be reported as `point-occupied`, whichever color the stone is.

#### Scenario: Occupied Point

- **WHEN** there is a stone at column 5, row 5 and the Placement is there too
- **THEN** it is reported as `point-occupied`

#### Scenario: Column and row are not confused

- **WHEN** there is a stone at column 3, row 7 and the Placement is at column 7, row 3
- **THEN** it is legal

### Requirement: Use the contract's problem codes

Every code the engine reports SHALL be one the installed domain package's Gameplay Problem defines.

#### Scenario: Codes match the contract

- **WHEN** the engine's codes are compared with the Gameplay Problem schema
- **THEN** the schema contains each of them

### Requirement: Refuse a corrupt Game Record

When a Game Record cannot be replayed, the check SHALL fail with an error naming the problem, rather than report the new Placement as illegal.

#### Scenario: Two stones on one Point

- **WHEN** a Game Record places two stones on the same Point
- **THEN** the check fails with an error naming the move number

#### Scenario: Recorded Placement off the board

- **WHEN** a Game Record of board size 9 contains a Placement at column 10
- **THEN** the check fails with an error naming the move number

#### Scenario: Unknown kind of move

- **WHEN** a Game Record contains a kind of move the engine does not know
- **THEN** the check fails with an error naming it

### Requirement: Give the same answer everywhere

The published package SHALL give the same answers in Node and in a browser as the Rust code does.

#### Scenario: Domain fixtures

- **WHEN** each Game Record fixture in the installed domain package is replayed in Rust, in Node and in a browser
- **THEN** every one of its Placements is legal at the moment it was made

#### Scenario: Rejected Placements

- **WHEN** the same illegal Placements are checked in Rust, in Node and in a browser
- **THEN** each is reported with the same code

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

### Requirement: Reject a Placement while an agreement Move is due

A Placement SHALL be reported as `dead-stone-proposal-due` while a Dead Stone Proposal is due, and as `answer-due` while one awaits an answer.

#### Scenario: Black places instead of proposing

- **WHEN** both Players have just passed and Black places a Stone on an empty Point
- **THEN** it is reported as `dead-stone-proposal-due`

#### Scenario: White places instead of answering

- **WHEN** a Dead Stone Proposal awaits an answer and White places a Stone
- **THEN** it is reported as `answer-due`
