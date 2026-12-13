# Proposal

## Why

Domain 0.15.0 (ADR 0007) adds the AGA dead-stone agreement: after both Players pass, Black makes a Dead Stone Proposal and White answers with an Acceptance or a Dispute. The engine decides legality, Game End and the score in both the browser and Gameplay, so it must know the new Moves. Issue go-game-domain#67, part of #8.

## What Changes

- The Game Record's Moves gain `dead-stone-proposal` (with `candidates`), `acceptance` and `dispute`.
- **BREAKING**: Two consecutive Passes end a Game only after a Dispute. Otherwise they make a Dead Stone Proposal due.
- **BREAKING**: `checkMove(gameRecord, move)` replaces `checkPlacement`, and it checks every kind of Move. The problem codes come from the contract, and the type `PlacementProblem` becomes `MoveProblem`.
- New `dueMove(gameRecord)` reports when a Dead Stone Proposal or its answer is due.
- New `connectedStones(gameRecord, point)` returns the Stone on a Point and every Stone connected to it.
- `gameEnd` adds the reason `acceptance`. `score` removes the Dead Stones after an Acceptance and lists them in `deadStones`.
- The domain upgrades to 0.15.0, and the package version becomes 0.6.0.

## Capabilities

### New Capabilities

- `dead-stone-agreement`: which Move is due once both Players pass, and which Dead Stone Proposals, Acceptances and Disputes are legal.

### Modified Capabilities

- `game-end`: Passes end a Game only after a Dispute, and an Acceptance ends it.
- `score`: Dead Stones are removed before Area Scoring.
- `placement-legality`: a Placement is refused while a Dead Stone Proposal or its answer is due.

## Impact

- `src/`, `npm/engine.ts`, `test-cases/` and `package-tests/`.
- Gameplay (#68) and the site (#69) switch from `checkPlacement` to `checkMove`.
