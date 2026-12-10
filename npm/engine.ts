import { checkPlacement } from "./wasm/go_game_engine.js";

export interface Point {
  column: number;
  row: number;
}

export interface Placement {
  type: "placement";
  point: Point;
}

/** Only what the engine reads, so a Game Record with more fields also fits. */
export interface GameRecord {
  boardSize: number;
  moves: readonly Placement[];
}

export type PlacementProblem = "point-off-board" | "point-occupied";

export interface Engine {
  checkPlacement(
    gameRecord: GameRecord,
    point: Point,
  ): PlacementProblem | undefined;
}

export const engine: Engine = {
  checkPlacement: (gameRecord, point) =>
    checkPlacement(gameRecord, point) as PlacementProblem | undefined,
};
