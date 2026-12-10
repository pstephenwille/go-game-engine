# Tasks

## 1. Engine

- [x] 1.1 Scaffold the Rust crate with pinned versions, rustfmt and Clippy; verify all pass
- [x] 1.2 Check a Placement against a replayed Game Record; verify a Rust test per scenario, except those about problem codes and other runtimes
- [x] 1.3 Run the domain package's fixtures in Rust; verify each of their Placements is legal

## 2. Package

- [x] 2.1 Build with wasm-pack and add the Node and browser loaders, their types, Biome and TypeScript; verify check and typecheck pass
- [x] 2.2 Run one test suite against the packed package in Node and Chromium; verify the scenarios under "Use the contract's problem codes", "Refuse a corrupt Game Record" and "Give the same answer everywhere" pass in both

## 3. Release

- [ ] 3.1 Run every check in CI, add the publish workflow, and update CLAUDE.md with the commands; verify CI passes
- [ ] 3.2 Merge, which publishes 0.1.0; verify a project outside this repo installs it and checks a Placement

## Workflow follow-up

- Link this change from go-game-engine issue #1, and close the issue after 3.2.
- Archive the change.
