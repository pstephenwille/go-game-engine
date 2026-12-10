import { type Engine, engine } from "./engine.js";
import initialize from "./wasm/go_game_engine.js";

export type * from "./engine.js";

export async function loadEngine(): Promise<Engine> {
  await initialize();
  return engine;
}
