//! The last two tricks, written out by hand, because nearly all the work is here.
//!
//! The leader leads `c` and keeps `z`, and the other player answers `d` and keeps `y`.
//! Then whoever won leads the card they kept. At most 8 cards can still be in the two
//! hands, so they are numbered 0 to 7 here, by their places among those cards.
//!
//! Only two decisions have a choice: which of two cards to lead, and which of two to answer
//! if both or neither follow suit. Each has two numbers for every hand: first those of the
//! leads, then for each card that can be led those of its answers.

use crate::cards::{each, Cards, Deck, SUITS};
use crate::play::{Hands, Position};
use crate::walk::{positive, Numbers, Walk, TINY};

const PLACES: usize = 8;
type Grid = [[f32; PLACES]; PLACES];

/// Who beats whom, for one number of cards in each suit and one trump suit.
struct Shape {
    /// wins[c][d]: whether c wins if it is led and d is the answer.
    wins: [[u8; PLACES]; PLACES],
    /// last[w][z][y]: 1 if the leader of the first of the two tricks wins the last one,
    /// after losing (w = 0) or winning (w = 1) the first.
    last: [Grid; 2],
    /// 1 where z and y are different cards.
    apart: Grid,
}

pub struct Shapes(Vec<Shape>);

impl Shapes {
    pub fn new() -> Shapes {
        let mut shapes = Vec::new();
        for index in 0..(PLACES + 1).pow(3) * SUITS {
            let (counts, trump) = (index / SUITS, index % SUITS);
            let counts = [counts / 81, counts / 9 % 9, counts % 9];
            let suits: Vec<usize> = (0..SUITS).flat_map(|suit| vec![suit; counts[suit]]).collect();
            let mut shape = Shape { wins: Default::default(), last: Default::default(), apart: Default::default() };
            if suits.len() <= PLACES {
                for c in 0..suits.len() {
                    for d in 0..suits.len() {
                        let wins = if suits[c] == suits[d] { c > d } else { suits[d] != trump };
                        shape.wins[c][d] = wins as u8;
                        if c != d {
                            shape.apart[c][d] = 1.0;
                            shape.last[1][c][d] = wins as u8 as f32;
                            shape.last[0][d][c] = !wins as u8 as f32;
                        }
                    }
                }
            }
            shapes.push(shape);
        }
        Shapes(shapes)
    }

    fn of(&self, counts: [usize; SUITS], trump: u8) -> &Shape {
        &self.0[((counts[0] * 9 + counts[1]) * 9 + counts[2]) * SUITS + trump as usize]
    }
}

/// A player's hands of two cards, in the order of their numbers.
struct Pairs {
    len: usize,
    list: [[u8; 2]; 28],
}

impl Pairs {
    fn new(hands: &Hands, places: &[u8; 16]) -> Pairs {
        let mut pairs = Pairs { len: 0, list: [[0; 2]; 28] };
        let mut open = [0; PLACES];
        let mut count = 0;
        for card in each(hands.open) {
            open[count] = places[card as usize];
            count += 1;
        }
        let mut push = |pair| {
            pairs.list[pairs.len] = pair;
            pairs.len += 1;
        };
        if hands.known != 0 {
            let known = places[hands.known.trailing_zeros() as usize];
            open[..count].iter().for_each(|&other| push([known, other]));
        } else {
            for high in 1..count {
                open[..high].iter().for_each(|&low| push([low, open[high]]));
            }
        }
        pairs
    }

    fn list(&self) -> &[[u8; 2]] {
        &self.list[..self.len]
    }
}

/// The chance of each of two choices.
#[inline(always)]
fn mix(numbers: &[f32; 2]) -> [f32; 2] {
    let total = numbers[0] + numbers[1];
    if total > TINY {
        [numbers[0] / total, numbers[1] / total]
    } else {
        [0.5; 2]
    }
}

#[inline(always)]
fn update(regrets: &mut [f32; 2], a: f32, b: f32, value: f32) {
    regrets[0] = positive(regrets[0] + a - value);
    regrets[1] = positive(regrets[1] + b - value);
}

