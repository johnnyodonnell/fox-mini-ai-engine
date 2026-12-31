import { describe, expect, test } from "vitest";
import {
  BOT,
  DECK,
  HUMAN,
  SUITS,
  applyAction,
  collectTrick,
  createGame,
  legalActions,
  matchWinner,
  nextRound,
  other,
  trickWinner,
} from "./game.ts";
import type { Card, GameState } from "./game.ts";

// "10d" or "Ah" -> the card.
function card(id: string): Card {
  const found = DECK.find((c) => c.id === id);
  if (!found) throw new Error(`No such card: ${id}`);
  return found;
}
const cards = (ids: string): Card[] => ids.split(" ").map(card);
const ids = (hand: Card[]): string => hand.map((c) => c.id).join(" ");
const cardIds = (state: GameState): string =>
  legalActions(state)
    .map((a) => (a.type === "pass" ? "pass" : a.card.id))
    .join(" ");

describe("the deal", () => {
  test("the deck is A, K, Q, J and 10 of three suits", () => {
    expect(DECK).toHaveLength(15);
    expect(new Set(DECK.map((c) => c.id)).size).toBe(15);
  });

  test("five cards each and one face up, all different", () => {
    for (let i = 0; i < 200; i++) {
      const { hands, faceUp } = createGame();
      expect(hands.human).toHaveLength(5);
      expect(hands.bot).toHaveLength(5);
      expect(new Set([...hands.human, ...hands.bot, faceUp].map((c) => c.id)).size).toBe(11);
    }
  });

  test("a random player leads the first round, and the other decides first on the swap", () => {
    const leaders = new Set<string>();
    for (let i = 0; i < 200; i++) {
      const state = createGame();
      leaders.add(state.firstLeader);
      expect(state.phase).toBe("swap");
      expect(state.toAct).toBe(other(state.firstLeader));
    }
    expect(leaders).toEqual(new Set([HUMAN, BOT]));
  });

  test("hands run hearts, spades, diamonds, and high to low in each suit", () => {
    const order = ids([...DECK]);
    expect(order).toBe("Ah Kh Qh Jh 10h As Ks Qs Js 10s Ad Kd Qd Jd 10d");
    for (let i = 0; i < 200; i++) {
      for (const hand of Object.values(createGame().hands)) {
        const places = hand.map((c) => DECK.indexOf(c));
        expect(places).toEqual([...places].sort((a, b) => a - b));
      }
    }
  });
});

describe("the swap", () => {
  // "Example of a swap" in RULES.md: the A♥ is face up, and the other player leads.
  const example = (): GameState => ({
    ...createGame(),
    firstLeader: BOT,
    toAct: HUMAN,
    hands: { human: cards("Kh Qh Ks Ad 10d"), bot: cards("Jh 10h As Qs Kd") },
    faceUp: card("Ah"),
  });

  test("you may give up any card for the face-up one, or pass", () => {
    expect(cardIds(example())).toBe("pass Kh Qh Ks Ad 10d");
  });

  test("swapping the 10♦ for the A♥ makes diamonds trump", () => {
    const state = applyAction(example(), { type: "swap", card: card("10d") });
    expect(ids(state.hands.human)).toBe("Ah Kh Qh Ks Ad");
    expect(state.faceUp.id).toBe("10d");
    expect(state.swaps).toEqual([{ player: HUMAN, swap: { gave: card("10d"), took: card("Ah") } }]);
  });

  test("swapping the Q♥ for the A♥ keeps hearts as trump", () => {
    const state = applyAction(example(), { type: "swap", card: card("Qh") });
    expect(ids(state.hands.human)).toBe("Ah Kh Ks Ad 10d");
    expect(state.faceUp.suit).toBe("h");
  });

  test("the leader decides second, and may take the card just put down", () => {
    const first = applyAction(example(), { type: "swap", card: card("10d") });
    expect(first.phase).toBe("swap");
    expect(first.toAct).toBe(BOT);

    const second = applyAction(first, { type: "swap", card: card("As") });
    expect(ids(second.hands.bot)).toBe("Jh 10h Qs Kd 10d");
    expect(second.faceUp.id).toBe("As");
    expect(second.swaps.map((d) => d.player)).toEqual([HUMAN, BOT]);
  });

  test("after both decisions the leader plays, whoever leads", () => {
    for (const firstLeader of [HUMAN, BOT] as const) {
      let state: GameState = { ...example(), firstLeader, toAct: other(firstLeader) };
      state = applyAction(state, { type: "pass" });
      expect(state.phase).toBe("swap");
      expect(state.toAct).toBe(firstLeader);
      state = applyAction(state, { type: "pass" });
      expect(state.phase).toBe("play");
      expect(state.toAct).toBe(firstLeader);
      expect(state.faceUp.id).toBe("Ah");
      expect(state.swaps.map((d) => d.swap)).toEqual([null, null]);
    }
  });
});

