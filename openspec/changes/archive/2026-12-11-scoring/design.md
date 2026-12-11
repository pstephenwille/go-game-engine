# Design

## Context

The engine already works out the Board from the Moves, and groups connected Stones to find Captures.

## Goals / Non-Goals

**Goals:** everything the result screen shows, so that the site counts nothing itself.

**Non-Goals:** storing the score. ADR 0003 has it worked out from the Moves.

## Decisions

**Add one function, `score`.** It returns, for each Color, the number of Stones, the surrounded Points and the total, plus the Komi, the winner and the margin. The site needs the Points themselves to mark them on the Board.

**Score any Game Record, ended or not.** Whether to show the score is the caller's decision, through `gameEnd`.

**Find surrounded Points by spreading from each empty Point.** Connected empty Points that touch Stones of only one Color count toward it.

## Risks / Trade-offs

- [Dead Stones left on the Board count as alive] → decided in ADR 0001, and the site reminds Players before they pass.
