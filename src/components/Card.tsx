import { rankLabel } from "../engine/game.ts";
import type { Card as CardType } from "../engine/game.ts";
import { cardName, suitClass } from "./labels.ts";
import SuitIcon from "./SuitIcon.tsx";

interface CardProps {
  card: CardType;
  onClick?: () => void;
  dimmed?: boolean;
}

export default function Card({ card, onClick, dimmed }: CardProps) {
  const classes = ["card", suitClass(card.suit)];
  if (onClick) classes.push("card--clickable");
  if (dimmed) classes.push("card--dimmed");
  const className = classes.join(" ");
  const face = (
    <>
      <span className="card__rank">{rankLabel(card.rank)}</span>
      <span className="card__suit">
        <SuitIcon suit={card.suit} />
      </span>
    </>
  );

  if (onClick) {
    return (
      <button type="button" className={className} onClick={onClick} aria-label={cardName(card)}>
        {face}
      </button>
    );
  }
  return (
    <div className={className} role="img" aria-label={cardName(card)}>
      {face}
    </div>
  );
}
