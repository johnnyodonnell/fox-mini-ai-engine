import { POINTS } from "../engine/game.ts";

// The numbers of tricks, row by row. 3 and 4 pay the same, so they share one.
const ROWS = [[0], [1], [2], [3, 4], [5]];

// What each number of tricks pays.
export default function PointsTable() {
  return (
    <table className="points">
      <thead>
        <tr>
          <th>Tricks won</th>
          <th>Points</th>
        </tr>
      </thead>
      <tbody>
        {ROWS.map((tricks) => (
          <tr key={tricks[0]}>
            <td>{tricks.join("-")}</td>
            <td>{POINTS[tricks[0]]}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
