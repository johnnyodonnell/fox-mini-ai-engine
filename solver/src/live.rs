//! Solves the rest of a round from the start of trick 2, while the game is being played.
//!
//! The bot's table says what it did so far with each of its hands. Going by that alone
//! isn't safe: the other player could have got here with hands that the solve doesn't
//! expect. So the table also says what each of their hands is worth against the full
//! solution, and in every pass each hand may take that instead of playing on (a "gadget"
//! from CFR-D, Burch and others, 2014). The bot then has to leave no hand better off than
//! the full solution does.

use crate::play::Position;
use crate::walk::{positive, Numbers, Walk, TINY};
use crate::Game;

/// Assumed rate of mistakes, see `Walk::slip`.
pub const SLIP: f32 = 0.01;

/// How many passes the bot makes for a solve. With 20 it would play a little worse, and 80
/// would hardly help.
pub const PASSES: usize = 40;
/// The most numbers that a solve goes through, to keep the wait short. The biggest positions
/// have 1.5 million numbers, so they get 30 passes.
const EFFORT: usize = 45_000_000;

/// How often the bot gets here with a hand that each of the other player's hands leaves
/// possible.
pub fn company(game: &Game, pos: &Position, bot: usize, reach: &[f32]) -> Vec<f32> {
    let deck = &game.deck;
    let hands = |player: usize| (0..pos.hands[player].len(deck)).map(move |i| pos.hands[player].hand(deck, i));
    let bots: Vec<_> = hands(bot).zip(reach).filter(|(_, &reach)| reach > 0.0).collect();
    let with = |hand| bots.iter().filter(move |(other, _)| hand & other == 0).map(|(_, &reach)| reach).sum();
    hands(1 - bot).map(with).collect()
}

/// Solves the rest of the round for the bot in seat `bot`, and returns the sums that it
/// plays by. `reach` is how often it gets here with each hand, and `worth` is what each
/// hand of the other player gets against the full solution, on average. It makes this many
/// passes, or fewer in a big position.
pub fn solve(walk: &mut Walk, pos: &Position, bot: usize, reach: &[f32], worth: &[f32], passes: usize) -> Vec<f32> {
    let size = walk.sizes.of(&walk.game.deck, pos);
    let passes = passes.min(EFFORT / size.max(1));
    let (mut own_regrets, mut sums) = (vec![0.0; size], vec![0.0; size]);
    let mut numbers = Numbers { regrets: &mut own_regrets, sums: &mut sums };
    let instead: Vec<f32> =
        company(walk.game, pos, bot, reach).iter().zip(worth).map(|(company, worth)| company * worth).collect();
    // The regrets of the other player's choice between playing on and taking the worth.
    let mut regrets = vec![[0.0f32; 2]; worth.len()];
    let mut plays = vec![0.0; worth.len()];
    let mut values = vec![0.0; worth.len()];
    let mut ignored = vec![0.0; reach.len()];

    for pass in 1..=passes {
        walk.weight = (pass as f32 / passes as f32).powi(2);
        for (plays, [on, out]) in plays.iter_mut().zip(&regrets) {
            *plays = if on + out > TINY { on / (on + out) } else { 0.5 };
        }
        walk.me = bot;
        walk.run::<true>(pos, &plays, &mut ignored, &mut numbers.again());
        walk.me = 1 - bot;
        walk.run::<true>(pos, reach, &mut values, &mut numbers.again());
        for (i, [on, out]) in regrets.iter_mut().enumerate() {
            let mean = plays[i] * values[i] + (1.0 - plays[i]) * instead[i];
            *on = positive(*on + values[i] - mean);
            *out = positive(*out + instead[i] - mean);
        }
    }
    sums
}
