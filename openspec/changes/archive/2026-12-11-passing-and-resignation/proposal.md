# Proposal

## Why

The engine knows only Placements, so no Game can end. Tracked as go-game-domain#18.

## What Changes

- A Game Record may contain Passes and Resignations.
- The engine reports whether a Game has ended, and how.
- **BREAKING**: a Game Record with a Move after Game End is corrupt. No stored Game has one.

Out of scope: scoring (go-game-domain#19).

## Capabilities

### New Capabilities

- `game-end`: whether a Game has ended, and how

### Modified Capabilities

- `board`: a Pass or a Resignation changes no Stones
- `placement-legality`: a Pass changes whose turn it is, and nothing is legal after Game End

## Impact

- `go-game-domain` 0.6.0 first defines the new Moves.
- The engine is published as 0.4.0. `go-game-gameplay` and then `go-game-fe` upgrade to it.
