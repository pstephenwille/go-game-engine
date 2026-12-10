# go-game-engine

Checks the rules of Go for the Gameplay context. It will be one Rust crate, built to WebAssembly so the browser and the server run the same rules.

## Setup

- Once per clone: `claude plugin install core@go-game-org-ai --scope project`
- `pnpm install`. GitHub Packages needs a classic token with `read:packages` in `~/.npmrc`.

## Domain

Terms, decisions and contracts come from `@pstephenwille/go-game-domain`. For a term, use the `domain` MCP server; read decisions in `node_modules/@pstephenwille/go-game-domain/docs/adr/`.

## Boundaries

- Rules only: no network, storage or clock.
- A domain change goes through a pull request to `go-game-domain`, then a version upgrade here.
