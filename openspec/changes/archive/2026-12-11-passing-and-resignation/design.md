# Design

## Context

`Replay` walks every Move and remembers each Board with whose turn is next. `Move` has one kind, `placement`.

## Goals / Non-Goals

**Goals:** Game End worked out from the Moves alone (ADR 0003).

**Non-Goals:** who won by Passes, which needs scoring (go-game-domain#19).

## Decisions

**Add one function, `gameEnd`.** It returns nothing while the Game goes on, `{ reason: "passes" }`, or `{ reason: "resignation", resignedColor }`.

**Let the caller refuse a Pass or a Resignation.** The only thing that can make either illegal is Game End, so a caller needs only `gameEnd`.

**Let White end the Game only when Black has just passed.** White passes last under ADR 0001, so a Black Pass that follows a White Pass gives White another turn.

## Risks / Trade-offs

- [The deployed site's older engine cannot read a Pass] → no Player can send one until the new site is live.
