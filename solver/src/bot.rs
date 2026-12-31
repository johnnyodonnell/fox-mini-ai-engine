//! The Hard bot: how often it makes each move with its hand, given the round so far.
//!
//! The swaps and trick 1 come from its table. As soon as trick 1 is over, it solves the
//! rest of the round.

use crate::book::Book;
use crate::cards::{Cards, Deck};
use crate::last_two;
use crate::live;
use crate::play::{moves, Position};
use crate::start::Next;
use crate::walk::{is_last_two, ranges, size, Sizes, Walk, TINY};
use crate::Game;

pub struct Bot<'g> {
    walk: Walk<'g>,
    book: Book<'g>,
    /// The end of the start that the rest of the round was solved from, and the solution.
    solved: Option<(usize, Vec<f32>)>,
}

/// Where a round is.
enum Place<'a> {
    Start(usize),
    /// Past this end of the start, with the cards played since.
    Rest(usize, &'a [u8]),
}

impl<'g> Bot<'g> {
    /// `table` is the file for the rank of the card that was turned face up in the deal and
    /// for the bot's seat: 0 if it leads the first trick, and 1 if it deals.
    pub fn new(game: &'g Game, table: &[u8]) -> Self {
        Bot { walk: Walk::new(game, live::SLIP), book: Book::read(game, table), solved: None }
    }

    /// The chance of each card, and of a pass (15), for the bot's hand.
    ///
    /// `history` is what both players have done, in order: the card that each put down in
    /// the swap, or a pass, and then every card played. Suit 0 is the suit of the card that
    /// was turned face up in the deal, and suit 1 the first of the other two to be seen.
    pub fn chances(&mut self, history: &[u8], hand: Cards) -> [f32; 16] {
        let mut chances = [0.0; 16];
        if hand.count_ones() == 1 {
            chances[hand.trailing_zeros() as usize] = 1.0;
            return chances;
        }
        self.prepare(history);
        let game = self.walk.game;
        let options = match self.find(history) {
            Place::Start(node) => self.book.chances(&game.deck, &self.book.start.nodes[node], hand),
            Place::Rest(end, played) => {
                let (_, sums) = self.solved.as_ref().unwrap();
                look_up(&game.deck, &mut self.walk.sizes, &self.book.start.ends[end], sums, played, hand)
            }
        };
        let total: f32 = options.iter().map(|(_, often)| often).sum();
        // The total can be zero, about once in 600,000 rounds: the table rounds hands that
        // mirror each other separately, so one of them can end up where the other never does.
        for &(card, often) in &options {
            chances[card as usize] = if total > TINY { often / total } else { 1.0 / options.len() as f32 };
        }
        chances
    }

    /// Solves the rest of the round, if trick 1 is over and it hasn't been done yet.
    pub fn prepare(&mut self, history: &[u8]) {
        let Place::Rest(end, _) = self.find(history) else { return };
        if self.solved.as_ref().is_some_and(|(solved, _)| *solved == end) {
            return;
        }
        let (pos, reach, worth) = (&self.book.start.ends[end], &self.book.reach[end], self.book.worth(end));
        let sums = live::solve(&mut self.walk, pos, self.book.seat, reach, &worth, live::PASSES);
        self.solved = Some((end, sums));
    }

    fn find<'a>(&self, history: &'a [u8]) -> Place<'a> {
        let start = &self.book.start;
        let mut node = 0;
        for (i, &card) in history.iter().enumerate() {
            let choice = start.nodes[node].moves.iter().position(|m| m.card == card).expect("not a legal move");
            match start.nodes[node].next[choice] {
                Next::Node(next) => node = next,
                Next::End(end) => return Place::Rest(end, &history[i + 1..]),
                Next::Mirror(_) => panic!("the first plain suit to be seen has to be suit 1"),
            }
        }
        Place::Start(node)
    }
}

