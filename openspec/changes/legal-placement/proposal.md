# Proposal

## Why

The browser and the Gameplay service must agree on whether a Placement is legal. This change builds the first piece of the shared engine, with the simplest two rules, to prove that one Rust build can serve both.

## What Changes

- Add a rules engine that checks one Placement: the Point is on the board and empty.
- Publish it to GitHub Packages as `@pstephenwille/go-game-engine` 0.1.0, usable from Node and the browser.
- Run the domain package's Game Record fixtures against the Rust code and the published build.

## Capabilities

### New Capabilities

- `placement-legality`: whether a Placement is legal in a game, given its Game Record.

### Modified Capabilities

None.

## Impact

- `go-game-engine`: the Rust crate, the npm package around it, tests, static analysis and a publish workflow.
- `go-game-gameplay` (slice 6) and `go-game-fe` (slice 7) will install the package. Neither changes now.
