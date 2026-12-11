# Proposal

## Why

A Game that ends by Passes has no winner. Tracked as go-game-domain#19.

## What Changes

- The engine works out each Player's score, by Area Scoring with Komi, and who won.

Out of scope: agreeing on dead Stones (go-game-domain#8).

## Capabilities

### New Capabilities

- `score`: each Player's score and who won

### Modified Capabilities

None.

## Impact

- The engine is published as 0.5.0. `go-game-fe` upgrades to it. Gameplay need not, because nothing it accepts or stores changes.
