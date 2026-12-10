import { readFile } from "node:fs/promises";
import { type Engine, engine } from "./engine.js";
import initialize from "./wasm/go_game_engine.js";

export type * from "./engine.js";

const COMPILED_ENGINE = new URL(
  "./wasm/go_game_engine_bg.wasm",
  import.meta.url,
);

export async function loadEngine(): Promise<Engine> {
  await initialize({ module_or_path: await readFile(COMPILED_ENGINE) });
  return engine;
}
