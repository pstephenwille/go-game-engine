# Tasks

## 1. Setup

- [x] 1.1 Upgrade the domain to 0.15.0. Verify: `pnpm install` and `cargo test` pass.

## 2. Rules (test first, shared cases in `test-cases/`)

- [x] 2.1 Read the three new Moves from a Game Record. Verify: a case with a proposal no longer fails as an unknown move.
- [x] 2.2 Two Passes make a Dead Stone Proposal due instead of ending the Game. Add `dueMove`. Verify: game-ends and the new due-moves cases.
- [x] 2.3 Add `checkMove`, which checks Placements, Passes, Resignations, proposals, Acceptances and Disputes with the new codes. It replaces `checkPlacement`. Verify: the new move-checks cases and the existing placements cases.
- [x] 2.4 An Acceptance ends the Game, and after a Dispute two Passes end it. Verify: game-ends cases.
- [x] 2.5 A corrupt agreement Move is an error. Verify: corrupt-game-records cases.
- [x] 2.6 Remove Dead Stones in `score` and report `deadStones`. Verify: scores cases.
- [x] 2.7 Add `connectedStones`. Verify: connected-stones cases.

## 3. Package

- [x] 3.1 Update `npm/engine.ts` types and the package tests. Every reported code must be in the contract. Verify: `pnpm test` passes in Node and Chromium.
- [x] 3.2 Update the main specs from the deltas, bump the version to 0.6.0, and pass `pnpm check`. Verify: `openspec validate --specs --strict` passes.
- [ ] 3.3 Open a PR that closes go-game-domain#67, and merge it once CI passes. Verify: 0.6.0 is published.
