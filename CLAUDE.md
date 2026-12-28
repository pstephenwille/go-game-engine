# go-game-engine

Checks the rules of Go for the Gameplay context. One Rust crate, built to WebAssembly and published as `@pstephenwille/go-game-engine`, so the browser and the server run the same rules.

## Setup

- Once per clone: `claude plugin install core@go-game-org-ai --scope project`
- `pnpm install`. GitHub Packages needs a classic token with `read:packages` in `~/.npmrc`.
- Rust (`rustup`), wasm-pack and, once, `pnpm exec playwright install chromium --only-shell`.

## Commands

- Lint: `pnpm check`
- Test: `pnpm test` runs the Rust tests, then tests the packed package in Node and Chromium. `cargo test` alone is quicker while working on a rule.
- Mutation check: before pushing a change to `src/`, run `pnpm test:mutations`. Install `cargo-mutants` once with `../go-game-org-ai/scripts/install-cargo-mutants.sh ~/.local/bin`. CI runs it too, and blocks the merge if the tests miss a deliberate break in a line you changed. Add a test, or an exception with its reason to `mutation-testing.json` if the break makes no difference (go-game-org-ai ADR 0004). `pnpm test:mutations:all` tries all of `src/`, which takes minutes, and lists everything the tests miss.
- Unfinished work: a skipped test, or a function marked `Unfinished: <url>`, may merge only with the full URL of an open issue in a block comment directly above it.
- Merging: GitHub refuses to merge or push to `main` until `check` and `changed-mutants` have passed on that commit. Upgrades record them as statuses, because GitHub doesn't count the checks they start (go-game-org-ai ADR 0002).
- Mutation score: `mutation-score.yml` measures all of `src/` after each Publish run and puts the score on the `mutation-score` branch (go-game-org-ai ADR 0005). Its log lists what the tests miss. Nothing waits for it. Never edit or delete that branch.

## Domain

Terms, decisions and contracts come from `@pstephenwille/go-game-domain`. For a term, use the `domain` MCP server; read decisions in `node_modules/@pstephenwille/go-game-domain/docs/adr/`.

## Boundaries

- Placement cases go in `test-cases/`, which the Rust and package tests share.
- `npm/` holds the loaders and public types. Changing what they export changes a contract: raise the `version` in `package.json`, since a merge to `main` publishes only new versions.
- Rules only: no network, storage or clock.
- A domain change goes through a pull request to `go-game-domain`. Publishing it starts the upgrade here: `upgrade-shared-packages.yml` merges it if the checks pass, and opens an issue if they don't.
