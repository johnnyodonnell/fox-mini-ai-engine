// Pure rules for Fox Mini (see RULES.md). No React, no DOM: every function takes
// a state and returns a new one.
//
//   createGame()             -> a new match with the first round dealt
//   legalActions(state)      -> what state.toAct may do now
//   applyAction(state, act)  -> one swap decision or card play
//   collectTrick(state)      -> after a finished trick (the UI shows it first)
//   nextRound(state)         -> deal the next round after a result
//   matchWinner(state)       -> who won, once the match is over
//
// Node can run this file as it is, so a bot's training can replay matches from it
// to check its own copy of the rules, like in fox-lite-ai-engine.

export type Suit = "h" | "s" | "d";
export type Rank = 10 | 11 | 12 | 13 | 14; // 11 J, 12 Q, 13 K, 14 A
export type Player = "human" | "bot";

export interface Card {
  suit: Suit;
  rank: Rank;
  id: string; // e.g. "10d"
}

export const HUMAN = "human";
export const BOT = "bot";
export const other = (player: Player): Player => (player === HUMAN ? BOT : HUMAN);

export const HAND_SIZE = 5;
export const TRICKS_PER_ROUND = 5;
export const TARGET_SCORE = 21;

// What a player scores for taking 0 to 5 tricks. The other player takes the rest of
// the tricks, so when one player scores POINTS[n], the other scores POINTS[5 - n].
export const POINTS: readonly number[] = [6, 1, 3, 6, 6, 0];

// phase drives the UI:
//   'swap'       — state.toAct swaps a card for the face-up one, or passes
//   'play'       — state.toAct plays a card
//   'trick-done' — a finished trick is on the table; collectTrick() goes on
//   'round-over' — the round is scored; nextRound() deals the next one
//   'match-over' — a player reached 21
export type Phase = "swap" | "play" | "trick-done" | "round-over" | "match-over";

export type Action =
  | { type: "pass" }
  | { type: "swap"; card: Card } // give up this card for the face-up one
  | { type: "play"; card: Card };

// One player's decision before the first trick: the cards that changed places, or
// null for a pass. Both players see it.
export interface SwapDecision {
  player: Player;
  swap: { gave: Card; took: Card } | null;
}

export interface Play {
  player: Player;
  card: Card;
}

// A finished trick. Its first play is the lead.
export interface Trick {
  plays: Play[];
  winner: Player;
}

export interface RoundResult {
  points: Record<Player, number>;
  winner: Player; // the player with the 6 points
}

export interface GameState {
  phase: Phase;
  roundNumber: number;
  firstLeader: Player; // leads the first trick, so decides second on the swap
  hands: Record<Player, Card[]>;
  faceUp: Card; // its suit is trump, for good once both players have decided
  swaps: SwapDecision[]; // this round's decisions so far, in order
  toAct: Player | null; // null when no one is to act
  trick: Play[]; // the current trick, in play order
  trickWinner: Player | null; // set while phase is 'trick-done'
  tricks: Trick[]; // finished tricks this round, for the bot to count cards
  tricksWon: Record<Player, number>; // this round
  score: Record<Player, number>; // this match
  result: RoundResult | null; // the round just scored
}

// --- cards ------------------------------------------------------------------

// Both in the order a hand is shown, left to right.
export const SUITS: readonly Suit[] = ["h", "s", "d"];
const RANKS: readonly Rank[] = [14, 13, 12, 11, 10];

const RANK_LABELS: Record<Rank, string> = { 10: "10", 11: "J", 12: "Q", 13: "K", 14: "A" };

export function rankLabel(rank: Rank): string {
  return RANK_LABELS[rank];
}

// All 15 cards.
export const DECK: readonly Card[] = SUITS.flatMap((suit) =>
  RANKS.map((rank) => ({ suit, rank, id: `${RANK_LABELS[rank]}${suit}` })),
);

function shuffle<T>(xs: readonly T[]): T[] {
  const a = xs.slice();
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
}

// Hearts, spades, diamonds, and high to low within each suit, whatever is trump.
export function sortHand(hand: Card[]): Card[] {
  return hand.slice().sort((a, b) => SUITS.indexOf(a.suit) - SUITS.indexOf(b.suit) || b.rank - a.rank);
}

const without = (hand: Card[], card: Card): Card[] => hand.filter((c) => c.id !== card.id);

// --- dealing ----------------------------------------------------------------

// Five cards each and one face up. The other four aren't used in this round.
function deal(firstLeader: Player, score: Record<Player, number>, roundNumber: number): GameState {
  const deck = shuffle(DECK);
  return {
    phase: "swap",
    roundNumber,
    firstLeader,
    hands: {
      human: sortHand(deck.slice(0, HAND_SIZE)),
      bot: sortHand(deck.slice(HAND_SIZE, 2 * HAND_SIZE)),
    },
    faceUp: deck[2 * HAND_SIZE],
    swaps: [],
    toAct: other(firstLeader),
    trick: [],
    trickWinner: null,
    tricks: [],
    tricksWon: { human: 0, bot: 0 },
    score,
    result: null,
  };
}

