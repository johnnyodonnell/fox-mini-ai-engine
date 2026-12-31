import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { POINTS, applyAction, collectTrick, createGame, matchWinner, nextRound, other } from "./game.ts";
import type { GameState } from "./game.ts";
import { bestMove } from "./random.ts";

// Seeded, so a failure can be repeated (mulberry32).
function seeded(seed: number): () => number {
  let a = seed;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

beforeEach(() => {
  vi.spyOn(Math, "random").mockImplementation(seeded(1));
});
afterEach(() => {
  vi.restoreAllMocks();
});

// Much faster than expect(), for checks after every single move.
function check(ok: boolean, what: string, state: GameState): void {
  if (!ok) throw new Error(`${what}: ${JSON.stringify(state)}`);
}

// Every card in play this round: in a hand, face up, or played.
function cardsInRound(s: GameState): string[] {
  const played = s.tricks.flatMap((t) => t.plays);
  const onTable = s.phase === "trick-done" ? [] : s.trick; // a finished trick is in `tricks` already
  return [...s.hands.human, ...s.hands.bot, s.faceUp, ...[...played, ...onTable].map((p) => p.card)].map((c) => c.id);
}

function step(state: GameState): GameState {
  if (state.phase === "round-over") return nextRound(state);
  if (state.phase === "trick-done") return collectTrick(state);
  return applyAction(state, bestMove(state));
}

function checkRound(before: GameState, state: GameState): void {
  const { tricksWon, result, score, hands } = state;
  check(tricksWon.human + tricksWon.bot === 5, "five tricks", state);
  check(hands.human.length + hands.bot.length === 0, "every card played", state);
  for (const player of ["human", "bot"] as const) {
    const points = POINTS[tricksWon[player]];
    check(result!.points[player] === points, "points for the tricks taken", state);
    check(score[player] === before.score[player] + points, "points added to the score", state);
    check((points === 6) === (result!.winner === player), "only the winner gets 6", state);
  }
  const reached = Math.max(score.human, score.bot) >= 21;
  check(state.phase === (reached ? "match-over" : "round-over"), "over at 21", state);
}

function checkMatch(state: GameState): void {
  const winner = matchWinner(state)!;
  const lead = state.score[winner] - state.score[other(winner)];
  check(state.score[winner] >= 21, "the winner has 21", state);
  check(lead > 0 || (lead === 0 && state.result!.winner === winner), "the right winner", state);
}

describe("the random bot in both seats", () => {
  test("5,000 matches keep to the rules and last 4 to 7 rounds", () => {
    const lengths = new Set<number>();
    for (let match = 0; match < 5000; match++) {
      let state = createGame();
      while (state.phase !== "match-over") {
        const before = state;
        state = step(state);
        check(state !== before, "a legal move", state); // an illegal one changes nothing
        const cards = cardsInRound(state);
        check(cards.length === 11 && new Set(cards).size === 11, "no card lost or doubled", state);
        if (state.phase === "round-over" || state.phase === "match-over") checkRound(before, state);
      }
      checkMatch(state);
      lengths.add(state.roundNumber);
    }
    expect([...lengths].sort()).toEqual([4, 5, 6, 7]);
  });

  test("it passes half the time, and gives up each card equally often", () => {
    const deals = 60_000;
    const places = [0, 0, 0, 0, 0];
    let passes = 0;
    for (let i = 0; i < deals; i++) {
      const state = createGame();
      const action = bestMove(state);
      if (action.type === "pass") passes++;
      else places[state.hands[state.toAct!].findIndex((c) => c.id === action.card.id)]++;
    }
    expect(Math.abs(passes / deals - 0.5)).toBeLessThan(0.01);
    for (const n of places) expect(Math.abs(n / deals - 0.1)).toBeLessThan(0.005);
  });
});
