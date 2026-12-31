import { HUMAN } from "../engine/game.ts";
import type { Card as CardType, SwapDecision } from "../engine/game.ts";
import Card from "./Card.tsx";
import CardName from "./CardName.tsx";

interface FaceUpCardProps {
  card: CardType;
  swaps: SwapDecision[];
}

// The card that sets trump, where fox-lite shows its decree, and what each player
// did with it. That stays up all round, since both players saw it.
export default function FaceUpCard({ card, swaps }: FaceUpCardProps) {
  return (
    <div className="trump">
      <div className="trump__label">Trump</div>
      <Card card={card} />
      <ul className="trump__swaps">
        {swaps.map(({ player, swap }) => (
          <li key={player}>
            {player === HUMAN ? "You " : "Bot "}
            {swap ? (
              <>
                picked up <CardName card={swap.took} />,{" "}
                <span className="trump__clause">
                  and set trump to <CardName card={swap.gave} />
                </span>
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