impl Walk<'_> {
    pub(crate) fn last_two<const SOLVE: bool>(
        &mut self,
        pos: &Position,
        reach: &[f32],
        values: &mut [f32],
        numbers: &mut Numbers,
    ) {
        let deck = &self.game.deck;
        let leader = pos.leader as usize;
        let [leads, answers] = [&pos.hands[leader], &pos.hands[1 - leader]];
        let cards = leads.cards() | answers.cards();
        let mut places = [0; 16];
        let mut suits = [0; PLACES];
        let mut counts = [0; SUITS];
        for (place, card) in each(cards).enumerate() {
            places[card as usize] = place as u8;
            suits[place & 7] = deck.suit(card);
            counts[deck.suit(card) as usize] += 1;
        }
        let shape = self.game.shapes.of(counts, pos.trump);
        let (lead_pairs, answer_pairs) = (Pairs::new(leads, &places), Pairs::new(answers, &places));
        let (lead_pairs, answer_pairs) = (lead_pairs.list(), answer_pairs.list());

        // What `me` gets, by who wins the first of the two tricks and by the cards kept.
        let points = |first: usize, last: usize| {
            let won = if leader == 0 { first + last } else { 2 - first - last };
            self.points(pos.won as usize + won)
        };
        let mut grids = [[[0.0; PLACES]; PLACES]; 2];
        for (w, grid) in grids.iter_mut().enumerate() {
            let (lost, extra) = (points(w, 0), points(w, 1) - points(w, 0));
            for z in 0..PLACES {
                for y in 0..PLACES {
                    grid[z][y] = lost * shape.apart[z][y] + extra * shape.last[w][z][y];
                }
            }
        }

        let slip = if SOLVE { self.slip } else { 0.0 };
        let (steady, slip) = (1.0 - slip, slip / 2.0);
        let lead_numbers = numbers.take(2 * lead_pairs.len());
        let lead_regrets = lead_numbers.regrets.as_chunks_mut::<2>().0;
        let lead_sums = lead_numbers.sums.as_chunks_mut::<2>().0;

        if self.me != leader {
            // How often the leader leads c and keeps z.
            let mut led = [[0.0; PLACES]; PLACES];
            for (h, &[a, b]) in lead_pairs.iter().enumerate() {
                let chances = mix(if SOLVE { &lead_regrets[h] } else { &lead_sums[h] });
                if SOLVE {
                    lead_sums[h][0] += self.weight * reach[h] * chances[0];
                    lead_sums[h][1] += self.weight * reach[h] * chances[1];
                }
                led[a as usize & 7][b as usize & 7] = reach[h] * (steady * chances[0] + slip);
                led[b as usize & 7][a as usize & 7] = reach[h] * (steady * chances[1] + slip);
            }
            values.fill(0.0);
            for card in each(leads.cards()) {
                let c = places[card as usize] as usize & 7;
                let led = &led[c];
                let mut keep = [[0.0; PLACES]; 2];
                for (keep, grid) in keep.iter_mut().zip(&grids) {
                    for z in 0..PLACES {
                        for y in 0..PLACES {
                            keep[y] += led[z] * grid[z][y];
                        }
                    }
                }
                // Answering d and keeping y. The leader can't have kept d.
                let play = |d: usize, y: usize| {
                    let w = shape.wins[c][d] as usize & 1;
                    keep[w][y] - led[d] * grids[w][d][y]
                };
                let rest = numbers.pairs();
                let mut used = 0;
                for (value, &[a, b]) in values.iter_mut().zip(answer_pairs) {
                    let (a, b) = (a as usize & 7, b as usize & 7);
                    if a == c || b == c {
                        continue;
                    }
                    let (a_follows, b_follows) = (suits[a] == suits[c], suits[b] == suits[c]);
                    if a_follows != b_follows {
                        *value += if a_follows { play(a, b) } else { play(b, a) };
                        continue;
                    }
                    let (if_a, if_b) = (play(a, b), play(b, a));
                    if SOLVE {
                        let regrets = &mut rest.regrets[used];
                        let chances = mix(regrets);
                        let mean = chances[0] * if_a + chances[1] * if_b;
                        update(regrets, if_a, if_b, mean);
                        *value += steady * mean + slip * (if_a + if_b);
                    } else {
                        *value += if if_a > if_b { if_a } else { if_b };
                    }
                    used += 1;
                }
                numbers.take(2 * used);
            }
        } else {
            // What leading c and keeping z is worth.
            let mut worth = [[0.0; PLACES]; PLACES];
            for card in each(leads.cards()) {
                let c = places[card as usize] as usize & 7;
                // How often the other player answers d and keeps y, and the same added up
                // over the d that lose and the d that win.
                let mut answered = [[0.0; PLACES]; PLACES];
                let mut kept = [[0.0; PLACES]; 2];
                let mut used = 0;
                let rest = numbers.pairs();
                for (&reach, &[a, b]) in reach.iter().zip(answer_pairs) {
                    let (a, b) = (a as usize & 7, b as usize & 7);
                    if a == c || b == c {
                        continue;
                    }
                    let (a_follows, b_follows) = (suits[a] == suits[c], suits[b] == suits[c]);
                    let (wins_a, wins_b) = (shape.wins[c][a] as usize & 1, shape.wins[c][b] as usize & 1);
                    if a_follows != b_follows {
                        let (d, y, w) = if a_follows { (a, b, wins_a) } else { (b, a, wins_b) };
                        answered[d][y] = reach;
                        kept[w][y] += reach;
                        continue;
                    }
                    let chances = mix(if SOLVE { &rest.regrets[used] } else { &rest.sums[used] });
                    if SOLVE {
                        rest.sums[used][0] += self.weight * reach * chances[0];
                        rest.sums[used][1] += self.weight * reach * chances[1];
                    }
                    let (plays_a, plays_b) =
                        (reach * (steady * chances[0] + slip), reach * (steady * chances[1] + slip));
                    answered[a][b] = plays_a;
                    answered[b][a] = plays_b;
                    kept[wins_a][b] += plays_a;
                    kept[wins_b][a] += plays_b;
                    used += 1;
                }
                numbers.take(2 * used);
                // The other player can't have played z.
                for z in 0..PLACES {
                    let grid = &grids[shape.wins[c][z] as usize & 1];
                    let mut parts = [0.0; PLACES];
                    for y in 0..PLACES {
                        parts[y] =
                            kept[0][y] * grids[0][z][y] + kept[1][y] * grids[1][z][y] - answered[z][y] * grid[z][y];
                    }
                    worth[c][z] = sum(&parts);
                }
            }
            for ((value, regrets), &[a, b]) in values.iter_mut().zip(lead_regrets).zip(lead_pairs) {
                let (if_a, if_b) = (worth[a as usize & 7][b as usize & 7], worth[b as usize & 7][a as usize & 7]);
                if SOLVE {
                    let chances = mix(regrets);
                    let mean = chances[0] * if_a + chances[1] * if_b;
                    update(regrets, if_a, if_b, mean);
                    *value = steady * mean + slip * (if_a + if_b);
                } else {
                    *value = if if_a > if_b { if_a } else { if_b };
                }
            }
        }
    }
}

