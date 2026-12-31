import { useCallback, useEffect, useRef, useState } from "react";
import * as hard from "../bot/client.ts";
import { BOT, HUMAN, applyAction, createGame, nextRound } from "../engine/game.ts";
import type { Action, GameState } from "../engine/game.ts";
import * as easy from "../engine/random.ts";
import { needsPause, playOn } from "./playOn.ts";
import type { Bot } from "./playOn.ts";
import type { Difficulty } from "./useDifficulty.ts";

const BOTS: Record<Difficulty, Bot> = { easy, hard };

interface View {
  state: GameState;
  holding: boolean; // the game is pausing, so your controls are off
  failed: boolean; // the bot couldn't move, so the game waits for a retry
  // Easy has moved in this round, so it also finishes it. Hard can't take over, because
  // it plays by how it would have played the round so far.
  easyMoved: boolean;
}

export function useGame(difficulty: Difficulty): View & {
  act: (action: Action) => void;
  next: () => void; // the next round, or a new match once this one is over
  retry: () => void; // asks the bot again after it failed
} {
  const [view, setView] = useState<View>(() => ({
    state: createGame(),
    holding: true,
    failed: false,
    easyMoved: false,
  }));
  const latest = useRef(view);
  // Counts the runs: one that was replaced by a newer run stops.
  const runs = useRef(0);

  const show = useCallback((change: Partial<View>) => {
    latest.current = { ...latest.current, ...change };
    setView(latest.current);
  }, []);

  // Show `start`, then let the game play on until you're to act or the round is over.
  const run = useCallback(
    async (start: GameState) => {
      const mine = ++runs.current;
      const newRound = start.swaps.length === 0;
      show({
        state: start,
        holding: needsPause(start),
        failed: false,
        easyMoved: !newRound && latest.current.easyMoved,
      });
      const bot = () => BOTS[latest.current.easyMoved ? "easy" : difficulty];
      const either: Bot = {
        bestMove: (state) => {
          if (runs.current === mine) show({ holding: false }); // from now on, you wait for the bot
          return bot().bestMove(state);
        },
        prepare: (state) => bot().prepare?.(state),
      };
      try {
        for await (const state of playOn(start, either)) {
          if (runs.current !== mine) return;
          const botMoved = latest.current.state.toAct === BOT;
          show({
            state,
            holding: needsPause(state),
            easyMoved: latest.current.easyMoved || (botMoved && difficulty === "easy"),
          });
        }
        if (runs.current === mine) show({ holding: false });
      } catch (error) {
        console.error(error);
        if (runs.current === mine) show({ failed: true });
      }
    },
    [difficulty, show],
  );

  // Starts the first round. When you change the difficulty, the new bot takes over what
  // the old one was about to do.
  useEffect(() => {
    const { state, holding } = latest.current;
    if (holding || state.toAct !== HUMAN) void run(state);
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

  const retry = useCallback(() => {
    if (latest.current.failed) void run(latest.current.state);
  }, [run]);

  return { ...view, act, next, retry };
}
