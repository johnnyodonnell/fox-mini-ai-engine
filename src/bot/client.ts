// The Hard bot for the app. The work happens in a thread of its own (worker.ts), which
// starts the first time it's asked for something. On the dev server it starts with the page
// and loads all of the bot's files, so you can stop the server and still play against Hard.

import type { Action, GameState } from "../engine/game.ts";
import type { Reply, Request } from "./worker.ts";

interface Waiting {
  resolve: (action: Action | undefined) => void;
  reject: (error: Error) => void;
}

let worker: Worker | null = null;
const waiting = new Map<number, Waiting>();
let count = 0;

function start(): Worker {
  const started = new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });
  started.onmessage = ({ data: { id, action, error } }: MessageEvent<Reply>) => {
    const asked = waiting.get(id);
    waiting.delete(id);
    if (error === undefined) asked?.resolve(action);
    else asked?.reject(new Error(error));
  };
  // The worker itself couldn't be loaded, or it crashed. The next request starts another.
  started.onerror = () => {
    started.terminate();
    worker = null;
    for (const { reject } of waiting.values()) reject(new Error("The bot's worker failed"));
    waiting.clear();
  };
  return started;
}

function request(ask: Request["ask"], state: GameState): Promise<Action | undefined> {
  worker ??= start();
  const id = count++;
  worker.postMessage({ id, ask, state } satisfies Request);
  return new Promise((resolve, reject) => waiting.set(id, { resolve, reject }));
}

export async function bestMove(state: GameState): Promise<Action> {
  return (await request("bestMove", state))!;
}

// Gives the bot a head start. If that fails, bestMove tries again and reports it.
export function prepare(state: GameState): void {
  request("prepare", state).catch(() => {});
}

if (import.meta.env.DEV) worker = start();
