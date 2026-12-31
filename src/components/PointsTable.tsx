import { POINTS, TRICKS_PER_ROUND } from "../engine/game.ts";

// What each number of tricks pays. It's always on screen, so that you can see that
// taking all 5 pays nothing.
export default function PointsTable() {
  return (
    <table className="points">
      <thead>
        <tr>
          <th>Your tricks</th>
          <th>You get</th>
          <th>Bot gets</th>
        </tr>
      </thead>
      <tbody>
        {POINTS.map((points, tricks) => (
          <tr key={tricks}>
            <td>{tricks}</td>
            <td>{points}</td>
            <td>{POINTS[TRICKS_PER_ROUND - tricks]}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
