import { HUMAN } from "../engine/game.ts";
import type { Card as CardType, SwapDecision } from "../engine/game.ts";
import Card from "./Card.tsx";
import CardName from "./CardName.tsx";

interface FaceUpCardProps {
  card: CardType;
  swaps: SwapDecision[];
  // Whether both players have decided, so trump can't change any more.
  settled: boolean;
}

// The card that sets trump, where fox-lite shows its decree, and what each player
// did with it. That stays up all round, since both players saw it.
export default function FaceUpCard({ card, swaps, settled }: FaceUpCardProps) {
  return (
    <div className="trump">
      <div className="trump__label">{settled ? "Trump" : "Trump for now"}</div>
      <Card card={card} />
      <ul className="trump__swaps">
        {swaps.map(({ player, swap }) => (
          <li key={player}>
            {player === HUMAN ? "You " : "Bot "}
            {swap ? (
              <>
                swapped <CardName card={swap.gave} /> for <CardName card={swap.took} />
              </>
            ) : (
              "passed"
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}
