import { BOT, applyAction, collectTrick } from "../engine/game.ts";
import type { Action, GameState } from "../engine/game.ts";

export interface Bot {
  // The bot may take its time (a promise) or answer at once.
  bestMove: (state: GameState) => Action | Promise<Action>;
  // Called whenever the game holds, for a bot that can use the time.
  prepare?: (state: GameState) => void;
}

// How long the game holds so that you can see what just happened.
export const PAUSE_MS = 1000;

// Whether the game holds before it goes on from here: right after a deal, a swap or
// a finished trick. Your hand is locked meanwhile, so a double-click can't do two
// things: a click that swaps a card would also play one, and the Next round button
// can sit right over your cards.
export function needsPause(state: GameState): boolean {
  if (state.phase === "trick-done") return true;
  if (state.trick.length > 0 || state.tricks.length > 0) return false;
  const lastDecision = state.swaps.at(-1);
  return lastDecision === undefined || lastDecision.swap !== null;
}

const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

// Plays on from `start` until you're to act or the round is over, and yields every
// new state on the way.
export async function* playOn(start: GameState, bot: Bot): AsyncGenerator<GameState> {
  let state = start;
  for (;;) {
    if (needsPause(state)) {
      bot.prepare?.(state);
      await sleep(PAUSE_MS);
    }
    if (state.phase === "trick-done") {
      state = collectTrick(state);
    } else if (state.toAct === BOT) {
      const next = applyAction(state, await bot.bestMove(state));
      if (next === state) throw new Error(`The bot made an illegal move (phase '${state.phase}')`);
      state = next;
    } else {
      return;
    }
    yield state;
  }
}
