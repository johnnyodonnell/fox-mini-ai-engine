//! Solves Fox Mini, for the Hard bot.

pub mod book;
pub mod bot;
pub mod cards;
pub mod check;
mod last_two;
pub mod live;
pub mod play;
pub mod solve;
pub mod start;
mod threads;
pub mod walk;
#[cfg(target_arch = "wasm32")]
mod wasm;

use cards::{Deck, MAX_HAND};
use last_two::Shapes;

/// The game to solve.
pub struct Game {
    pub deck: Deck,
    pub hand: usize,
    /// What player 0 gets for each number of tricks, minus what player 1 gets.
    pub points: [f32; MAX_HAND + 1],
    shapes: Shapes,
}

impl Game {
    /// Fox Mini: 15 cards, hands of 5, and the points for 0 to 5 tricks.
    pub fn new() -> Game {
        Game::with(5, 5, &[6.0, 1.0, 3.0, 6.0, 6.0, 0.0])
    }

    /// A version with `ranks` cards in each suit. The tests use smaller ones.
    pub fn with(ranks: usize, hand: usize, points: &[f32]) -> Game {
        let mut difference = [0.0; MAX_HAND + 1];
        for won in 0..=hand {
            difference[won] = points[won] - points[hand - won];
        }
        Game { deck: Deck::new(ranks), hand, points: difference, shapes: Shapes::new() }
    }

    /// How many different deals there are with one card face up.
    fn deals(&self) -> f64 {
        let rest = self.deck.cards - 1;
        (self.deck.choose(rest, self.hand) * self.deck.choose(rest - self.hand, self.hand)) as f64
    }
}
