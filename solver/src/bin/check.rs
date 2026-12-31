//! Works out exactly how well the finished bot plays, from its tables.
//!
//! check FILE...

use fox_mini_solver::book::Book;
use fox_mini_solver::check::against;
use fox_mini_solver::live::PASSES;
use fox_mini_solver::Game;

fn main() {
    // PASSES=... tries out another number of passes for the live solves.
    let passes = std::env::var("PASSES").map_or(PASSES, |passes| passes.parse().expect("a number"));
    let threads = std::thread::available_parallelism().unwrap().get();
    let game = Game::new();
    for file in std::env::args().skip(1) {
        let book = Book::read(&game, &std::fs::read(&file).unwrap());
        let points = against(&game, &book, passes, threads);
        println!("{file}: a perfect player gets {points:+.4} points a round against the bot");
    }
}
