//! The bot's table for one rank of the face-up card and one seat: what the bot does in the
//! swaps and in trick 1, and what each hand of the other player is worth after that.
//!
//! The file starts with the rank, the seat and the lengths of the first two of its three
//! parts:
//!
//! 1. For each hand at each of the bot's decisions with a choice, one byte: which of its
//!    moves it makes, or 8 plus a bit for each of the moves that it mixes.
//! 2. For each hand that mixes, the chance of each of those moves but the last, in 64ths.
//! 3. For each end of the start, one byte for each hand of the other player: its worth, as
//!    the difference from the hand before it.
//!
//! Hands that the bot can't have at some point, because it would have played them
//! differently before, are left out there. So are the ends that it never gets to.

use crate::cards::{Cards, Deck};
use crate::live::company;
use crate::solve::Solution;
use crate::start::{Node, Start};
use crate::walk::ranges;
use crate::Game;

/// Chances are in 64ths, and those under 1% are dropped.
const WHOLE: u8 = 64;
const RARE: f32 = 0.01;
/// The most moves that a hand can have before trick 2: five swaps and a pass.
const MOVES: usize = 6;
/// Marks a hand that mixes.
const MIXED: u8 = 8;
/// A hand is worth -6 to 6 points, which is split into 250 steps.
const MOST: f32 = 6.0;
const STEPS: f32 = 250.0;

pub struct Book<'g> {
    pub start: Start<'g>,
    pub seat: usize,
    /// The chance of each move of each hand at the bot's decisions, in 64ths.
    plan: Vec<u8>,
    /// How often the bot gets to each end with each of its hands.
    pub reach: Vec<Vec<f32>>,
    /// The worth of the other player's hands at each end, in steps. Empty if the bot never
    /// gets there.
    worth: Vec<Vec<u8>>,
}

impl<'g> Book<'g> {
    /// Takes the table for one seat from a solution.
    pub fn new(solution: &mut Solution<'g>, game: &'g Game, rank: u8, seat: usize) -> Self {
        let start = Start::new(game, rank);
        let mut plan = vec![0; start.size];
        let sums = solution.start_sums();
        let reach = go_through(&start, seat, &mut plan, |places, chances| {
            round(&places.iter().map(|&at| sums[at]).collect::<Vec<_>>(), chances);
        });
        let worth = solution.each_end(1 - seat, 0.0, |walk, i, pos, numbers| {
            if !gets_there(&reach[i]) {
                return Vec::new();
            }
            let company = company(game, pos, seat, &reach[i]);
            let mut values = vec![0.0; company.len()];
            walk.run::<false>(pos, &reach[i], &mut values, numbers);
            let mut last = 0;
            let steps = values.iter().zip(company).map(|(value, company)| {
                // Impossible hands repeat the one before them, because that packs best.
                if company > 0.0 {
                    last = ((value / company + MOST) / (2.0 * MOST) * STEPS).round() as u8;
                }
                last
            });
            steps.collect()
        });
        Book { start, seat, plan, reach, worth }
    }

    /// The table as a file.
    pub fn write(&mut self, rank: u8) -> Vec<u8> {
        let (mut kinds, mut parts) = (Vec::new(), Vec::new());
        go_through(&self.start, self.seat, &mut self.plan, |_, chances| {
            let mixes = |i: &usize| chances[*i] > 0;
            let moves: Vec<usize> = (0..chances.len()).filter(mixes).collect();
            if let [only] = moves[..] {
                kinds.push(only as u8);
            } else {
                kinds.push(MIXED + moves.iter().map(|i| 1 << i).sum::<u8>());
                parts.extend(moves[1..].iter().zip(&moves).map(|(_, &i)| chances[i]));
            }
        });
        let mut file = vec![rank, self.seat as u8];
        file.extend((kinds.len() as u32).to_le_bytes());
        file.extend((parts.len() as u32).to_le_bytes());
        file.extend(kinds);
        file.extend(parts);
        for worth in &self.worth {
            let mut last = 0u8;
            for &step in worth {
                file.push(step.wrapping_sub(last));
                last = step;
            }
        }
        file
    }

