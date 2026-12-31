import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { BOT, DECK, HUMAN, SUITS, applyAction, collectTrick, createGame } from "../engine/game.ts";
import type { Action, Card, GameState, Player, Rank, Suit } from "../engine/game.ts";
import { bestMove as randomMove } from "../engine/random.ts";
import { seeded } from "../engine/seeded.ts";
import { createHardBot } from "./hard.ts";
import solver from "./solver.wasm?url&inline";

// The bot's files as data: addresses, which Node can fetch too.
const tables = import.meta.glob<string>("./tables/*.bin", { query: "?url&inline", import: "default" });
const bot = createHardBot(solver, (name) => tables[`./tables/${name}.bin`]());

beforeEach(() => {
  vi.spyOn(Math, "random").mockImplementation(seeded(1));
});
afterEach(() => {
  vi.restoreAllMocks();
});

function deal(rank: Rank, firstLeader: Player): GameState {
  let state = createGame();
  while (state.faceUp.rank !== rank || state.firstLeader !== firstLeader) state = createGame();
  return state;
}

// Every state in which the bot is to act, in a round against random moves.
async function round(state: GameState): Promise<GameState[]> {
  const decisions: GameState[] = [];
  while (state.phase !== "round-over") {
    if (state.phase === "trick-done") {
      state = collectTrick(state);
      continue;
    }
    if (state.toAct === BOT) decisions.push(state);
    const move = state.toAct === BOT ? await bot.bestMove(state) : randomMove(state);
    const next = applyAction(state, move);
    if (next === state) throw new Error(`An illegal move: ${JSON.stringify({ move, state })}`);
    state = next;
  }
  return decisions;
}

// The same thing with every suit in it replaced by another one.
function recolor<T>(thing: T, to: Record<Suit, Suit>): T {
  return JSON.parse(JSON.stringify(thing), (_, value) => {
    const card = value as Card | null;
    return card?.id ? DECK.find(({ suit, rank }) => suit === to[card.suit] && rank === card.rank) : value;
  });
}

const name = (action: Action): string => (action.type === "pass" ? "pass" : action.card.id);

describe.each([10, 11, 12, 13, 14] as const)("with a card of rank %i turned up", (rank) => {
  test.each([BOT, HUMAN] as const)(
    "plays a round by the rules when the %s leads",
    async (firstLeader) => {
      const decisions = await round(deal(rank, firstLeader));
      expect(decisions).toHaveLength(6); // a swap and five cards
      for (const state of decisions) {
        const options = await bot.chances(state);
        const total = options.reduce((sum, { chance }) => sum + chance, 0);
        expect(total).toBeCloseTo(1, 4);
      }
    },
    60_000,
  );
});

test("plays the same whatever the suits are", async () => {
  const decisions = await round(deal(12, HUMAN));
  const all = SUITS.flatMap((h) => SUITS.flatMap((s) => SUITS.map((d) => ({ h, s, d }))));
  for (const to of all.filter((suits) => new Set(Object.values(suits)).size === 3)) {
    for (const state of decisions) {
      const options = await bot.chances(state);
      const expected = new Map(options.map(({ action, chance }) => [name(recolor(action, to)), chance]));
      for (const { action, chance } of await bot.chances(recolor(state, to))) {
        // The table rounds to 64ths, and not always the same way.
        expect(Math.abs(chance - expected.get(name(action))!)).toBeLessThan(0.02);
      }
    }
  }
}, 60_000);

test("doesn't look at your hand", async () => {
  for (const state of await round(deal(12, BOT))) {
    const hidden = { ...state, hands: { ...state.hands, human: [] } };
    expect(await bot.chances(hidden)).toEqual(await bot.chances(state));
  }
}, 60_000);
