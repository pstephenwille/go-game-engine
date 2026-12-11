import {
  checkPlacement,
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

export type Move = Placement | Pass | Resignation;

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

export type PlacementProblem =
  | "point-off-board"
  | "point-occupied"
  | "self-capture"
  | "situational-superko"
  | "game-ended";

export type GameEnd =
  | { reason: "passes" }
  | { reason: "resignation"; resignedColor: Color };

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
}

export interface Engine {
  checkPlacement(
    gameRecord: GameRecord,
    point: Point,
  ): PlacementProblem | undefined;
  stonesOnBoard(gameRecord: GameRecord): Stone[];
  gameEnd(gameRecord: GameRecord): GameEnd | undefined;
  /** Scores the Board as it stands, whether or not the Game has ended. */
  score(gameRecord: GameRecord): Score;
}

export const engine: Engine = {
  checkPlacement: (gameRecord, point) =>
    checkPlacement(gameRecord, point) as PlacementProblem | undefined,
  stonesOnBoard: (gameRecord) => stonesOnBoard(gameRecord) as Stone[],
  gameEnd: (gameRecord) => gameEnd(gameRecord) as GameEnd | undefined,
  score: (gameRecord) => score(gameRecord) as Score,
};
