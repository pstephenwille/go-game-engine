# Proposal

## Why

The Game screen should show how many Stones each Player has captured (go-game-domain#22). Captures are worked out by replaying the Game Record, which is the engine's job. Issue go-game-domain#73.

## What Changes

- New `captures(gameRecord)` reports how many of the other Player's Stones each Color has captured. Dead Stones removed by an Acceptance are not counted.
- Additive change, so the version is 0.6.1.

## Capabilities

### New Capabilities

- `captures`: counting each Color's Captures.

### Modified Capabilities

None.

## Impact

`src/board.rs`, `src/bindings.rs`, `npm/engine.ts`, `test-cases/captures.json`, `tests/captures.rs` and `package-tests/engine.test.ts`.
