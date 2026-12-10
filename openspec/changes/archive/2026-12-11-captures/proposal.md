# Proposal

## Why

The engine knows which Points are occupied but never removes a Stone, so a Game of Go cannot be played. Tracked as go-game-domain#16.

## What Changes

- A Placement captures the other Player's Stones that it leaves without Liberties.
- A Placement that would be a Self-Capture is illegal, reported as `self-capture`.
- **BREAKING**: a Game Record that contains a Self-Capture is now corrupt. Only test Games could.
- The engine reports which Stones are on the Board, so the site can draw it.

Out of scope: Situational Superko (go-game-domain#17), passing and scoring.

## Capabilities

### New Capabilities

- `board`: which Stones are on the Board after a Game Record's Moves

### Modified Capabilities

- `placement-legality`: an emptied Point can be played again; Self-Capture is illegal

## Impact

- `go-game-domain` first adds the `self-capture` code to the Gameplay Problem and publishes it.
- The engine is published as 0.2.0. `go-game-gameplay` and then `go-game-fe` upgrade to it.
