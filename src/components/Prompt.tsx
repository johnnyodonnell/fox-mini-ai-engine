import { BOT, HUMAN } from "../engine/game.ts";
import type { GameState } from "../engine/game.ts";

interface PromptProps {
  state: GameState;
  holding: boolean;
  failed: boolean;
  onPass: () => void;
  onRetry: () => void;
}

// The row under your hand. Before the first trick it has your choice, or says that the bot
// is deciding. After that it's mostly empty, but keeps its height, so nothing moves.
export default function Prompt({ state, holding, failed, onPass, onRetry }: PromptProps) {
  if (failed) {
    return (
      <div className="prompt" role="alert">
        <p>The Hard bot couldn't be loaded. Check your connection, or switch to Easy.</p>
        <button type="button" className="btn btn--secondary" onClick={onRetry}>
          Try again
        </button>
      </div>
    );
  }

  if (state.phase !== "swap") {
    return <div className="prompt">{state.toAct === BOT && <p className="prompt__wait">The bot is thinking…</p>}</div>;
  }

  if (state.toAct === BOT) {
    const youLead = state.firstLeader === HUMAN;
    return (
      <div className="prompt">
        <p>{youLead ? "You lead, so the bot decides first whether to swap." : "Now the bot decides whether to swap."}</p>
      </div>
    );
  }
  return (
    <div className="prompt">
      <p>Swap Trump or Pass</p>
      <button type="button" className="btn btn--secondary" onClick={onPass} disabled={holding}>
        Pass
      </button>
    </div>
  );
}
