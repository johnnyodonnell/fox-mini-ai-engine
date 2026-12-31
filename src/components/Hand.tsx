import type { Card as CardType } from "../engine/game.ts";
import Card from "./Card.tsx";

interface HandProps {
  cards: CardType[];
  // The cards you can click now, to swap or to play. The rest are dimmed. Null when
  // it isn't your turn, which greys out and locks the whole hand.
  clickable: Set<string> | null;
  onPick: (card: CardType) => void;
}

export default function Hand({ cards, clickable, onPick }: HandProps) {
  return (
    <div className={clickable ? "hand" : "hand hand--locked"}>
      {cards.map((card) => {
        const canPick = clickable?.has(card.id) ?? false;
        return (
          <Card
            key={card.id}
            card={card}
            onClick={canPick ? () => onPick(card) : undefined}
            dimmed={clickable !== null && !canPick}
          />
        );
      })}
    </div>
  );
}
