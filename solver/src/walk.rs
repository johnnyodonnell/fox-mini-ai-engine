//! One pass over the rest of a round, for every hand of both players at once.
//!
//! This is CFR+ (counterfactual regret minimization), the method behind the strongest
//! poker bots. In each pass a player finds out what every move would have been worth
//! against the way the other one plays now. Moves that would have done better than what the
//! player did build up regret, and the next pass plays each move in proportion to its
//! regret. How both play averaged over all the passes comes closer and closer to perfect
//! play.

use crate::cards::Deck;
use crate::last_two;
use crate::play::{moves, symmetrize, Move, Position};
use crate::Game;
use std::ops::Range;

/// Sums below this count as zero, because dividing by them isn't safe.
pub const TINY: f32 = 1e-20;

/// Two numbers for every hand of every move, in the order in which a pass gets to them.
pub struct Numbers<'n> {
    /// How much better than what the player did the move would have been, in all passes.
    pub regrets: &'n mut [f32],
    /// How often the player made the move, in all passes. The bot plays by this.
    pub sums: &'n mut [f32],
}

pub struct Pairs<'n> {
    pub regrets: &'n mut [[f32; 2]],
    pub sums: &'n mut [[f32; 2]],
}

impl<'n> Numbers<'n> {
    /// Splits off the next `count` numbers.
    pub fn take(&mut self, count: usize) -> Numbers<'n> {
        Numbers {
            regrets: self.regrets.split_off_mut(..count).unwrap(),
            sums: self.sums.split_off_mut(..count).unwrap(),
        }
    }

    /// The same numbers, to go through them more than once.
    pub fn again(&mut self) -> Numbers<'_> {
        Numbers { regrets: self.regrets, sums: self.sums }
    }

    /// The numbers from here on, two by two.
    pub(crate) fn pairs(&mut self) -> Pairs<'_> {
        Pairs { regrets: self.regrets.as_chunks_mut().0, sums: self.sums.as_chunks_mut().0 }
    }
}

/// Each move with the range of its hands in a list with one item for each hand of each move.
pub fn ranges<'m, 'd>(moves: &'m [Move<'d>]) -> impl Iterator<Item = (&'m Move<'d>, Range<usize>)> {
    let mut at = 0;
    moves.iter().map(move |m| {
        at += m.hands;
        (m, at - m.hands..at)
    })
}

pub fn size(moves: &[Move]) -> usize {
    moves.iter().map(|m| m.hands).sum()
}

#[inline(always)]
pub fn positive(x: f32) -> f32 {
    if x > 0.0 {
        x
    } else {
        0.0
    }
}

pub struct Walk<'g> {
    pub game: &'g Game,
    /// How often a player makes a random move by mistake. A bot that expects the odd
    /// mistake knows how to punish it.
    pub slip: f32,
    /// How much this pass counts.
    pub weight: f32,
    /// The player whose results this pass works out.
    pub me: usize,
    pub sizes: Sizes,
    room: Vec<f32>,
}

/// How a hand plays: a move with number x is made with a chance of x * scale + even.
struct Mix<'r> {
    scale: &'r [f32],
    even: &'r [f32],
    /// The chance that it's made by mistake.
    slip: &'r [f32],
}

impl Mix<'_> {
    #[inline(always)]
    fn chance(&self, hand: usize, number: f32) -> f32 {
        number * self.scale[hand] + self.even[hand]
    }
}

impl<'g> Walk<'g> {
    pub fn new(game: &'g Game, slip: f32) -> Self {
        Walk { game, slip, weight: 1.0, me: 0, sizes: Sizes::new(), room: vec![0.0; 1 << 16] }
    }

    /// Goes through the rest of the round. `reach` says how often the other player gets
    /// here with each hand. `values` is filled with what each hand of `me` gets from here
    /// on, added up over the other player's hands.
    ///
    /// SOLVE: play by the regrets, and update them. Otherwise `me` answers the other
    /// player's sums as well as possible, and nothing is changed.
    pub fn run<const SOLVE: bool>(&mut self, pos: &Position, reach: &[f32], values: &mut [f32], numbers: &mut Numbers) {
        let mut room = std::mem::take(&mut self.room);
        self.go::<SOLVE>(pos, reach, values, numbers, &mut room);
        self.room = room;
    }

