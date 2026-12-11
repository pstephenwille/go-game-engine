import gameplayProblem from "@pstephenwille/go-game-domain/contracts/gameplay/schemas/gameplay-problem.schema.json";
import { type GameRecord, loadEngine } from "@pstephenwille/go-game-engine";
import { describe, expect, test } from "vitest";
import boards from "../test-cases/boards.json";
import corruptGameRecords from "../test-cases/corrupt-game-records.json";
import gameEnds from "../test-cases/game-ends.json";
import placements from "../test-cases/placements.json";
import scores from "../test-cases/scores.json";

const domainFixtures = import.meta.glob<GameRecord>(
  "../node_modules/@pstephenwille/go-game-domain/fixtures/game-record/*.json",
  { eager: true, import: "default" },
);
const engine = await loadEngine();

describe("a Placement", () => {
  test.each(placements)("$name: $problem", ({ gameRecord, point, problem }) => {
    expect(engine.checkPlacement(gameRecord as GameRecord, point) ?? null).toBe(
      problem,
    );
  });
});

describe("the Stones on the Board", () => {
  test.each(boards)("$name", ({ gameRecord, stones }) => {
    expect(engine.stonesOnBoard(gameRecord as GameRecord)).toEqual(stones);
  });
});

describe("the end of a Game", () => {
  test.each(gameEnds)("$name", ({ gameRecord, gameEnd }) => {
    expect(engine.gameEnd(gameRecord as GameRecord) ?? null).toEqual(gameEnd);
  });
});

describe("the score", () => {
  test.each(scores)("$name", ({ gameRecord, score }) => {
    expect(engine.score(gameRecord as GameRecord)).toEqual(score);
  });
});

describe("a corrupt Game Record is an error", () => {
  test.each(corruptGameRecords)("$name", ({ gameRecord, error }) => {
    const checkNextPlacement = () =>
      engine.checkPlacement(gameRecord as GameRecord, { column: 1, row: 1 });
    expect(checkNextPlacement).toThrow(error);
  });
});

test("every problem code is one the contract defines", () => {
  const reportedCodes = placements
    .map(({ gameRecord, point }) =>
      engine.checkPlacement(gameRecord as GameRecord, point),
    )
    .filter((code) => code !== undefined);
  expect(new Set(reportedCodes).size).toBe(5);
  expect(gameplayProblem.properties.code.enum).toEqual(
    expect.arrayContaining(reportedCodes),
  );
});

test("there are domain fixtures to replay", () => {
  expect(Object.keys(domainFixtures)).not.toHaveLength(0);
});

test.each(Object.entries(domainFixtures))(
  "every Placement in %s is legal",
  (_, gameRecord) => {
    gameRecord.moves.forEach((nextMove, index) => {
      if (nextMove.type !== "placement") return;
      const recordSoFar = {
        ...gameRecord,
        moves: gameRecord.moves.slice(0, index),
      };
      expect(
        engine.checkPlacement(recordSoFar, nextMove.point),
      ).toBeUndefined();
    });
  },
);