export function createGame(): GameState {
  return deal(Math.random() < 0.5 ? HUMAN : BOT, { human: 0, bot: 0 }, 1);
}

// Deal the next round (after 'round-over'): the lead alternates.
export function nextRound(state: GameState): GameState {
  if (state.phase !== "round-over") return state;
  return deal(other(state.firstLeader), state.score, state.roundNumber + 1);
}

// --- legal actions ----------------------------------------------------------

// Follow the suit led if you can.
function legalCards(hand: Card[], trick: Play[]): Card[] {
  if (trick.length === 0) return hand;
  const follow = hand.filter((c) => c.suit === trick[0].card.suit);
  return follow.length > 0 ? follow : hand;
}

export function legalActions(state: GameState): Action[] {
  if (!state.toAct) return [];
  const hand = state.hands[state.toAct];
  switch (state.phase) {
    case "swap":
      return [{ type: "pass" }, ...hand.map((card): Action => ({ type: "swap", card }))];
    case "play":
      return legalCards(hand, state.trick).map((card) => ({ type: "play", card }));
    default:
      return [];
  }
}

function sameAction(a: Action, b: Action): boolean {
  if (a.type === "pass" || b.type === "pass") return a.type === b.type;
  return a.type === b.type && a.card.id === b.card.id;
}

export function isLegal(state: GameState, action: Action): boolean {
  return legalActions(state).some((a) => sameAction(a, action));
}

// --- transitions ------------------------------------------------------------

// The highest trump takes the trick, or else the highest card of the suit led.
export function trickWinner(lead: Play, follow: Play, trump: Suit): Player {
  if (follow.card.suit === lead.card.suit) {
    return follow.card.rank > lead.card.rank ? follow.player : lead.player;
  }
  return follow.card.suit === trump ? follow.player : lead.player;
}

// After the first decision it's the leader's turn to decide, and after the second
// they lead.
function withDecision(state: GameState, decision: SwapDecision): GameState {
  const swaps = [...state.swaps, decision];
  return { ...state, swaps, phase: swaps.length < 2 ? "swap" : "play", toAct: state.firstLeader };
}

// Apply one action by state.toAct. Illegal actions are ignored (the state is
// returned unchanged).
export function applyAction(state: GameState, action: Action): GameState {
  const player = state.toAct;
  if (!player || !isLegal(state, action)) return state;

  switch (action.type) {
    case "pass":
      return withDecision(state, { player, swap: null });

    case "swap": {
      const gave = action.card;
      const took = state.faceUp;
      const hand = sortHand([...without(state.hands[player], gave), took]);
      const swapped = { ...state, hands: { ...state.hands, [player]: hand }, faceUp: gave };
      return withDecision(swapped, { player, swap: { gave, took } });
    }

    case "play": {
      const hands = { ...state.hands, [player]: without(state.hands[player], action.card) };
      const trick = [...state.trick, { player, card: action.card }];
      if (trick.length < 2) return { ...state, hands, trick, toAct: other(player) };

      const winner = trickWinner(trick[0], trick[1], state.faceUp.suit);
      return {
        ...state,
        phase: "trick-done",
        hands,
        toAct: null,
        trick,
        trickWinner: winner,
        tricks: [...state.tricks, { plays: trick, winner }],
        tricksWon: { ...state.tricksWon, [winner]: state.tricksWon[winner] + 1 },
      };
    }
  }
}

// Clear the finished trick: its winner leads the next one, or after the fifth the
// round is scored.
export function collectTrick(state: GameState): GameState {
  if (state.phase !== "trick-done") return state;
  const cleared = { ...state, trick: [], trickWinner: null };
  if (state.tricks.length < TRICKS_PER_ROUND) {
    return { ...cleared, phase: "play", toAct: state.trickWinner };
  }

  const points = { human: POINTS[state.tricksWon.human], bot: POINTS[state.tricksWon.bot] };
  const score = { human: state.score.human + points.human, bot: state.score.bot + points.bot };
  return {
    ...cleared,
    phase: Math.max(score.human, score.bot) >= TARGET_SCORE ? "match-over" : "round-over",
    score,
    result: { points, winner: points.human > points.bot ? HUMAN : BOT },
  };
}

// Who won, once phase is 'match-over': the higher total, or if they're level, the
// player who won the last round.
export function matchWinner(state: GameState): Player | null {
  if (state.phase !== "match-over" || !state.result) return null;
  const { human, bot } = state.score;
  if (human !== bot) return human > bot ? HUMAN : BOT;
  return state.result.winner;
}
