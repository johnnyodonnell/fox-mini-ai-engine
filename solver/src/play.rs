//! What both players know during a round, and the legal plays.

use crate::cards::{below, each, Cards, Deck, PASS};

/// The hands a player can hold as far as the other one knows: `known`, if it isn't empty
/// (the card they took in the swap), and any `count` of the `open` cards.
///
/// Hands are numbered by the pick of open cards, so everything about a player's hands can
/// be a plain list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hands {
    pub open: Cards,
    pub known: Cards,
    pub count: u8,
}

impl Hands {
    /// How many different hands there are.
    pub fn len(&self, deck: &Deck) -> usize {
        deck.choose(self.open.count_ones() as usize, self.count as usize)
    }

    pub fn cards(&self) -> Cards {
        self.open | self.known
    }

    pub fn hand(&self, deck: &Deck, number: usize) -> Cards {
        deck.pick(self.open, self.count as usize, number) | self.known
    }

    /// The number of a hand, or None if the player can't hold it.
    pub fn number(&self, deck: &Deck, hand: Cards) -> Option<usize> {
        let pick = hand & !self.known;
        let possible =
            hand & self.known == self.known && pick & !self.open == 0 && pick.count_ones() == self.count as u32;
        possible.then(|| deck.number(self.open, pick))
    }

    /// The hands that contain `card`, once it has left them, or None if there aren't any.
    /// The map gives each one's number from before. No map: the numbers stay the same.
    pub fn play<'d>(self, deck: &'d Deck, card: u8) -> Option<(Hands, Map<'d>)> {
        if self.known == 1 << card {
            return Some((Hands { known: 0, ..self }, None));
        }
        if self.count == 0 || self.open >> card & 1 == 0 {
            return None;
        }
        let map = deck.with(self.open.count_ones() as usize, self.count as usize, below(self.open, card));
        Some((Hands { open: self.open & !(1 << card), count: self.count - 1, ..self }, Some(map)))
    }

    /// The hands without `card`, because it has been seen elsewhere.
    pub fn lose<'d>(self, deck: &'d Deck, card: u8) -> (Hands, Map<'d>) {
        self.without(deck, 1 << card)
    }

    /// The hands without any of `cards`, which have to be next to each other.
    fn without<'d>(self, deck: &'d Deck, cards: Cards) -> (Hands, Map<'d>) {
        let size = (self.open & cards).count_ones() as usize;
        if size == 0 {
            return (self, None);
        }
        let at = below(self.open, cards.trailing_zeros() as u8);
        let map = deck.without(self.open.count_ones() as usize, self.count as usize, at, size);
        (Hands { open: self.open & !cards, ..self }, Some(map))
    }
}

/// For each hand after something has happened, its number from before.
type Map<'d> = Option<&'d [u16]>;

/// What both players know at one point of the play. Player 0 leads the first trick, and
/// player 1 is the dealer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Position {
    pub hands: [Hands; 2],
    pub trump: u8,
    /// Who leads this trick.
    pub leader: u8,
    /// The card that was led, if the other player still has to answer it.
    pub led: Option<u8>,
    /// The tricks that are left, including this one.
    pub left: u8,
    /// The tricks that player 0 has won.
    pub won: u8,
    /// Only cards of suit 0 have been seen, so the plain suits are still interchangeable.
    pub symmetric: bool,
}

impl Position {
    /// Who plays next.
    pub fn player(&self) -> usize {
        self.leader as usize ^ self.led.is_some() as usize
    }

    /// Whether there are cards enough for both hands.
    pub fn possible(&self) -> bool {
        let [a, b] = &self.hands;
        let enough = |open: Cards, count: u8| open.count_ones() >= count as u32;
        enough(a.open, a.count) && enough(b.open, b.count) && enough(a.open | b.open, a.count + b.count)
    }
}

/// One card that a player can play, for all the hands that can play it.
#[derive(Clone, Copy, Default)]
pub struct Move<'d> {
    pub card: u8,
    /// How many of the player's hands can make this move.
    pub hands: usize,
    own: [Map<'d>; 2],
    /// How many hands the other player can have after it.
    pub others: usize,
    other: Map<'d>,
    pub next: Position,
}

