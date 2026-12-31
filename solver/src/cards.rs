//! Cards, and sets of cards as numbers.
//!
//! A card is a number: suit * ranks + rank, where rank 0 is the lowest (the 10). Suit 0 is
//! the suit of the card that was turned face up in the deal. The other two are the plain
//! suits: until one of their cards is seen, swapping them changes nothing.

/// A set of cards, one bit each.
pub type Cards = u16;

pub const SUITS: usize = 3;
/// Stands in for a card when a player doesn't swap.
pub const PASS: u8 = 15;
/// The biggest hand, and with it the most tricks in a round.
pub const MAX_HAND: usize = 5;
const MAX_CARDS: usize = 15;

/// The cards in `set`, lowest number first.
pub fn each(mut set: Cards) -> impl Iterator<Item = u8> {
    std::iter::from_fn(move || {
        if set == 0 {
            return None;
        }
        let card = set.trailing_zeros() as u8;
        set &= set - 1;
        Some(card)
    })
}

/// How many cards of `set` come before `card`.
pub fn below(set: Cards, card: u8) -> usize {
    (set & ((1 << card) - 1)).count_ones() as usize
}

/// Three suits of `ranks` cards, and the numbering of hands.
///
/// The ways to pick k cards out of n are numbered in the order of their bit masks. That
/// order has a handy property: the picks from the first n cards come before all others, so
/// a pick has the same number whatever n is.
pub struct Deck {
    pub ranks: usize,
    pub cards: usize,
    /// A pass counts as suit 0, because it shows nothing of the plain suits.
    suits: [u8; MAX_CARDS + 1],
    choose: [[usize; MAX_HAND + 1]; MAX_CARDS + 1],
    /// picks[k][number] is a pick of k cards.
    picks: Vec<Vec<Cards>>,
    /// The number of a pick, by its mask.
    numbers: Vec<u16>,
    with: Vec<Vec<u16>>,
    without: Vec<Vec<u16>>,
}

impl Deck {
    pub fn new(ranks: usize) -> Deck {
        let cards = SUITS * ranks;
        assert!(cards <= MAX_CARDS);
        let mut choose = [[0; MAX_HAND + 1]; MAX_CARDS + 1];
        for n in 0..=MAX_CARDS {
            choose[n][0] = 1;
            for k in 1..=MAX_HAND.min(n) {
                choose[n][k] = choose[n - 1][k - 1] + choose[n - 1][k];
            }
        }
        let mut picks = vec![Vec::new(); MAX_HAND + 1];
        let mut numbers = vec![0; 1 << cards];
        for mask in 0..1usize << cards {
            let k = mask.count_ones() as usize;
            if k <= MAX_HAND {
                numbers[mask] = picks[k].len() as u16;
                picks[k].push(mask as Cards);
            }
        }

        // A pick with `size` empty places made for more cards, from place `at` on.
        let spread = |mask: usize, at: usize, size: usize| {
            let low = mask & ((1 << at) - 1);
            low | (mask >> at) << (at + size)
        };
        let mut with = vec![Vec::new(); with_index(cards, 0, 0)];
        let mut without = vec![Vec::new(); without_index(cards, 0, 0, 0)];
        for n in 1..cards {
            for k in 0..=MAX_HAND.min(n) {
                for at in 0..n {
                    if k > 0 {
                        with[with_index(n, k, at)] = (0..choose[n - 1][k - 1])
                            .map(|i| numbers[spread(picks[k - 1][i] as usize, at, 1) | 1 << at])
                            .collect();
                    }
                    for size in 1..=ranks.min(n - at) {
                        without[without_index(n, k, at, size)] =
                            (0..choose[n - size][k]).map(|i| numbers[spread(picks[k][i] as usize, at, size)]).collect();
                    }
                }
            }
        }

        let mut suits = [0; MAX_CARDS + 1];
        for card in 0..cards {
            suits[card] = (card / ranks) as u8;
        }
        Deck { ranks, cards, suits, choose, picks, numbers, with, without }
    }

    pub fn suit(&self, card: u8) -> u8 {
        self.suits[card as usize]
    }

    pub fn suit_cards(&self, suit: u8) -> Cards {
        ((1 << self.ranks) - 1) << (self.ranks * suit as usize)
    }

