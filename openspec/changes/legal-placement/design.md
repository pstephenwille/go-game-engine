# Design

## Context

See proposal.md for motivation. ADR 0003 in `go-game-domain` makes the Game Record the source of truth and requires identical results in the browser and the backend. ADR 0004 chooses Rust compiled to WebAssembly and makes the engine's interface a versioned contract.

## Goals / Non-Goals

**Goals:**

- An interface that later rules extend without breaking callers.
- Callers need not know that the engine is WebAssembly, beyond waiting for it to load.

**Non-Goals:**

- Captures, Suicide, Situational Superko, Pass, Resignation and scoring.
- Whose turn it is and whether a move number is current. Gameplay checks those.
- Speed and cold-start measurements, which belong in slice 6.

## Decisions

### The interface

```ts
const engine = await loadEngine();
engine.checkPlacement(gameRecord, point);
// undefined when legal, otherwise "point-off-board" or "point-occupied"
```

The engine replays the Game Record, which is all that later rules such as Situational Superko need. The color to move also follows from the record, so adding those rules adds problem codes but no parameters. The codes are the ones in the domain package's `gameplay-problem` schema, so Gameplay can return them unchanged.

Alternative rejected: passing the occupied Points. It is simpler today, but Situational Superko needs the whole record, which would break the interface.

### A corrupt Game Record is an error, not an illegal Placement

If the recorded moves break the engine's rules, or contain something it can't read, `checkPlacement` throws. Reporting the new Placement as illegal would blame the Player for bad stored data.

### One WebAssembly file, two loaders

wasm-pack builds with its `web` target. The package adds a small loader for Node, which reads the file from disk, and one for browsers, which fetches it. The package's `exports` picks the right one, so both run the same compiled file.

Alternatives rejected: wasm-pack's separate `nodejs` and `bundler` builds, which produce two compiled files; and embedding the file in JavaScript, which makes it larger and prevents the browser from compiling it as it downloads.

### The same tests run in Rust, Node and Chromium

Rust tests and one TypeScript suite read the fixtures from the installed domain package. The TypeScript suite runs against the packed npm package, in Node and in headless Chromium. ADR 0003 asks for both, and a browser test now is cheaper than finding a loading problem in slice 7.

A fixture passes when each of its Placements is legal at the moment it was made. Illegal cases are tested here, because the domain package has no illegal fixtures.

### Publishing

A merge to `main` publishes when the version in `package.json` is new, as `go-game-domain` does. That version is the only one; the crate itself is never published to crates.io.

### Static analysis

rustfmt and Clippy with warnings as errors for Rust; Biome and TypeScript for the rest. The Rust and wasm-pack versions are pinned.

## Risks / Trade-offs

- [A bundler may not carry the WebAssembly file into a Lambda] → Slice 6 installs the package beside the bundled code instead of bundling it.
- [Vite's development server may need a setting to find the file] → Slice 7 handles it. The Chromium test here shows whether it does.
- [Nothing detects a breaking change to the engine's interface] → It has no consumers yet. Add a check once it does.
- [Replaying the whole record for each check repeats work] → A 9×9 game is short. Slice 6 measures it.