    fn go<const SOLVE: bool>(
        &mut self,
        pos: &Position,
        reach: &[f32],
        values: &mut [f32],
        numbers: &mut Numbers,
        room: &mut [f32],
    ) {
        let deck = &self.game.deck;
        if reach.iter().all(|&r| r == 0.0) {
            numbers.take(self.sizes.of(deck, pos));
            values.fill(0.0);
            return;
        }
        if pos.left == 1 && pos.led.is_none() {
            return self.last_trick(pos, reach, values);
        }
        if is_last_two(pos) {
            return self.last_two::<SOLVE>(pos, reach, values, numbers);
        }

        let moves = moves(deck, pos);
        let size = size(&moves);
        let mut own = numbers.take(size);
        let (by_move, room) = room.split_at_mut(size);
        if pos.player() == self.me {
            for (m, range) in ranges(&moves) {
                let (next_reach, room) = room.split_at_mut(m.others);
                m.each_other(|after, before| next_reach[after] = reach[before]);
                self.go::<SOLVE>(&m.next, next_reach, &mut by_move[range], numbers, room);
            }
            self.choose::<SOLVE>(&moves, &mut own, by_move, values, room);
            if SOLVE && pos.symmetric {
                symmetrize(deck, self.me, &moves, own.regrets);
            }
        } else {
            self.spread::<SOLVE>(&moves, &mut own, reach, by_move, room);
            values.fill(0.0);
            for (m, range) in ranges(&moves) {
                let (next_values, room) = room.split_at_mut(m.others);
                self.go::<SOLVE>(&m.next, &by_move[range], next_values, numbers, room);
                m.each_other(|after, before| values[before] += next_values[after]);
            }
        }
    }

    /// The other player moves: how often each hand makes each move.
    pub fn spread<const SOLVE: bool>(
        &self,
        moves: &[Move],
        own: &mut Numbers,
        reach: &[f32],
        by_move: &mut [f32],
        room: &mut [f32],
    ) {
        let numbers = if SOLVE { &*own.regrets } else { &*own.sums };
        let slip = if SOLVE { self.slip } else { 0.0 };
        let mix = mix(moves, numbers, reach.len(), slip, room);
        for (m, range) in ranges(moves) {
            let (numbers, sums) = if SOLVE {
                (&own.regrets[range.clone()], Some(&mut own.sums[range.clone()]))
            } else {
                (&own.sums[range.clone()], None)
            };
            let next = &mut by_move[range];
            m.each_hand(|after, before| {
                let chance = mix.chance(before, numbers[after]);
                next[after] = reach[before] * (chance * (1.0 - slip) + mix.slip[before]);
            });
            if let Some(sums) = sums {
                m.each_hand(|after, before| {
                    sums[after] += self.weight * reach[before] * mix.chance(before, numbers[after]);
                });
            }
        }
    }

    /// `me` moves: what each hand gets, given what it gets after each move.
    pub fn choose<const SOLVE: bool>(
        &self,
        moves: &[Move],
        own: &mut Numbers,
        by_move: &[f32],
        values: &mut [f32],
        room: &mut [f32],
    ) {
        if !SOLVE {
            values.fill(f32::NEG_INFINITY);
            for (m, range) in ranges(moves) {
                let results = &by_move[range];
                m.each_hand(|after, before| {
                    if results[after] > values[before] {
                        values[before] = results[after];
                    }
                });
            }
            // A hand has no moves if it leaves the other player without a possible hand.
            values.iter_mut().filter(|value| **value == f32::NEG_INFINITY).for_each(|value| *value = 0.0);
            return;
        }
        let (slips, room) = room.split_at_mut(values.len());
        let mix = mix(moves, own.regrets, values.len(), self.slip, room);
        values.fill(0.0);
        slips.fill(0.0);
        for (m, range) in ranges(moves) {
            let (results, regrets) = (&by_move[range.clone()], &own.regrets[range]);
            m.each_hand(|after, before| {
                values[before] += mix.chance(before, regrets[after]) * results[after];
                slips[before] += mix.slip[before] * results[after];
            });
        }
        for (m, range) in ranges(moves) {
            let (results, regrets) = (&by_move[range.clone()], &mut own.regrets[range]);
            m.each_hand(|after, before| {
                regrets[after] = positive(regrets[after] + results[after] - values[before]);
            });
        }
        for (value, slip) in values.iter_mut().zip(slips) {
            *value = *value * (1.0 - self.slip) + *slip;
        }
    }

