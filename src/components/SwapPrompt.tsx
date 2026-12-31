import { BOT, HUMAN } from "../engine/game.ts";
import type { GameState } from "../engine/game.ts";

interface SwapPromptProps {
  state: GameState;
  holding: boolean;
  onPass: () => void;
}

// Under your hand before the first trick: your choice, or that the bot is deciding. The
// row keeps its height once the swap is over, so nothing moves.
export default function SwapPrompt({ state, holding, onPass }: SwapPromptProps) {
  if (state.phase !== "swap") return <div className="prompt" />;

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