describe("a trick", () => {
  const playing = (human: string, bot: string, faceUp: string): GameState => ({
    ...createGame(),
    phase: "play",
    firstLeader: BOT,
    toAct: BOT,
    hands: { human: cards(human), bot: cards(bot) },
    faceUp: card(faceUp),
  });

  test("the leader may play any card", () => {
    expect(cardIds(playing("Ah 10h Ks", "Qh Js Ad", "10s"))).toBe("Qh Js Ad");
  });

  test("you follow suit if you can, and play anything if you can't", () => {
    const state = playing("Ah 10h Ks", "Qh Js Ad", "10s");
    expect(cardIds(applyAction(state, { type: "play", card: card("Qh") }))).toBe("Ah 10h");
    expect(cardIds(applyAction(state, { type: "play", card: card("Js") }))).toBe("Ks");
    expect(cardIds(applyAction(state, { type: "play", card: card("Ad") }))).toBe("Ah 10h Ks");
  });

  test("the suit of the face-up card is trump", () => {
    const answer = (faceUp: string, reply: string) => {
      const led = applyAction(playing("Qh Ks", "Ad Kd", faceUp), { type: "play", card: card("Ad") });
      return applyAction(led, { type: "play", card: card(reply) }).trickWinner;
    };
    expect(answer("10s", "Ks")).toBe(HUMAN);
    expect(answer("10s", "Qh")).toBe(BOT);
    expect(answer("10h", "Qh")).toBe(HUMAN);
    expect(answer("10h", "Ks")).toBe(BOT);
  });

  test("the highest trump wins, or else the highest card of the suit led (every case)", () => {
    for (const trump of SUITS) {
      for (const lead of DECK) {
        for (const follow of DECK) {
          if (lead === follow) continue;
          // Trumps outrank the suit led, which outranks everything else.
          const strength = (c: Card) => c.rank + (c.suit === trump ? 200 : c.suit === lead.suit ? 100 : 0);
          const winner = trickWinner({ player: BOT, card: lead }, { player: HUMAN, card: follow }, trump);
          expect(winner).toBe(strength(follow) > strength(lead) ? HUMAN : BOT);
        }
      }
    }
  });

  test("the winner takes the trick and leads the next one", () => {
    let state = playing("Ah 10h Ks", "Qh Js Ad", "10s");
    state = applyAction(state, { type: "play", card: card("Qh") });
    state = applyAction(state, { type: "play", card: card("Ah") });
    expect(state.phase).toBe("trick-done");
    expect(state.toAct).toBeNull();
    expect(state.trick.map((p) => p.card.id)).toEqual(["Qh", "Ah"]);
    expect(state.tricksWon).toEqual({ human: 1, bot: 0 });

    state = collectTrick(state);
    expect(state.phase).toBe("play");
    expect(state.toAct).toBe(HUMAN);
    expect(state.trick).toEqual([]);
    expect(state.tricks).toHaveLength(1);
  });
});

// The last trick of a round is on the table, and you've taken `won` of the five.
function lastTrick(won: number, score = { human: 0, bot: 0 }): GameState {
  return {
    ...createGame(),
    phase: "trick-done",
    toAct: null,
    tricks: Array.from({ length: 5 }, () => ({ plays: [], winner: HUMAN })),
    tricksWon: { human: won, bot: 5 - won },
    score,
  };
}

