//! Works out exactly how well the finished bot plays.

use crate::book::{gets_there, Book};
use crate::live;
use crate::threads::on_all_threads;
use crate::walk::{Numbers, Walk};
use crate::Game;

/// What a perfect player who knows how the bot plays gets a round against it, on average
/// over all deals. The bot plays as it does in the browser: by its table in the swaps and in
/// trick 1, and then by solving the rest of the round, with this many passes.
pub fn against(game: &Game, book: &Book, passes: usize, threads: usize) -> f64 {
    let player = 1 - book.seat;
    let mut walk = Walk::new(game, live::SLIP);
    let ends = book.start.ends.iter().map(|pos| (walk.sizes.of(&game.deck, pos), pos)).collect();
    let begin = || Walk::new(game, live::SLIP);
    let ends = on_all_threads(threads, ends, begin, |walk, i, pos| {
        let mut values = vec![0.0; pos.hands[player].len(&game.deck)];
        let reach = &book.reach[i];
        if gets_there(reach) {
            let mut sums = live::solve(walk, pos, book.seat, reach, &book.worth(i), passes);
            let mut numbers = Numbers { regrets: &mut vec![0.0; sums.len()], sums: &mut sums };
            walk.me = player;
            walk.run::<false>(pos, reach, &mut values, &mut numbers);
        }
        values
    });
    let mut room = vec![0.0; 1 << 16];
    let values = book.start.values(player, &ends, |node, by_move, values| {
        let mut unused = Numbers { regrets: &mut [], sums: &mut [] };
        walk.choose::<false>(&node.moves, &mut unused, by_move, values, &mut room);
    });
    values.iter().map(|&value| value as f64).sum::<f64>() / game.deals()
}
