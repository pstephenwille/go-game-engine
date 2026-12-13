import {
  captures,
  checkMove,
  connectedStones,
  dueMove,
  gameEnd,
  score,
  stonesOnBoard,
} from "./wasm/go_game_engine.js";

export interface Point {
  column: number;
  row: number;
}

export interface Placement {
  type: "placement";
  point: Point;
}

export interface Pass {
  type: "pass";
}

export interface Resignation {
  type: "resignation";
}

export interface DeadStoneProposal {
  type: "dead-stone-proposal";
  /** Points of White Stones; each brings every Stone connected to it. */
  candidates: readonly Point[];
}

export interface Acceptance {
  type: "acceptance";
}

export interface Dispute {
  type: "dispute";
}

export type Move =
  | Placement
  | Pass
  | Resignation
  | DeadStoneProposal
  | Acceptance
  | Dispute;

/** Only what the engine reads, so a Game Record with more fields also fits. */
export interface GameRecord {
  boardSize: number;
  moves: readonly Move[];
}

export type Color = "black" | "white";

export interface Stone {
  color: Color;
  point: Point;
}

export type MoveProblem =
  | "point-off-board"
  | "point-occupied"
  | "self-capture"
  | "situational-superko"
  | "game-ended"
  | "dead-stone-proposal-due"
  | "answer-due"
  | "no-dead-stone-proposal-due"
  | "no-dead-stone-proposal"
  | "point-empty"
  | "own-stone";

export type DueMove = "dead-stone-proposal" | "answer";

export type GameEnd =
  | { reason: "passes" }
  | { reason: "acceptance" }
  | { reason: "resignation"; resignedColor: Color };

/** How many of the other Player's Stones each Color has captured. */
export interface Captures {
  black: number;
  white: number;
}

export interface ColorScore {
  stones: number;
  surroundedPoints: Point[];
  /** Includes Komi for White. */
  total: number;
}

export interface Score {
  black: ColorScore;
  white: ColorScore;
  komi: number;
  winner: Color;
  margin: number;
  /** Removed from the Board by an Acceptance. */
  deadStones: Point[];
}

export interface Engine {
  /** Checks a Move by the Player whose turn it is. */
  checkMove(gameRecord: GameRecord, move: Move): MoveProblem | undefined;
  /** Undefined when any Move may be made, or the Game has ended. */
  dueMove(gameRecord: GameRecord): DueMove | undefined;
  stonesOnBoard(gameRecord: GameRecord): Stone[];
  /** The Stone on the Point and every Stone connected to it, in no order. */
  connectedStones(gameRecord: GameRecord, point: Point): Stone[];
  gameEnd(gameRecord: GameRecord): GameEnd | undefined;
  /** Dead Stones are removed by agreement, not captured, so they don't count. */
  captures(gameRecord: GameRecord): Captures;
  /** Scores the Board as it stands, whether or not the Game has ended. */
  score(gameRecord: GameRecord): Score;
}

export const engine: Engine = {
  checkMove: (gameRecord, move) =>
    checkMove(gameRecord, move) as MoveProblem | undefined,
  dueMove: (gameRecord) => dueMove(gameRecord) as DueMove | undefined,
  stonesOnBoard: (gameRecord) => stonesOnBoard(gameRecord) as Stone[],
  connectedStones: (gameRecord, point) =>
    connectedStones(gameRecord, point) as Stone[],
  gameEnd: (gameRecord) => gameEnd(gameRecord) as GameEnd | undefined,
  captures: (gameRecord) => captures(gameRecord) as Captures,
  score: (gameRecord) => score(gameRecord) as Score,
};