impl<'d> Move<'d> {
    /// `own` leads from the player's hands after the move back to the ones before it, in one
    /// or two steps. `other` does the same for the other player's hands.
    pub fn new(deck: &Deck, card: u8, player: usize, own: [Map<'d>; 2], other: Map<'d>, next: Position) -> Self {
        let (hands, others) = (next.hands[player].len(deck), next.hands[1 - player].len(deck));
        Move { card, hands, own, others, other, next }
    }

    /// The number of a hand after this move, or None if the hand can't make it. A swap adds
    /// the card that was face up.
    pub fn number(&self, deck: &Deck, player: usize, hand: Cards) -> Option<usize> {
        let next = &self.next.hands[player];
        if self.card == PASS {
            return next.number(deck, hand);
        }
        let has = hand >> self.card & 1 == 1;
        has.then(|| next.number(deck, hand & !(1 << self.card) | next.known)).flatten()
    }

    /// Calls `f` with each of the player's hands: its number after the move and before it.
    #[inline(always)]
    pub fn each_hand(&self, mut f: impl FnMut(usize, usize)) {
        match self.own {
            [None, None] => (0..self.hands).for_each(|same| f(same, same)),
            [Some(map), None] | [None, Some(map)] => {
                map[..self.hands].iter().enumerate().for_each(|(after, &before)| f(after, before as usize))
            }
            [Some(last), Some(first)] => {
                let last = &last[..self.hands];
                last.iter().enumerate().for_each(|(after, &between)| f(after, first[between as usize] as usize))
            }
        }
    }

    /// The same for the hands of the other player, who can't have the card.
    #[inline(always)]
    pub fn each_other(&self, mut f: impl FnMut(usize, usize)) {
        match self.other {
            None => (0..self.others).for_each(|same| f(same, same)),
            Some(map) => map[..self.others].iter().enumerate().for_each(|(after, &before)| f(after, before as usize)),
        }
    }
}

/// The moves in one position: at most one for each card that hasn't been seen.
pub struct Moves<'d> {
    list: [Move<'d>; 14],
    len: usize,
}

impl<'d> Moves<'d> {
    fn push(&mut self, deck: &Deck, card: u8, own: [Map<'d>; 2], other: Map<'d>, player: usize, mut next: Position) {
        next.symmetric &= deck.suit(card) == 0;
        if next.possible() {
            self.list[self.len] = Move::new(deck, card, player, own, other, next);
            self.len += 1;
        }
    }
}

impl<'d> std::ops::Deref for Moves<'d> {
    type Target = [Move<'d>];
    fn deref(&self) -> &[Move<'d>] {
        &self.list[..self.len]
    }
}

pub fn moves<'d>(deck: &'d Deck, pos: &Position) -> Moves<'d> {
    match pos.led {
        None => leads(deck, pos),
        Some(led) => answers(deck, pos, led),
    }
}

/// The leader can play any card.
fn leads<'d>(deck: &'d Deck, pos: &Position) -> Moves<'d> {
    let player = pos.player();
    let mut moves = Moves { list: Default::default(), len: 0 };
    for card in each(pos.hands[player].cards()) {
        if let Some((hands, own)) = pos.hands[player].play(deck, card) {
            let (others, other) = pos.hands[1 - player].lose(deck, card);
            let mut next = Position { led: Some(card), ..*pos };
            next.hands[player] = hands;
            next.hands[1 - player] = others;
            moves.push(deck, card, [own, None], other, player, next);
        }
    }
    moves
}

/// The other player has to follow suit, unless the hand has no card of the suit.
fn answers<'d>(deck: &'d Deck, pos: &Position, led: u8) -> Moves<'d> {
    let player = pos.player();
    let from = pos.hands[player];
    let suit = deck.suit_cards(deck.suit(led));
    let mut moves = Moves { list: Default::default(), len: 0 };
    let mut add = |card: u8, hands: Hands, own: [Map<'d>; 2]| {
        let (others, other) = pos.hands[1 - player].lose(deck, card);
        let mut next = Position { led: None, left: pos.left - 1, ..*pos };
        next.hands[player] = hands;
        next.hands[1 - player] = others;
        if !deck.lead_wins(led, card, pos.trump) {
            next.leader = player as u8;
        }
        next.won += (next.leader == 0) as u8;
        moves.push(deck, card, own, other, player, next);
    };

    for card in each(from.cards() & suit) {
        if let Some((hands, own)) = from.play(deck, card) {
            add(card, hands, [own, None]);
        }
    }
    let (off, map) = from.without(deck, suit);
    if from.known & suit == 0 && off.open.count_ones() >= off.count as u32 {
        for card in each(off.cards()) {
            if let Some((hands, own)) = off.play(deck, card) {
                add(card, hands, [own, map]);
            }
        }
    }
    moves
}

/// Makes the numbers of hands that mirror each other the same, in a list with one number
/// for each hand of each move. For positions where the plain suits are interchangeable:
/// rounding would slowly pull such hands apart otherwise.
pub fn symmetrize(deck: &Deck, player: usize, moves: &[Move], numbers: &mut [f32]) {
    let mut at = 0;
    for m in moves {
        // The mirrored move has the higher card, or it is the same move.
        let twin = deck.mirror_card(m.card);
        if twin >= m.card {
            let twin = moves.iter().position(|other| other.card == twin).unwrap();
            let twin_at: usize = moves[..twin].iter().map(|other| other.hands).sum();
            let (from, to) = (&m.next.hands[player], &moves[twin].next.hands[player]);
            for i in 0..m.hands {
                let j = twin_at + to.number(deck, deck.mirror(from.hand(deck, i))).unwrap();
                let average = (numbers[at + i] + numbers[j]) / 2.0;
                numbers[at + i] = average;
                numbers[j] = average;
            }
        }
        at += m.hands;
    }
}