    pub fn all(&self) -> Cards {
        ((1u32 << self.cards) - 1) as Cards
    }

    /// Whether the card that was led wins the trick.
    pub fn lead_wins(&self, led: u8, answer: u8, trump: u8) -> bool {
        if self.suit(led) == self.suit(answer) {
            led > answer
        } else {
            self.suit(answer) != trump
        }
    }

    /// The same card or cards with the two plain suits swapped.
    pub fn mirror_card(&self, card: u8) -> u8 {
        match self.suit(card) {
            0 => card,
            1 => card + self.ranks as u8,
            _ => card - self.ranks as u8,
        }
    }

    pub fn mirror(&self, set: Cards) -> Cards {
        let r = self.ranks;
        let (one, two) = (set & self.suit_cards(1), set & self.suit_cards(2));
        set & self.suit_cards(0) | one << r | two >> r
    }

    /// In how many ways k of n cards can be picked.
    pub fn choose(&self, n: usize, k: usize) -> usize {
        self.choose[n][k]
    }

    /// The pick of k cards out of `from` with this number, and back.
    pub fn pick(&self, from: Cards, k: usize, number: usize) -> Cards {
        let mut picked = 0;
        let mut places = self.picks[k][number];
        for card in each(from) {
            picked |= (places & 1) << card;
            places >>= 1;
        }
        picked
    }

    pub fn number(&self, from: Cards, pick: Cards) -> usize {
        let mut places = 0;
        for (place, card) in each(from).enumerate() {
            places |= (pick >> card & 1) << place;
        }
        self.numbers[places as usize] as usize
    }

    /// The picks of k from n cards that contain the card at place `at`: for the number of
    /// each pick of the other k - 1 cards, the number of the whole pick.
    pub fn with(&self, n: usize, k: usize, at: usize) -> &[u16] {
        &self.with[with_index(n, k, at)]
    }

    /// The picks of k from n cards that contain none of the `size` cards from place `at` on:
    /// for the number of each pick from the cards that are left, its number among all n.
    pub fn without(&self, n: usize, k: usize, at: usize, size: usize) -> &[u16] {
        &self.without[without_index(n, k, at, size)]
    }
}

fn with_index(n: usize, k: usize, at: usize) -> usize {
    (n * (MAX_HAND + 1) + k) * MAX_CARDS + at
}

fn without_index(n: usize, k: usize, at: usize, size: usize) -> usize {
    with_index(n, k, at) * (MAX_HAND + 1) + size
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pick_keeps_its_number() {
        let deck = Deck::new(5);
        let from: Cards = 0b101_1101_1110_0110;
        for k in 0..=MAX_HAND {
            for number in 0..deck.choose(from.count_ones() as usize, k) {
                let pick = deck.pick(from, k, number);
                assert_eq!(pick & !from, 0);
                assert_eq!(pick.count_ones() as usize, k);
                assert_eq!(deck.number(from, pick), number);
            }
        }
    }

    #[test]
    fn the_maps_agree_with_the_numbers() {
        let deck = Deck::new(5);
        let from: Cards = 0b11_0110_1101_1011;
        let n = from.count_ones() as usize;
        for card in each(from) {
            let at = below(from, card);
            let rest = from & !(1 << card);
            for k in 1..=MAX_HAND {
                for (i, &number) in deck.with(n, k, at).iter().enumerate() {
                    let pick = deck.pick(rest, k - 1, i) | 1 << card;
                    assert_eq!(deck.number(from, pick), number as usize);
                }
                for (i, &number) in deck.without(n, k, at, 1).iter().enumerate() {
                    assert_eq!(deck.number(from, deck.pick(rest, k, i)), number as usize);
                }
            }
        }
    }

    #[test]
    fn mirroring_swaps_the_plain_suits() {
        let deck = Deck::new(5);
        assert_eq!(deck.mirror(0b00001_00110_01000), 0b00110_00001_01000);
        for card in 0..15 {
            assert_eq!(deck.mirror(1 << card), 1 << deck.mirror_card(card));
        }
        assert_eq!(deck.mirror_card(PASS), PASS);
    }
}
