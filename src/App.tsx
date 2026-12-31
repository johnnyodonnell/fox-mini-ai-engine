import Banner from "./components/Banner.tsx";
import BotHand from "./components/BotHand.tsx";
import FaceUpCard from "./components/FaceUpCard.tsx";
import Hand from "./components/Hand.tsx";
import RulesLink from "./components/RulesLink.tsx";
import RulesPage from "./components/RulesPage.tsx";
import Scores from "./components/Scores.tsx";
import SwapPrompt from "./components/SwapPrompt.tsx";
import Table from "./components/Table.tsx";
import { HUMAN, legalActions, other } from "./engine/game.ts";
import { useGame } from "./hooks/useGame.ts";
import { useHash } from "./hooks/useHash.ts";

export default function App() {
  const { state, holding, act, next } = useGame();
  const hash = useHash();
  // The match stays in useGame, so it's still there when you come back from the rules.
  if (hash === "#rules") return <RulesPage />;

  // As in most card games, whoever doesn't lead the first trick is the dealer.
  const dealer = other(state.firstLeader);
  const swapping = state.phase === "swap";
  const yourTurn = !holding && state.toAct === HUMAN;
  const clickable = yourTurn
    ? new Set(legalActions(state).flatMap((action) => (action.type === "pass" ? [] : [action.card.id])))
    : null;

  return (
    <main className="app">
      <h1>Fox Mini</h1>
      <RulesLink />

      <BotHand count={state.hands.bot.length} />

      <div className="table-area">
        <FaceUpCard card={state.faceUp} swaps={state.swaps} />
        <Table trick={state.trick} trickWinner={state.trickWinner} tricksWon={state.tricksWon} dealer={dealer} />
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
