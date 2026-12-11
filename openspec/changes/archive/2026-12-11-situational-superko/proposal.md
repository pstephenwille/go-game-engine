# Proposal

## Why

After a Capture, a Placement can return the Board to an earlier state, so a Game could repeat forever. Tracked as go-game-domain#17.

## What Changes

- A Placement that breaks Situational Superko is illegal, reported as `situational-superko`.
- **BREAKING**: a Game Record that contains one is now corrupt. Only test Games could.

Out of scope: passing (go-game-domain#18).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `placement-legality`: Situational Superko

## Impact

- `go-game-domain` 0.5.0 defines the code.
- The engine is published as 0.3.0. `go-game-gameplay` and then `go-game-fe` upgrade to it.
