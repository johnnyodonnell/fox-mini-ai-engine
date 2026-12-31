import type { Card, Rank, Suit } from "../engine/game.ts";

const RANK_NAMES: Record<Rank, string> = { 10: "10", 11: "jack", 12: "queen", 13: "king", 14: "ace" };
const SUIT_NAMES: Record<Suit, string> = { h: "hearts", s: "spades", d: "diamonds" };

// What a screen reader says, e.g. "ace of hearts".
export function cardName({ rank, suit }: Card): string {
  return `${RANK_NAMES[rank]} of ${SUIT_NAMES[suit]}`;
}

export function suitClass(suit: Suit): string {
  return suit === "s" ? "suit--black" : "suit--red";
}