    pub fn read(game: &'g Game, file: &[u8]) -> Self {
        let (rank, seat) = (file[0], file[1] as usize);
        let length = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize;
        let (kinds, rest) = file[10..].split_at(length(2));
        let (parts, worth) = rest.split_at(length(6));
        let (mut kinds, mut parts, mut steps) = (kinds.iter(), parts.iter(), worth.iter());

        let start = Start::new(game, rank);
        let mut plan = vec![0; start.size];
        let reach = go_through(&start, seat, &mut plan, |_, chances| {
            let kind = *kinds.next().unwrap();
            if kind < MIXED {
                chances[kind as usize] = WHOLE;
                return;
            }
            let mut left = WHOLE;
            let mut moves = kind - MIXED;
            while moves != 0 {
                let i = moves.trailing_zeros() as usize;
                moves &= moves - 1;
                chances[i] = if moves != 0 { *parts.next().unwrap() } else { left };
                left -= chances[i];
            }
        });
        let ends = start.ends.iter().zip(&reach);
        let worth = ends.map(|(pos, reach)| {
            let hands = if gets_there(reach) { pos.hands[1 - seat].len(&game.deck) } else { 0 };
            let mut last = 0u8;
            let next = steps.by_ref().take(hands).map(|&step| {
                last = last.wrapping_add(step);
                last
            });
            next.collect()
        });
        let worth = worth.collect();
        assert!(kinds.next().is_none() && parts.next().is_none() && steps.next().is_none());
        Book { start, seat, plan, reach, worth }
    }

    /// The chance of each move of a node, for all its hands.
    pub fn plan(&self, node: &Node) -> impl Iterator<Item = f32> + '_ {
        self.plan[node.at..].iter().map(|&chance| chance as f32 / WHOLE as f32)
    }

    /// The moves that a hand can make at a node, and how often it makes each.
    pub fn chances(&self, deck: &Deck, node: &Node, hand: Cards) -> Vec<(u8, f32)> {
        let plan = &self.plan[node.at..];
        let moves = ranges(&node.moves).filter_map(|(m, range)| {
            let number = m.number(deck, node.player, hand)?;
            Some((m.card, plan[range][number] as f32))
        });
        moves.collect()
    }

    /// What each hand of the other player is worth at an end, in points.
    pub fn worth(&self, end: usize) -> Vec<f32> {
        self.worth[end].iter().map(|&step| step as f32 / STEPS * 2.0 * MOST - MOST).collect()
    }
}

/// Whether the bot can get to a point with any hand.
pub fn gets_there(reach: &[f32]) -> bool {
    reach.iter().any(|&reach| reach > 0.0)
}

/// Goes through the bot's decisions in the order of the file. `each` is called for every
/// hand that the bot can have and that has a choice, with the places of its moves in the
/// plan and their chances, which it can fill in. Returns how often the bot gets to each end.
fn go_through(start: &Start, seat: usize, plan: &mut [u8], mut each: impl FnMut(&[usize], &mut [u8])) -> Vec<Vec<f32>> {
    start.reaches(seat, |node, reach, by_move| {
        // The places of each hand's moves.
        let mut places = vec![([0; MOVES], 0); reach.len()];
        for (m, range) in ranges(&node.moves) {
            m.each_hand(|after, before| {
                let (places, count) = &mut places[before];
                places[*count] = node.at + range.start + after;
                *count += 1;
            });
        }
        for ((places, count), reach) in places.iter().zip(reach) {
            let places = &places[..*count];
            if *reach == 0.0 || places.is_empty() {
                continue;
            }
            let mut chances = [0; MOVES];
            let chances = &mut chances[..*count];
            if let [only] = chances {
                *only = WHOLE;
            } else {
                chances.iter_mut().zip(places).for_each(|(chance, &at)| *chance = plan[at]);
                each(places, chances);
            }
            for (&at, &chance) in places.iter().zip(chances.iter()) {
                plan[at] = chance;
                by_move[at - node.at] = reach * chance as f32 / WHOLE as f32;
            }
        }
    })
}

/// Turns the sums of a hand's moves into chances in 64ths that add up to a whole.
fn round(sums: &[f32], chances: &mut [u8]) {
    let most = sums.iter().fold(0.0, |most: f32, &sum| most.max(sum));
    let total: f32 = sums.iter().sum();
    let kept: Vec<f32> = sums.iter().map(|&sum| if sum == most || sum >= RARE * total { sum } else { 0.0 }).collect();
    let total: f32 = kept.iter().sum();
    let exact: Vec<f32> = kept.iter().map(|sum| sum / total * WHOLE as f32).collect();
    chances.iter_mut().zip(&exact).for_each(|(chance, exact)| *chance = *exact as u8);
    // Rounding down leaves a few 64ths. They go where the most was cut off.
    for _ in chances.iter().sum::<u8>()..WHOLE {
        let cut = |i: &usize| exact[*i] - chances[*i] as f32;
        let i = (0..chances.len()).max_by(|a, b| cut(a).total_cmp(&cut(b))).unwrap();
        chances[i] += 1;
    }
}
