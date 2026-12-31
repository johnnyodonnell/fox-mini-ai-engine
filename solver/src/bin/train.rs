//! Trains the Hard bot for one rank of the face-up card: solves the game, and writes the
//! tables for both seats. Takes 32 GB of memory, and about 9 minutes with 20 cores.
//!
//! train RANK FOLDER [PASSES], where rank 0 is the 10 and rank 4 the ace.

use fox_mini_solver::book::Book;
use fox_mini_solver::live;
use fox_mini_solver::solve::Solution;
use fox_mini_solver::Game;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let rank: u8 = args[1].parse().expect("a rank from 0 to 4");
    let folder = &args[2];
    let passes: usize = args.get(3).map_or(240, |passes| passes.parse().expect("a number of passes"));

    let began = Instant::now();
    let say = |what: String| println!("{:5.0}s  {what}", began.elapsed().as_secs_f64());
    let game = Game::new();
    let threads = std::thread::available_parallelism().unwrap().get();
    let mut solution = Solution::new(&game, rank, live::SLIP, threads);
    say(format!("rank {rank}: {:.2} billion numbers, {threads} threads", solution.size() as f64 / 1e9));
    solution.train(passes, |pass| {
        if pass % 20 == 0 {
            say(format!("pass {pass} of {passes}"));
        }
    });
    say(format!("solved: a perfect player would get {:.4} points a round more", solution.leak()));
    for seat in [0, 1] {
        let table = Book::new(&mut solution, &game, rank, seat).write(rank);
        std::fs::write(format!("{folder}/{rank}-{seat}.bin"), &table).unwrap();
        say(format!("table for seat {seat}: {} bytes", table.len()));
    }
}
