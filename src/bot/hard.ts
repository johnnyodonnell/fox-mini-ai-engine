// The Hard bot. The solver (solver/, in Rust) has worked out nearly perfect play for the
// swaps and trick 1, which is in tables/. After trick 1 it solves the rest of the round.
//
// This file turns a game into the solver's terms, and picks each move with the chances
// that the solver gives it. It runs in a web worker (worker.ts), and in Node for the tests.

import { BOT, SUITS, legalActions } from "../engine/game.ts";
import type { Action, Card, GameState } from "../engine/game.ts";

export interface HardBot {
  bestMove: (state: GameState) => Promise<Action>;
  // The bot's legal actions, and how often it takes each one here.
  chances: (state: GameState) => Promise<{ action: Action; chance: number }[]>;
  // Loads the round's table, and solves the rest of the round once trick 1 is over. After
  // that, bestMove is quick.
  prepare: (state: GameState) => Promise<void>;
}

// What solver/src/wasm.rs exports.
interface Solver {
  memory: WebAssembly.Memory;
  input: (size: number) => number;
  open: () => void;
  prepare: () => void;
  chances: (hand: number) => number;
}

const PASS = 15;

// `solverUrl` is the address of solver.wasm, and `tableUrl` gives the address of a table by
// its name. That is the rank of the card that was turned up, from 0 for a 10 to 4 for an
// ace, and the bot's seat: 0 if it leads, or 1 if it deals. `load` gets a file by its address.
export function createHardBot(
  solverUrl: string,
  tableUrl: (name: string) => string | Promise<string>,
  load: (url: string) => Promise<Response> = fetch,
): HardBot {
  let solver: Solver | null = null;
  let table = "";
  // One thing at a time: the solver holds one table and one round.
  let last: Promise<unknown> = Promise.resolve();
  function inTurn<T>(work: () => Promise<T>): Promise<T> {
    const result = last.then(work);
    last = result.catch(() => {});
    return result;
  }

  async function get(url: string): Promise<Response> {
    const response = await load(url);
    if (!response.ok) throw new Error(`Couldn't load ${url}: ${response.status}`);
    return response;
  }

  function send(solver: Solver, bytes: ArrayLike<number>): void {
    const at = solver.input(bytes.length);
    new Uint8Array(solver.memory.buffer, at, bytes.length).set(bytes);
  }

  // The solver with the round's table open and the round so far as its input.
  async function ready(state: GameState): Promise<Solver> {
    if (!solver) {
      const { instance } = await WebAssembly.instantiate(await (await get(solverUrl)).arrayBuffer());
      solver = instance.exports as unknown as Solver;
      table = "";
    }
    const name = `${turnedUp(state).rank - 10}-${state.firstLeader === BOT ? 0 : 1}`;
    if (table !== name) {
      send(solver, await unpack(await get(await tableUrl(name))));
      solver.open();
      table = name;
    }
    send(solver, history(state));
    return solver;
  }

  // Asks the solver for something. An error can leave it in any state, so the next call
  // after one gets a new solver.
  function ask<T>(state: GameState, question: (solver: Solver) => T): Promise<T> {
    return inTurn(async () => {
      try {
        return question(await ready(state));
      } catch (error) {
        solver = null;
        throw error;
      }
    });
  }

  async function chances(state: GameState): Promise<{ action: Action; chance: number }[]> {
    const actions = legalActions(state);
    if (actions.length === 1) return [{ action: actions[0], chance: 1 }];
    const number = numbering(state);
    const hand = state.hands[BOT].reduce((set, card) => set | (1 << number(card)), 0);
    return ask(state, (solver) => {
      const at = solver.chances(hand);
      const all = new Float32Array(solver.memory.buffer, at, 16);
      return actions.map((action) => ({ action, chance: all[action.type === "pass" ? PASS : number(action.card)] }));
    });
  }

  return {
    chances,
    prepare: (state) => ask(state, (solver) => solver.prepare()),
    bestMove: async (state) => {
      const options = await chances(state);
      let left = Math.random() * options.reduce((sum, { chance }) => sum + chance, 0);
      const picked = options.find(({ chance }) => (left -= chance) < 0);
      if (!picked) throw new Error("The solver found no move");
      return picked.action;
    },
  };
}

// The tables are packed with gzip.
async function unpack({ body }: Response): Promise<Uint8Array> {
  const unpacked = body!.pipeThrough(new DecompressionStream("gzip"));
  return new Uint8Array(await new Response(unpacked).arrayBuffer());
}

// The card that was face up before anyone swapped.
function turnedUp({ swaps, faceUp }: GameState): Card {
  return swaps.find(({ swap }) => swap)?.swap?.took ?? faceUp;
}

// Every card played this round, in order.
function played({ phase, tricks, trick }: GameState): Card[] {
  const current = phase === "trick-done" ? [] : trick; // a finished trick is in `tricks` already
  return [...tricks.flatMap(({ plays }) => plays), ...current].map(({ card }) => card);
}

// The solver's number for each card: 5 for each suit before its own, and 0 to 4 for its
// rank. Suit 0 is the suit of the card that was turned up. The other two come in the order
// in which they were first seen, because the solver treats them alike until then.
function numbering(state: GameState): (card: Card) => number {
  const swapped = state.swaps.flatMap(({ swap }) => (swap ? [swap.gave] : []));
  const seen = [turnedUp(state), ...swapped, ...played(state)].map(({ suit }) => suit);
  const suits = [...new Set([...seen, ...SUITS])];
  return ({ suit, rank }) => 5 * suits.indexOf(suit) + rank - 10;
}

// What both players have done this round: the card that each put down in the swap, or a
// pass, and then every card played.
function history(state: GameState): number[] {
  const number = numbering(state);
  return [...state.swaps.map(({ swap }) => (swap ? number(swap.gave) : PASS)), ...played(state).map(number)];
}