/// The sum, added up in pairs, so that it can be done four at a time.
#[inline(always)]
fn sum(x: &[f32; PLACES]) -> f32 {
    (x[0] + x[4]) + (x[1] + x[5]) + ((x[2] + x[6]) + (x[3] + x[7]))
}

/// How many numbers there are for the last two tricks.
pub fn size(deck: &Deck, pos: &Position) -> usize {
    let [leads, answers] = [&pos.hands[pos.leader as usize], &pos.hands[1 - pos.leader as usize]];
    let choices: usize = each(leads.cards()).map(|led| answers_with_choice(deck, answers, led)).sum();
    2 * (leads.len(deck) + choices)
}

/// How many hands have a choice when `led` is led.
fn answers_with_choice(deck: &Deck, answers: &Hands, led: u8) -> usize {
    let suit = deck.suit_cards(deck.suit(led));
    let count = |cards: Cards| cards.count_ones() as usize;
    let (same, rest) = (count(answers.open & suit & !(1 << led)), count(answers.open & !suit));
    match answers.known {
        0 => deck.choose(same, 2) + deck.choose(rest, 2),
        known if known & suit != 0 => same,
        _ => rest,
    }
}

/// The two cards of a hand and how often to play each, from the sums of these two tricks.
/// `led` is the card to answer. A hand that has to follow with one of its cards does so.
pub fn chances(deck: &Deck, pos: &Position, led: Option<u8>, hand: Cards, sums: &[f32]) -> [(u8, f32); 2] {
    let leader = pos.leader as usize;
    let [leads, answers] = [&pos.hands[leader], &pos.hands[1 - leader]];
    let two = |hands: &Hands| {
        let first = if hands.known != 0 { hands.known } else { hand & hand.wrapping_neg() };
        [first.trailing_zeros() as u8, (hand & !first).trailing_zeros() as u8]
    };
    let Some(led) = led else {
        let at = 2 * leads.number(deck, hand).unwrap();
        let [a, b] = two(leads);
        return [(a, sums[at]), (b, sums[at + 1])];
    };
    let [a, b] = two(answers);
    let follows = |card: u8| deck.suit(card) == deck.suit(led);
    if follows(a) != follows(b) {
        return [(a, follows(a) as u8 as f32), (b, follows(b) as u8 as f32)];
    }
    let mut at = leads.len(deck);
    for card in each(leads.cards()).take_while(|&card| card != led) {
        at += answers_with_choice(deck, answers, card);
    }
    at += (0..answers.number(deck, hand).unwrap())
        .filter(|&number| {
            let hand = answers.hand(deck, number);
            let follow = (hand & deck.suit_cards(deck.suit(led))).count_ones();
            hand >> led & 1 == 0 && follow != 1
        })
        .count();
    [(a, sums[2 * at]), (b, sums[2 * at + 1])]
}
