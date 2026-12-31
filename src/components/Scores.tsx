import type { Player } from "../engine/game.ts";

// Both match scores, each level with its player's side of the table.
export default function Scores({ score }: { score: Record<Player, number> }) {
  return (
    <div className="scores">
      <div className="score">Bot's score: {score.bot}</div>
      <div className="score">Your score: {score.human}</div>
    </div>
  );
}
