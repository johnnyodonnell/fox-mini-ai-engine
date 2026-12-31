import { BOT, HUMAN, matchWinner } from "../engine/game.ts";
import type { GameState } from "../engine/game.ts";

// Over the page after each round: its result, and after the last one who won the match.
export default function Banner({ state, onNext }: { state: GameState; onNext: () => void }) {
  const { result, score, tricksWon } = state;
  if (!result) return null;

  const winner = matchWinner(state);
  const title =
    winner === null ? "Round complete" : winner === HUMAN ? "You win the match!" : "Bot wins the match";
  return (
    <div className="banner">
      <h2 className="banner__title">{title}</h2>
      {winner !== null && score.human === score.bot && (
        <p className="banner__subtitle">The scores are level, so the winner of the last round wins.</p>
      )}
      <table className="banner__table">
        <thead>
          <tr>
            <th></th>
            <th>Tricks</th>
            <th>Points</th>
            <th>Match</th>
          </tr>
        </thead>
        <tbody>
          {([BOT, HUMAN] as const).map((player) => (
            <tr key={player}>
              <th>{player === HUMAN ? "You" : "Bot"}</th>
              <td>{tricksWon[player]}</td>
              <td>+{result.points[player]}</td>
              <td>{score[player]}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <button type="button" className="btn" onClick={onNext}>
        {winner === null ? "Next round" : "New match"}
      </button>
    </div>
  );
}
