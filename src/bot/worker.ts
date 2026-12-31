// The Hard bot's thread, so that the page stays quick while it solves. client.ts is the
// other side.

import type { Action, GameState } from "../engine/game.ts";
import { createHardBot } from "./hard.ts";
import solverUrl from "./solver.wasm?url";

export interface Request {
  id: number;
  ask: "bestMove" | "prepare";
  state: GameState;
}

export interface Reply {
  id: number;
  action?: Action;
  error?: string;
}

const tables = import.meta.glob<string>("./tables/*.bin", { query: "?url", import: "default", eager: true });
const bot = createHardBot(solverUrl, (name) => tables[`./tables/${name}.bin`]);

const reply = (message: Reply) => self.postMessage(message);

self.onmessage = async ({ data: { id, ask, state } }: MessageEvent<Request>) => {
  try {
    if (ask === "prepare") {
      await bot.prepare(state);
      reply({ id });
    } else {
      reply({ id, action: await bot.bestMove(state) });
    }
  } catch (error) {
    reply({ id, error: String(error) });
  }
};
