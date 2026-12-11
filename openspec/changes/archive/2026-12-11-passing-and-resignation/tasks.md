# Tasks

Each behavior is built test first, with cases in `test-cases/` that the Rust and package tests share.

## 1. Contract

- [x] 1.1 Define Passes, Resignations, their events and `game-ended` in `go-game-domain`, and publish it as 0.6.0; the package installs here

## 2. New Moves

- [x] 2.1 Read Passes and Resignations; cases cover the `board` spec
- [x] 2.2 Count a Pass in Situational Superko; a case covers it

## 3. Game End

- [x] 3.1 Report the end by Passes; cases cover each scenario
- [x] 3.2 Report the end by Resignation; cases cover each Color
- [x] 3.3 Reject a Placement after Game End, and a Game Record that has a later Move; cases cover both

## 4. Release

- [x] 4.1 Raise the version to 0.4.0; `pnpm check` and `pnpm test` pass

## Workflow follow-up

- Merge, and confirm that 0.4.0 is published.
