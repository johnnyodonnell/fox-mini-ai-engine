import { rankLabel } from "../engine/game.ts";
import type { Card } from "../engine/game.ts";
import { cardName, suitClass } from "./labels.ts";
import SuitIcon from "./SuitIcon.tsx";

// A card named in a sentence: its rank and suit, e.g. A♥.
export default function CardName({ card }: { card: Card }) {
  return (
    <span className={`card-name ${suitClass(card.suit)}`} role="img" aria-label={cardName(card)}>
      {rankLabel(card.rank)}
      <SuitIcon suit={card.suit} />
    </span>
  );
}
