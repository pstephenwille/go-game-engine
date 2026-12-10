# Design

## Context

`Board::replay` already walks the Game Record and keeps occupied Points. ADR 0003 requires the Board to be worked out this way, never stored.

## Goals / Non-Goals

**Goals:** one replay that serves both the legality check and the drawn Board.

**Non-Goals:** speed. A 9×9 Game has too few Moves for replaying them to matter.

## Decisions

**Take a Move's Color from its position in the record, not its `color` field.** Black moves first and the turns alternate, and a Pass will be a Move too. Reading the field would add a new way for a record to be corrupt, with nothing gained.

**Try the Placement on a copy of the Board.** Place the Stone, remove what it captures, then check its own Liberties. The check and the replay share this, so they cannot disagree.

**Add one function, `stonesOnBoard`.** It returns a list of Stones instead of a grid, so callers need not know the Board's layout.

## Risks / Trade-offs

- [A deployed service could use a code the contract lacks] → release in order: domain, engine, Gameplay, site.
- [Test Games that contain a Self-Capture stop loading] → accepted; there are no real Games yet.