describe("scoring", () => {
  test.each([
    [0, 6, 0],
    [1, 1, 6],
    [2, 3, 6],
    [3, 6, 3],
    [4, 6, 1],
    [5, 0, 6],
  ])("taking %i tricks pays you %i and the other player %i", (won, human, bot) => {
    const state = collectTrick(lastTrick(won, { human: 2, bot: 4 }));
    expect(state.phase).toBe("round-over");
    expect(state.result).toEqual({ points: { human, bot }, winner: human === 6 ? HUMAN : BOT });
    expect(state.score).toEqual({ human: 2 + human, bot: 4 + bot });
  });
});

describe("the match", () => {
  const end = (won: number, human: number, bot: number) => collectTrick(lastTrick(won, { human, bot }));

  test("goes on while both players are below 21", () => {
    const state = end(0, 14, 20);
    expect(state.score).toEqual({ human: 20, bot: 20 });
    expect(state.phase).toBe("round-over");
    expect(matchWinner(state)).toBeNull();
  });

  test("ends when a player reaches 21", () => {
    const state = end(3, 15, 3);
    expect(state.phase).toBe("match-over");
    expect(matchWinner(state)).toBe(HUMAN);
  });

  test("goes to the higher total, even if both have reached 21", () => {
    expect(end(3, 20, 18).score).toEqual({ human: 26, bot: 21 });
    expect(matchWinner(end(3, 20, 18))).toBe(HUMAN);
    // Here you win the last round, but the other player still has more.
    expect(end(3, 15, 20).score).toEqual({ human: 21, bot: 23 });
    expect(matchWinner(end(3, 15, 20))).toBe(BOT);
  });

  test("goes to the winner of the last round if the totals are equal", () => {
    // The example in RULES.md: 20 to 15, you take 1 trick, and it's 21 to 21.
    const example = end(1, 20, 15);
    expect(example.score).toEqual({ human: 21, bot: 21 });
    expect(matchWinner(example)).toBe(BOT);
    expect(matchWinner(end(4, 15, 20))).toBe(HUMAN);
  });

  test("the lead alternates from round to round, and the score carries over", () => {
    let state = end(2, 0, 0);
    for (let round = 2; round <= 5; round++) {
      const { firstLeader } = state;
      state = nextRound({ ...state, phase: "round-over" });
      expect(state.roundNumber).toBe(round);
      expect(state.firstLeader).toBe(other(firstLeader));
      expect(state.toAct).toBe(firstLeader);
      expect(state.score).toEqual({ human: 3, bot: 6 });
      expect(state.tricksWon).toEqual({ human: 0, bot: 0 });
      expect(state.swaps).toEqual([]);
    }
  });
});

describe("anything illegal changes nothing", () => {
  const swapping: GameState = {
    ...createGame(),
    firstLeader: BOT,
    toAct: HUMAN,
    hands: { human: cards("Kh Qh Ks Ad 10d"), bot: cards("Jh 10h As Qs Kd") },
    faceUp: card("Ah"),
  };
  const playing: GameState = { ...swapping, phase: "play", toAct: BOT };
  const following = applyAction(playing, { type: "play", card: card("Jh") });

  test.each<[string, GameState, GameState]>([
    ["playing a card before the swap is over", swapping, applyAction(swapping, { type: "play", card: card("Kh") })],
    ["giving up a card you don't hold", swapping, applyAction(swapping, { type: "swap", card: card("As") })],
    ["swapping once play has begun", playing, applyAction(playing, { type: "swap", card: card("As") })],
    ["passing once play has begun", playing, applyAction(playing, { type: "pass" })],
    ["playing the other player's card", playing, applyAction(playing, { type: "play", card: card("Kh") })],
    ["not following suit", following, applyAction(following, { type: "play", card: card("Ks") })],
    ["collecting a trick that isn't finished", following, collectTrick(following)],
    ["dealing before the round is over", following, nextRound(following)],
  ])("%s", (_, before, after) => {
    expect(after).toBe(before);
  });
});
