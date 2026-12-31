import { Fragment } from "react";
import { DECK } from "../engine/game.ts";
import CardName from "./CardName.tsx";
import PointsTable from "./PointsTable.tsx";

// The rules as a player needs them, with the points table first, since that's what you
// look up most. RULES.md is the full document, so a change to the rules goes in both.
export default function RulesPage() {
  return (
    <main className="rules">
      <div className="rules__top">
        <a className="rules__back" href="#">
          ← Back to the game
        </a>
      </div>
      <h1>Rules</h1>

      <p>
        Each round has 5 tricks, and there are two ways to win it: take 3 or 4 tricks, or take none at all. The match
        goes to 21 points.
      </p>

      <h2>Points</h2>
      <PointsTable />
      <p>
        Taking no tricks pays 6, so a weak hand can still win. Taking all 5 pays nothing, so a strong hand has its
        risks. Whoever gets 6 points wins the round.
      </p>

      <h2>Cards</h2>
      <p>
        There are 15 cards: A, K, Q, J and 10 of hearts, spades and diamonds. The ace is the highest and the 10 is the
        lowest.
      </p>

      <h2>Deal</h2>
      <p>
        Each player gets 5 cards. One more is turned face up, and its suit is trump. The other 4 aren't used. The red D
        marks the dealer. The first dealer is picked at random, and after that the deal alternates.
      </p>

      <h2>Swap</h2>
      <p>
        Before the first trick, each player may swap one card from their hand for the face-up card, or pass. The dealer
        decides first. The other player decides next, and may take the card the dealer just put down.
      </p>
      <p>
        The card you put down lies face up in place of the one you took. Whichever card is face up after both decisions
        sets trump for the round.
      </p>

      <h2>Play</h2>
      <p>
        The player who didn't deal leads the first trick, with any card. The other player must follow suit if they can.
        If they can't, they may play any card, trump or not.
      </p>
      <p>
        The highest trump wins the trick. If no trump was played, the highest card of the suit that was led wins. The
        winner leads the next trick.
      </p>

      <h2>Winning the match</h2>
      <p>
        The match ends after the first round in which someone has 21 points or more. The higher total wins, even if both
        players have reached 21. If the totals are equal, whoever won the last round wins the match.
      </p>

      <h2>Example of a swap</h2>
      <p>
        You dealt, so you decide first. The <Cards ids="Ah" /> is face up, and you hold <Cards ids="Kh Qh Ks Ad 10d" />.
      </p>
      <ul>
        <li>
          Swap the <Cards ids="10d" />, and diamonds become trump. You now hold <Cards ids="Ah Kh Qh Ks Ad" />. That's so
          strong that you could easily take all 5 tricks and get nothing.
        </li>
        <li>
          Swap the <Cards ids="Qh" />, and hearts stay trump. You now hold <Cards ids="Ah Kh Ks Ad 10d" />, a good hand for
          3 or 4 tricks.
        </li>
      </ul>
      <p>Then the bot decides. If it swaps too, the card it puts down sets trump.</p>
    </main>
  );
}

// One or more cards by their ids, e.g. "Ah 10d".
function Cards({ ids }: { ids: string }) {
  return ids.split(" ").map((id, i) => (
    <Fragment key={id}>
      {i > 0 && " "}
      <CardName card={DECK.find((card) => card.id === id)!} />
    </Fragment>
  ));
}
