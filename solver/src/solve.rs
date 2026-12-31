//! Solves the whole game for one rank of the face-up card, to train the bot.

use crate::play::{symmetrize, Position};
use crate::start::{Node, Start};
use crate::threads::on_all_threads;
use crate::walk::{size, Numbers, Sizes, Walk};
use crate::Game;

pub struct Solution<'g> {
    game: &'g Game,
    pub start: Start<'g>,
    /// How many numbers there are from each end of the start on.
    sizes: Vec<usize>,
    /// The numbers of the start, and then those of each end.
    regrets: Vec<f32>,
    sums: Vec<f32>,
    slip: f32,
    threads: usize,
}

impl<'g> Solution<'g> {
    pub fn new(game: &'g Game, rank: u8, slip: f32, threads: usize) -> Self {
        let start = Start::new(game, rank);
        let mut sizes = Sizes::new();
        let sizes: Vec<usize> = start.ends.iter().map(|pos| sizes.of(&game.deck, pos)).collect();
        let total = start.size + sizes.iter().sum::<usize>();
        let (regrets, sums) = (vec![0.0; total], vec![0.0; total]);
        Solution { game, start, sizes, regrets, sums, slip, threads }
    }

    /// How many situations and moves there are to learn.
    pub fn size(&self) -> usize {
        self.sums.len()
    }

    /// Makes all the passes. `done` is called after each one.
    pub fn train(&mut self, passes: usize, done: impl Fn(usize)) {
        for pass in 1..=passes {
            // Later passes play better, so they count for more.
            let weight = (pass as f32 / passes as f32).powi(2);
            for me in [0, 1] {
                self.pass::<true>(me, weight);
            }
            done(pass);
        }
    }

    /// What a player gets a round against these sums, by answering them perfectly.
    pub fn best(&mut self, player: usize) -> f64 {
        self.pass::<false>(player, 0.0)
    }

    /// How much more a perfect opponent gets a round than against a perfect player, on
    /// average over both seats.
    pub fn leak(&mut self) -> f64 {
        (self.best(0) + self.best(1)) / 2.0
    }

    /// The sums of the start of the round.
    pub fn start_sums(&self) -> Vec<f32> {
        self.sums[..self.start.size].to_vec()
    }

    fn pass<const SOLVE: bool>(&mut self, me: usize, weight: f32) -> f64 {
        let mut walk = Walk::new(self.game, self.slip);
        (walk.me, walk.weight) = (me, weight);
        let mut room = vec![0.0; 1 << 16];

        let (start, regrets, sums) = (&self.start, &mut self.regrets, &mut self.sums);
        let reaches = start.reaches(1 - me, |node, reach, by_move| {
            walk.spread::<SOLVE>(&node.moves, &mut numbers(node, regrets, sums), reach, by_move, &mut room);
        });
        let ends = self.each_end(me, weight, |walk, i, pos, numbers| {
            let mut values = vec![0.0; pos.hands[me].len(&walk.game.deck)];
            walk.run::<SOLVE>(pos, &reaches[i], &mut values, numbers);
            values
        });
        let (start, regrets, sums) = (&self.start, &mut self.regrets, &mut self.sums);
        let values = start.values(me, &ends, |node, by_move, values| {
            let mut own = numbers(node, regrets, sums);
            walk.choose::<SOLVE>(&node.moves, &mut own, by_move, values, &mut room);
            if SOLVE && node.pos.symmetric {
                symmetrize(&self.game.deck, me, &node.moves, own.regrets);
            }
        });
        values.iter().map(|&value| value as f64).sum::<f64>() / self.game.deals()
    }

    /// Does the same work for each end of the start, on all threads.
    pub fn each_end<T: Send>(
        &mut self,
        me: usize,
        weight: f32,
        work: impl Fn(&mut Walk<'g>, usize, &Position, &mut Numbers) -> T + Sync,
    ) -> Vec<T> {
        let mut numbers = Numbers { regrets: &mut self.regrets, sums: &mut self.sums };
        numbers.take(self.start.size);
        let ends = self.sizes.iter().map(|&size| (size, numbers.take(size))).collect();
        let begin = || {
            let mut walk = Walk::new(self.game, self.slip);
            (walk.me, walk.weight) = (me, weight);
            walk
        };
        on_all_threads(self.threads, ends, begin, |walk, i, mut numbers| {
            work(walk, i, &self.start.ends[i], &mut numbers)
        })
    }
}

/// The numbers of one node.
fn numbers<'n>(node: &Node, regrets: &'n mut [f32], sums: &'n mut [f32]) -> Numbers<'n> {
    let range = node.at..node.at + size(&node.moves);
    Numbers { regrets: &mut regrets[range.clone()], sums: &mut sums[range] }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game with 9 cards and hands of 3, small enough to check by brute force: a separate
    /// program played every deal move by move with the app's own rules (src/engine/game.ts)
    /// and solved that. The value of the game has to be the same.
    #[test]
    fn finds_the_same_values_as_brute_force() {
        let game = Game::with(3, 3, &[6.0, 1.0, 3.0, 0.0]);
        for (rank, value) in [(0, -1.2624), (1, -0.0844), (2, -0.1097)] {
            let mut solution = Solution::new(&game, rank, 0.0, 2);
            solution.train(400, |_| ());
            let (leader, dealer) = (solution.best(0), solution.best(1));
            println!("rank {rank}: between {:.4} and {:.4}, brute force {value}", -dealer, leader);
            assert!((leader - value).abs() < 0.002, "{leader} is not {value}");
            assert!((dealer + value).abs() < 0.002, "{dealer} is not {}", -value);
        }
    }
}
