import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { BOT, HUMAN, applyAction, createGame, legalActions, other } from "../engine/game.ts";
import type { Action, GameState, Player } from "../engine/game.ts";
import { needsPause, playOn } from "./playOn.ts";
import type { Bot } from "./playOn.ts";

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

// A bot that swaps, or one that passes. Both play their first legal card.
const swapper = (state: GameState): Action => legalActions(state).find((a) => a.type !== "pass")!;
const passer = (state: GameState): Action => legalActions(state)[0];

function fresh(firstLeader: Player): GameState {
  let state = createGame();
  while (state.firstLeader !== firstLeader) state = createGame();
  return state;
}

function whatHappened(state: GameState): string {
  if (state.phase === "round-over" || state.phase === "match-over") return "round over";
  if (state.phase === "trick-done") return "trick finished";
  if (state.trick.length === 1) return `${state.trick[0].player} leads`;
  if (state.tricks.length > 0) return "trick cleared";
  const last = state.swaps.at(-1)!;
  return `${last.player} ${last.swap ? "swaps" : "passes"}`;
}

// What playOn does from `start`, each step with its time in milliseconds.
async function timeline(start: GameState, bestMove: Bot["bestMove"], prepare?: Bot["prepare"]): Promise<string[]> {
  const began = Date.now();
  const log: string[] = [];
  const note = (what: string) => log.push(`${Date.now() - began} ${what}`);
  const done = (async () => {
    for await (const state of playOn(start, { bestMove, prepare })) note(whatHappened(state));
    note("yours");
  })();
  await Promise.all([done, vi.runAllTimersAsync()]);
  return log;
}

describe("the pause", () => {
  test("holds after the deal, before you decide", async () => {
    expect(await timeline(fresh(BOT), passer)).toEqual(["1000 yours"]);
  });

  test("holds after the deal and again after the bot swaps", async () => {
    expect(await timeline(fresh(HUMAN), swapper)).toEqual(["1000 bot swaps", "2000 yours"]);
  });

  test("doesn't hold after a pass", async () => {
    expect(await timeline(fresh(HUMAN), passer)).toEqual(["1000 bot passes", "1000 yours"]);
    const youPassed = applyAction(fresh(BOT), { type: "pass" });
    expect(await timeline(youPassed, passer)).toEqual(["0 bot passes", "0 bot leads", "0 yours"]);
  });

  test("holds after your swap, and before the bot leads if it swaps too", async () => {
    const deal = fresh(BOT);
    const youSwapped = applyAction(deal, swapper(deal));
    expect(await timeline(youSwapped, swapper)).toEqual(["1000 bot swaps", "2000 bot leads", "2000 yours"]);
    expect(await timeline(youSwapped, passer)).toEqual(["1000 bot passes", "1000 bot leads", "1000 yours"]);
  });

  test("holds after your swap when you're the one to lead", async () => {
    const botPassed = applyAction(fresh(HUMAN), { type: "pass" });
    const youSwapped = applyAction(botPassed, swapper(botPassed));
    expect(await timeline(youSwapped, passer)).toEqual(["1000 yours"]);
  });

  test("holds on each finished trick, but not on a card that's led", async () => {
    let state = applyAction(applyAction(fresh(HUMAN), { type: "pass" }), { type: "pass" });
    state = applyAction(state, passer(state));
    const log = await timeline(state, passer);
    expect(log.slice(0, 2)).toEqual(["0 trick finished", "1000 trick cleared"]);
    expect(log.slice(2)).toEqual(expect.arrayContaining(["1000 yours"]));
  });
});

test("a whole round plays through to its result", async () => {
  let state = fresh(BOT);
  let seconds = 0;
  for (let step = 0; state.phase !== "round-over" && step < 50; step++) {
    const began = Date.now();
    const run = (async () => {
      for await (const following of playOn(state, { bestMove: swapper })) state = following;
    })();
    await Promise.all([run, vi.runAllTimersAsync()]);
    seconds += (Date.now() - began) / 1000;
    if (state.toAct === HUMAN) state = applyAction(state, swapper(state));
  }
  expect(state.phase).toBe("round-over");
  expect(state.tricks).toHaveLength(5);
  expect(seconds).toBe(8); // the deal, two swaps and five tricks
});

test("waits for a bot that takes its time", async () => {
  const slow = async (state: GameState): Promise<Action> => {
    await new Promise((resolve) => setTimeout(resolve, 700));
    return passer(state);
  };
  expect(await timeline(fresh(HUMAN), slow)).toEqual(["1700 bot passes", "1700 yours"]);
});

test("gives the bot a head start at every hold", async () => {
  const seen: GameState[] = [];
  const holds = await timeline(fresh(HUMAN), swapper, (state) => seen.push(state));
  expect(holds).toEqual(["1000 bot swaps", "2000 yours"]);
  expect(seen.map((state) => state.swaps.length)).toEqual([0, 1]);
  expect(seen.every(needsPause)).toBe(true);
});

test("an illegal move from the bot stops the game with an error", async () => {
  const cheat = (state: GameState): Action => ({ type: "play", card: state.hands[other(BOT)][0] });
  const run = timeline(fresh(HUMAN), cheat);
  await expect(run).rejects.toThrow("illegal move");
});
