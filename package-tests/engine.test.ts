import gameplayProblem from "@pstephenwille/go-game-domain/contracts/gameplay/schemas/gameplay-problem.schema.json";
import {
  type GameRecord,
  loadEngine,
  type Move,
  type Stone,
} from "@pstephenwille/go-game-engine";
import { describe, expect, test } from "vitest";
import boards from "../test-cases/boards.json";
import captureCounts from "../test-cases/captures.json";
import colorsToMove from "../test-cases/colors-to-move.json";
import connectedStones from "../test-cases/connected-stones.json";
import corruptGameRecords from "../test-cases/corrupt-game-records.json";
import dueMoves from "../test-cases/due-moves.json";
import gameEnds from "../test-cases/game-ends.json";
import moveChecks from "../test-cases/move-checks.json";
import placements from "../test-cases/placements.json";
import scores from "../test-cases/scores.json";

const domainFixtures = import.meta.glob<GameRecord>(
  "../node_modules/@pstephenwille/go-game-domain/fixtures/game-record/*.json",
  { eager: true, import: "default" },
);
const engine = await loadEngine();

describe("a Placement", () => {
  test.each(placements)("$name: $problem", ({ gameRecord, point, problem }) => {
    const placement: Move = { type: "placement", point };
    expect(engine.checkMove(gameRecord as GameRecord, placement) ?? null).toBe(
      problem,
    );
  });
});

describe("any Move", () => {
  test.each(moveChecks)("$name: $problem", ({ gameRecord, move, problem }) => {
    expect(
      engine.checkMove(gameRecord as GameRecord, move as Move) ?? null,
    ).toBe(problem);
  });
});

describe("whose Turn it is", () => {
  test.each(colorsToMove)(
    "$name: $colorToMove",
    ({ gameRecord, colorToMove }) => {
      expect(engine.colorToMove(gameRecord as GameRecord)).toBe(colorToMove);
    },
  );
});

describe("the Move that is due", () => {
  test.each(dueMoves)("$name: $dueMove", ({ gameRecord, dueMove }) => {
    expect(engine.dueMove(gameRecord as GameRecord) ?? null).toBe(dueMove);
  });
});

describe("the Stones connected to a Point", () => {
  test.each(connectedStones)("$name", ({ gameRecord, point, stones }) => {
    expect(
      engine.connectedStones(gameRecord as GameRecord, point),
    ).toHaveLength(stones.length);
    expect(engine.connectedStones(gameRecord as GameRecord, point)).toEqual(
      expect.arrayContaining(stones as Stone[]),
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

describe("the Stones each Color has captured", () => {
  test.each(captureCounts)("$name", ({ gameRecord, captures }) => {
    expect(engine.captures(gameRecord as GameRecord)).toEqual(captures);
  });
});

describe("the score", () => {
  test.each(scores)("$name", ({ gameRecord, score }) => {
    expect(engine.score(gameRecord as GameRecord)).toEqual(score);
  });
});

describe("a corrupt Game Record is an error", () => {
  test.each(corruptGameRecords)("$name", ({ gameRecord, error }) => {
    const checkNextPass = () =>
      engine.checkMove(gameRecord as GameRecord, { type: "pass" });
    expect(checkNextPass).toThrow(error);
  });
});

test("every problem code is one the contract defines", () => {
  const reportedCodes = moveChecks
    .map(({ gameRecord, move }) =>
      engine.checkMove(gameRecord as GameRecord, move as Move),
    )
    .concat(
      placements.map(({ gameRecord, point }) =>
        engine.checkMove(gameRecord as GameRecord, {
          type: "placement",
          point,
        }),
      ),
    )
    .filter((code) => code !== undefined);
  expect(new Set(reportedCodes).size).toBe(12);
  expect(gameplayProblem.properties.code.enum).toEqual(
    expect.arrayContaining(reportedCodes),
  );
});

test("there are domain fixtures to replay", () => {
  expect(Object.keys(domainFixtures)).not.toHaveLength(0);
});

test.each(Object.entries(domainFixtures))(
  "every Move in %s is legal",
  (_, gameRecord) => {
    gameRecord.moves.forEach((nextMove, index) => {
      const recordSoFar = {
        ...gameRecord,
        moves: gameRecord.moves.slice(0, index),
      };
      expect(engine.checkMove(recordSoFar, nextMove)).toBeUndefined();
    });
  },
);
