# Design

## Context

`Board::replay` walks every Move, so it can see each earlier state. ADR 0003 requires them to be worked out this way, never stored.

## Goals / Non-Goals

**Goals:** one replay that judges recorded and new Placements alike.

**Non-Goals:** speed. A 9×9 Game has too few Moves for comparing Boards to matter.

## Decisions

**Remember each Board with the Player whose turn is next.** The rule compares both, and a Pass, when it comes, changes only the turn.

**Compare Boards regardless of Stone order.** The Board lists Stones oldest first, so the same state can be listed in different orders.

## Risks / Trade-offs

- [A deployed service could use a code the contract lacks] → release in order: domain, engine, Gameplay, site.
