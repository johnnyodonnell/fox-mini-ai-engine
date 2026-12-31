import { BOT, HUMAN } from "../engine/game.ts";
import type { Play, Player } from "../engine/game.ts";
import Card from "./Card.tsx";

interface TableProps {
  trick: Play[];
  trickWinner: Player | null;
  tricksWon: Record<Player, number>;
  dealer: Player;
}

// The white box with the current trick: the bot's card up on the left and yours down
// on the right, each nearest its owner's hand, and the dealer button. A finished trick
// highlights the winner.
export default function Table({ trick, trickWinner, tricksWon, dealer }: TableProps) {
  return (
    <div className="table">
      <div className="table__tricks">Bot tricks: {tricksWon.bot}</div>
      <div className="trick">
        {[BOT, HUMAN].map((player) => {
          const play = trick.find((p) => p.player === player);
          return (
            <div key={player} className={`trick__slot${trickWinner === player ? " trick__slot--winner" : ""}`}>
              {play ? <Card card={play.card} /> : <div className="card card--empty" />}
              {player === dealer && (
                // On the dealer's own slot, at the corner that faces the dealer and that
                // a card leaves empty.
                <div className={`dealer-button dealer-button--${player}`} title="Dealer">
                  D
                </div>
              )}
            </div>
          );
        })}
      </div>
      <div className="table__tricks">Your tricks: {tricksWon.human}</div>
    </div>
  );
}
