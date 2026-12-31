import Banner from "./components/Banner.tsx";
import BotHand from "./components/BotHand.tsx";
import DifficultyPicker from "./components/DifficultyPicker.tsx";
import FaceUpCard from "./components/FaceUpCard.tsx";
import Hand from "./components/Hand.tsx";
import Prompt from "./components/Prompt.tsx";
import RulesLink from "./components/RulesLink.tsx";
import RulesPage from "./components/RulesPage.tsx";
import Scores from "./components/Scores.tsx";
import Table from "./components/Table.tsx";
import { HUMAN, legalActions, other } from "./engine/game.ts";
import { useDifficulty } from "./hooks/useDifficulty.ts";
import { useGame } from "./hooks/useGame.ts";
import { useHash } from "./hooks/useHash.ts";

export default function App() {
  const [difficulty, setDifficulty] = useDifficulty();
  const { state, holding, failed, easyMoved, act, next, retry } = useGame(difficulty);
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
      <DifficultyPicker
        difficulty={difficulty}
        fromNextRound={difficulty === "hard" && easyMoved}
        onChange={setDifficulty}
      />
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
      <Prompt
        state={state}
        holding={holding}
        failed={failed}
        onPass={() => act({ type: "pass" })}
        onRetry={retry}
      />

      <Banner state={state} onNext={next} />
    </main>
  );
}
