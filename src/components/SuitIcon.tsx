import type { Suit } from "../engine/game.ts";

const PATHS: Record<Suit, string> = {
  h: "M12 21.4C5.6 16.1 2 12.6 2 8.4 2 5.3 4.4 3 7.3 3c1.9 0 3.7 1 4.7 2.7C13 4 14.8 3 16.7 3 19.6 3 22 5.3 22 8.4c0 4.2-3.6 7.7-10 13z",
  s: "M12 2C8.2 6.6 2.8 9.8 2.8 14.2c0 2.6 2 4.5 4.4 4.5 1.6 0 3-.8 3.8-2.1-.1 2.1-.9 3.9-2.6 5.4h7.2c-1.7-1.5-2.5-3.3-2.6-5.4.8 1.3 2.2 2.1 3.8 2.1 2.4 0 4.4-1.9 4.4-4.5C21.2 9.8 15.8 6.6 12 2z",
  d: "M12 1.5c2.1 4 4.7 7.4 8 10.5-3.3 3.1-5.9 6.5-8 10.5-2.1-4-4.7-7.4-8-10.5 3.3-3.1 5.9-6.5 8-10.5z",
};

// Drawn, like fox-lite's suits, so it looks the same in every browser. It takes the
// size and the color of the text around it.
export default function SuitIcon({ suit }: { suit: Suit }) {
  return (
    <svg viewBox="0 0 24 24" width="1em" height="1em" fill="currentColor" aria-hidden="true">
      <path d={PATHS[suit]} />
    </svg>
  );
}
