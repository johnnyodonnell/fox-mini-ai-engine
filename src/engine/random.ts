// The first bot: random legal moves.
//
// Contract, the same as in the sibling repos:
//   bestMove(state) -> an Action for state.toAct
// Call it only when the bot is to act (phase 'swap' or 'play').
//
// Whether to swap is a coin flip. A uniform pick among the legal actions would pass
// only one time in six, since there's a swap for each card in the hand. The card to
// give up or to play is a uniform pick.

import { legalActions } from "./game.ts";
import type { Action, GameState } from "./game.ts";

export function bestMove(state: GameState): Action {
  if (state.phase === "swap" && Math.random() < 0.5) return { type: "pass" };
  const cards = legalActions(state).filter((action) => action.type !== "pass");
  return cards[Math.floor(Math.random() * cards.length)];
}
