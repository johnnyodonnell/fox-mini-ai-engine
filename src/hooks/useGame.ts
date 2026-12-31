import { useCallback, useEffect, useRef, useState } from "react";
import { HUMAN, applyAction, createGame, nextRound } from "../engine/game.ts";
import type { Action, GameState } from "../engine/game.ts";
// The bot. Swap this one import to plug in a different one.
import { bestMove } from "../engine/random.ts";
import { needsPause, playOn } from "./playOn.ts";

interface View {
  state: GameState;
  holding: boolean; // the game is pausing, so your controls are off
}

export function useGame(): View & {
  act: (action: Action) => void;
  next: () => void; // the next round, or a new match once this one is over
} {
  const [view, setView] = useState<View>(() => ({ state: createGame(), holding: true }));
  const latest = useRef(view);
  // Counts the runs: one that was replaced by a newer run stops.
  const runs = useRef(0);

  const show = useCallback((state: GameState, holding: boolean) => {
    latest.current = { state, holding };
    setView(latest.current);
  }, []);

  // Show `start`, then let the game play on until you're to act or the round is over.
  const run = useCallback(
    async (start: GameState) => {
      const mine = ++runs.current;
      let state = start;
      show(state, needsPause(state));
      for await (const following of playOn(start, bestMove)) {
        if (runs.current !== mine) return;
        state = following;
        show(state, needsPause(state));
      }
      if (runs.current === mine) show(state, false);
    },
    [show],
  );

  useEffect(() => {
    void run(latest.current.state);
    return () => {
      runs.current++;
    };
  }, [run]);

  const act = useCallback(
    (action: Action) => {
      const { state, holding } = latest.current;
      if (holding || state.toAct !== HUMAN) return;
      const following = applyAction(state, action);
      if (following !== state) void run(following);
    },
    [run],
  );

  const next = useCallback(() => {
    const { state } = latest.current;
    if (state.phase === "round-over") void run(nextRound(state));
    if (state.phase === "match-over") void run(createGame());
  }, [run]);

  return { ...view, act, next };
}
