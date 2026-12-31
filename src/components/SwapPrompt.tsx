import { BOT, HUMAN } from "../engine/game.ts";
import type { GameState } from "../engine/game.ts";
import CardName from "./CardName.tsx";

interface SwapPromptProps {
  state: GameState;
  holding: boolean;
  onPass: () => void;
}

// Under your hand before the first trick: who decides now, and what a click on a card
// does. The row keeps its height once the swap is over, so nothing moves.
export default function SwapPrompt({ state, holding, onPass }: SwapPromptProps) {
  if (state.phase !== "swap") return <div className="prompt" />;

  const youLead = state.firstLeader === HUMAN;
  if (state.toAct === BOT) {
    return (
      <div className="prompt">
        <p>{youLead ? "You lead, so the bot decides first whether to swap." : "Now the bot decides whether to swap."}</p>
      </div>
    );
  }
  return (
    <div className="prompt">
      <p>
        {youLead ? "You lead." : "The bot leads."} Click a card to swap it for the <CardName card={state.faceUp} />, or
        pass.
        <br />
        The card you give up sets trump{youLead ? "." : ", unless the bot swaps too."}
      </p>
      <button type="button" className="btn btn--secondary" onClick={onPass} disabled={holding}>
        Pass
      </button>
    </div>
  );
}
