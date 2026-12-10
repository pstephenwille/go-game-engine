# Tasks

Each behavior is built test first, one at a time, with cases in `test-cases/` that the Rust and package tests share.

## 1. Contract

- [x] 1.1 Add `self-capture` to `go-game-domain`'s Gameplay Problem and publish it; the package installs here

## 2. Captures

- [x] 2.1 Report the Stones on the Board; cases cover no Moves and two Placements
- [x] 2.2 Capture Stones without Liberties; cases cover each scenario in the `board` spec
- [x] 2.3 Allow a Placement where a Stone was captured; a case covers it

## 3. Self-Capture

- [x] 3.1 Reject Self-Capture; cases cover each scenario in the `placement-legality` spec

## 4. Release

- [x] 4.1 Raise the version to 0.2.0; `pnpm check` and `pnpm test` pass

## Workflow follow-up

- Merge, and confirm that 0.2.0 is published.
