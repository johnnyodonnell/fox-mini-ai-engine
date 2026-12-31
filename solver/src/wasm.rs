//! What the browser calls: put the input in place, make the call and read the output.

use crate::bot::Bot;
use crate::Game;
use std::cell::RefCell;

thread_local! {
    static GAME: &'static Game = Box::leak(Box::new(Game::new()));
    static BOT: RefCell<Option<Bot<'static>>> = const { RefCell::new(None) };
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static CHANCES: RefCell<[f32; 16]> = const { RefCell::new([0.0; 16]) };
}

/// Makes room for the input of the next call, and says where it goes.
#[no_mangle]
pub extern "C" fn input(size: usize) -> *mut u8 {
    INPUT.with_borrow_mut(|input| {
        *input = vec![0; size];
        input.as_mut_ptr()
    })
}

/// Starts a round. The input is the table for it.
#[no_mangle]
pub extern "C" fn open() {
    let game = GAME.with(|game| *game);
    let bot = INPUT.with_borrow(|table| Bot::new(game, table));
    BOT.set(Some(bot));
}

/// Does the slow part ahead of time. The input is the round so far, as for `chances`.
#[no_mangle]
pub extern "C" fn prepare() {
    with_bot(|bot, history| bot.prepare(history));
}

/// The chance of each card and of a pass, for the bot's hand. See `Bot::chances`.
#[no_mangle]
pub extern "C" fn chances(hand: u32) -> *const f32 {
    CHANCES.set(with_bot(|bot, history| bot.chances(history, hand as u16)));
    CHANCES.with_borrow(|chances| chances.as_ptr())
}

fn with_bot<T>(work: impl FnOnce(&mut Bot, &[u8]) -> T) -> T {
    BOT.with_borrow_mut(|bot| {
        INPUT.with_borrow(|history| work(bot.as_mut().expect("no table has been opened"), history))
    })
}