    /// What `me` gets if player 0 wins this many tricks.
    pub(crate) fn points(&self, won: usize) -> f32 {
        let points = self.game.points[won];
        if self.me == 0 {
            points
        } else {
            -points
        }
    }

    /// One card each. The full game never gets here, because `last_two` covers it.
    fn last_trick(&self, pos: &Position, reach: &[f32], values: &mut [f32]) {
        let deck = &self.game.deck;
        let leader = pos.leader as usize;
        let card = |player: usize, number: usize| pos.hands[player].hand(deck, number).trailing_zeros() as u8;
        for (i, value) in values.iter_mut().enumerate() {
            let mine = card(self.me, i);
            *value = 0.0;
            for (j, reach) in reach.iter().enumerate() {
                let theirs = card(1 - self.me, j);
                if mine != theirs {
                    let (led, answer) = if self.me == leader { (mine, theirs) } else { (theirs, mine) };
                    let winner = if deck.lead_wins(led, answer, pos.trump) { leader } else { 1 - leader };
                    *value += reach * self.points(pos.won as usize + (winner == 0) as usize);
                }
            }
        }
    }
}

fn mix<'r>(moves: &[Move], numbers: &[f32], hands: usize, slip: f32, room: &'r mut [f32]) -> Mix<'r> {
    let (scale, room) = room.split_at_mut(hands);
    let (even, room) = room.split_at_mut(hands);
    let slips = &mut room[..hands];
    // First the total of the numbers and how many moves there are.
    scale.fill(0.0);
    even.fill(0.0);
    for (m, range) in ranges(moves) {
        let numbers = &numbers[range];
        m.each_hand(|after, before| {
            scale[before] += numbers[after];
            even[before] += 1.0;
        });
    }
    for ((scale, even), slips) in scale.iter_mut().zip(even.iter_mut()).zip(slips.iter_mut()) {
        let each = if *even > 0.0 { 1.0 / *even } else { 0.0 };
        *slips = slip * each;
        (*scale, *even) = if *scale > TINY { (1.0 / *scale, 0.0) } else { (0.0, each) };
    }
    Mix { scale, even, slip: slips }
}

/// Whether `last_two` takes over here. It doesn't treat hands that mirror each other alike,
/// which only matters in games smaller than the real one.
pub fn is_last_two(pos: &Position) -> bool {
    pos.left == 2 && pos.led.is_none() && !pos.symmetric
}

/// How many numbers a pass needs from a position on. Remembers what it has worked out.
pub struct Sizes {
    known: Vec<(u64, usize)>,
}

impl Sizes {
    const BITS: u32 = 16;

    pub fn new() -> Self {
        Sizes { known: vec![(u64::MAX, 0); 1 << Self::BITS] }
    }

    pub fn of(&mut self, deck: &Deck, pos: &Position) -> usize {
        if pos.left == 1 && pos.led.is_none() {
            return 0;
        }
        if is_last_two(pos) {
            return last_two::size(deck, pos);
        }
        let key = key(pos);
        let slot = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - Self::BITS)) as usize;
        if self.known[slot].0 != key {
            let moves = moves(deck, pos);
            let size = size(&moves) + moves.iter().map(|m| self.of(deck, &m.next)).sum::<usize>();
            self.known[slot] = (key, size);
        }
        self.known[slot].1
    }
}

/// Everything about a position that decides its size.
fn key(pos: &Position) -> u64 {
    let place = |known: u16| if known == 0 { 0 } else { known.trailing_zeros() as u64 + 1 };
    let [a, b] = &pos.hands;
    let parts = [
        (a.open as u64, 15),
        (b.open as u64, 15),
        (place(a.known), 4),
        (place(b.known), 4),
        (pos.led.map_or(0, |card| card as u64 + 1), 4),
        (pos.trump as u64, 2),
        (pos.leader as u64, 1),
        (pos.left as u64, 3),
        (pos.symmetric as u64, 1),
    ];
    parts.iter().fold(0, |key, &(part, bits)| key << bits | part)
}
