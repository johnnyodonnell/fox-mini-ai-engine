import Banner from "./components/Banner.tsx";
import BotHand from "./components/BotHand.tsx";
import FaceUpCard from "./components/FaceUpCard.tsx";
import Hand from "./components/Hand.tsx";
import Scores from "./components/Scores.tsx";
import SwapPrompt from "./components/SwapPrompt.tsx";
import Table from "./components/Table.tsx";
import { HUMAN, legalActions } from "./engine/game.ts";
import { useGame } from "./hooks/useGame.ts";

export default function App() {
  const { state, holding, act, next } = useGame();
  const swapping = state.phase === "swap";
  const yourTurn = !holding && state.toAct === HUMAN;
  const clickable = yourTurn
    ? new Set(legalActions(state).flatMap((action) => (action.type === "pass" ? [] : [action.card.id])))
    : null;

  return (
    <main className="app">
      <h1>Fox Mini</h1>

      <BotHand count={state.hands.bot.length} />

      <div className="table-area">
        <FaceUpCard card={state.faceUp} swaps={state.swaps} settled={!swapping} />
        <Table trick={state.trick} trickWinner={state.trickWinner} tricksWon={state.tricksWon} />
        <Scores score={state.score} />
      </div>

      <Hand
        cards={state.hands.human}
        clickable={clickable}
        onPick={(card) => act({ type: swapping ? "swap" : "play", card })}
      />
      <SwapPrompt state={state} holding={holding} onPass={() => act({ type: "pass" })} />

      <Banner state={state} onNext={next} />
    </main>
  );
}