/// What a hand can play after `played`, and how often it does, from the sums of a solution
/// that begins at `pos`.
fn look_up(
    deck: &Deck,
    sizes: &mut Sizes,
    pos: &Position,
    mut sums: &[f32],
    played: &[u8],
    hand: Cards,
) -> Vec<(u8, f32)> {
    let mut pos = *pos;
    for &card in played {
        if is_last_two(&pos) {
            return last_two::chances(deck, &pos, Some(card), hand, sums).to_vec();
        }
        let moves = moves(deck, &pos);
        sums = &sums[size(&moves)..];
        for m in moves.iter().take_while(|m| m.card != card) {
            sums = &sums[sizes.of(deck, &m.next)..];
        }
        pos = moves.iter().find(|m| m.card == card).expect("not a legal move").next;
    }
    if is_last_two(&pos) {
        return last_two::chances(deck, &pos, None, hand, sums).to_vec();
    }
    let moves = moves(deck, &pos);
    let options = ranges(&moves).filter_map(|(m, range)| {
        let number = m.number(deck, pos.player(), hand)?;
        Some((m.card, sums[range][number]))
    });
    options.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::each;
    use crate::start::Start;
    use crate::walk::Numbers;

    /// Numbers from 0 to 1 (xorshift), the same ones every time.
    struct Random(u64);

    impl Random {
        fn list(&mut self, len: usize) -> Vec<f32> {
            let mut next = || {
                self.0 ^= self.0 << 13;
                self.0 ^= self.0 >> 7;
                self.0 ^= self.0 << 17;
                (self.0 >> 40) as f32 / (1u64 << 24) as f32
            };
            (0..len).map(|_| next()).collect()
        }
    }

    /// Works out what a hand can get at best, one card at a time, with nothing but the
    /// rules and `look_up`.
    struct Plain<'a> {
        game: &'a Game,
        first: &'a Position,
        sums: &'a [f32],
        me: usize,
        sizes: Sizes,
        played: Vec<u8>,
    }

    impl Plain<'_> {
        /// `others` are the hands that the other player can have, and how often.
        fn best(&mut self, hand: Cards, others: &[(Cards, f32)], leader: usize, won: usize) -> f32 {
            let deck = &self.game.deck;
            let led = if self.played.len() % 2 == 1 { self.played.last().copied() } else { None };
            if hand == 0 && led.is_none() {
                let points = if self.me == 0 { self.game.points[won] } else { -self.game.points[won] };
                return others.iter().map(|(_, often)| often * points).sum();
            }
            let legal = |hand: Cards| match led.map_or(0, |led| hand & deck.suit_cards(deck.suit(led))) {
                0 => hand,
                follow => follow,
            };
            if (leader == self.me) == led.is_none() {
                let results = each(legal(hand)).map(|card| self.play(card, hand & !(1 << card), others, leader, won));
                return results.fold(f32::NEG_INFINITY, f32::max);
            }
            let mut by_card = vec![Vec::new(); deck.cards];
            for &(other, often) in others {
                let mut options = vec![(other.trailing_zeros() as u8, 1.0)];
                if other.count_ones() > 1 {
                    options = look_up(deck, &mut self.sizes, self.first, self.sums, &self.played, other);
                }
                let total: f32 = options.iter().map(|(_, chance)| chance).sum();
                for (card, chance) in options {
                    assert!(chance == 0.0 || legal(other) >> card & 1 == 1);
                    by_card[card as usize].push((other & !(1 << card), often * chance / total));
                }
            }
            let cards = (0..deck.cards as u8).zip(&by_card).filter(|(_, others)| !others.is_empty());
            cards.map(|(card, others)| self.play(card, hand, others, leader, won)).sum()
        }

        fn play(&mut self, card: u8, hand: Cards, others: &[(Cards, f32)], leader: usize, won: usize) -> f32 {
            let led = if self.played.len() % 2 == 1 { self.played.last().copied() } else { None };
            let (mut leader, mut won) = (leader, won);
            if let Some(led) = led {
                if !self.game.deck.lead_wins(led, card, self.first.trump) {
                    leader = 1 - leader;
                }
                won += (leader == 0) as usize;
            }
            self.played.push(card);
            let value = self.best(hand, others, leader, won);
            self.played.pop();
            value
        }
    }

    /// Random play for every hand from some ends of a small game, and the best answer to
    /// it: a pass over all hands at once has to find the same as going card by card. So the
    /// pass gets the rules right, and `look_up` finds the numbers that the pass uses.
    #[test]
    fn a_pass_agrees_with_playing_card_by_card() {
        let game = Game::with(4, 4, &[6.0, 1.0, 3.0, 6.0, 0.0]);
        let deck = &game.deck;
        let mut random = Random(1);
        let mut compared = 0;
        for rank in 0..4 {
            let start = Start::new(&game, rank);
            for first in start.ends.iter().step_by(37) {
                let hands =
                    first.hands.map(|hands| (0..hands.len(deck)).map(|i| hands.hand(deck, i)).collect::<Vec<_>>());
                let mut walk = Walk::new(&game, 0.0);
                let size = walk.sizes.of(deck, first);
                let (mut regrets, mut sums) = (random.list(size), random.list(size));
                for me in [0, 1] {
                    walk.me = me;
                    let reach = random.list(hands[1 - me].len());
                    let mut values = vec![0.0; hands[me].len()];
                    let mut numbers = Numbers { regrets: &mut regrets, sums: &mut sums };
                    walk.run::<false>(first, &reach, &mut values, &mut numbers);
                    let mut plain =
                        Plain { game: &game, first, sums: &sums, me, sizes: Sizes::new(), played: Vec::new() };
                    for (&hand, value) in hands[me].iter().zip(&values).step_by(5) {
                        let others = hands[1 - me].iter().copied().zip(reach.iter().copied());
                        let others: Vec<_> = others.filter(|(other, _)| other & hand == 0).collect();
                        let expected = plain.best(hand, &others, first.leader as usize, first.won as usize);
                        assert!((value - expected).abs() < 1e-3, "{value} is not {expected}");
                        compared += 1;
                    }
                }
            }
        }
        assert!(compared > 1000, "{compared}");
    }
}
