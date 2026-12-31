import type { Player } from "../engine/game.ts";
import PointsTable from "./PointsTable.tsx";

// Both match scores, each level with its player's side of the table, and the points
// table between them.
export default function Scores({ score }: { score: Record<Player, number> }) {
  return (
    <div className="scores">
      <div className="score">Bot's score: {score.bot}</div>
      <PointsTable />
      <div className="score">Your score: {score.human}</div>
    </div>
  );
}
