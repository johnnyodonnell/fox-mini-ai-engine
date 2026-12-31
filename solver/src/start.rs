//! The start of a round, up to the end of trick 1: both swaps, the first lead and its
//! answer. This is the part that the bot's table covers, so it is written out as a list.

use crate::cards::{each, Deck, PASS};
use crate::play::{moves, Hands, Move, Position};
use crate::walk::{ranges, size};
use crate::Game;
use std::collections::VecDeque;

/// One decision.
pub struct Node<'d> {
    pub player: usize,
    pub pos: Position,
    pub moves: Vec<Move<'d>>,
    /// Where each move leads to.
    pub next: Vec<Next>,
    /// Where its numbers begin in a list with one for each hand of each move of each node.
    pub at: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Next {
    Node(usize),
    End(usize),
    /// The same as this other move, with the plain suits swapped.
    Mirror(usize),
}

pub struct Start<'d> {
    deck: &'d Deck,
    /// Every node comes before the ones it leads to.
    pub nodes: Vec<Node<'d>>,
    /// All the ways in which trick 1 can end.
    pub ends: Vec<Position>,
    /// How many numbers there are for the nodes.
    pub size: usize,
}

impl<'d> Start<'d> {
    /// `rank` is the rank of the card that is turned face up in the deal.
    pub fn new(game: &'d Game, rank: u8) -> Self {
        let deck = &game.deck;
        let hands = Hands { open: deck.all() & !(1 << rank), known: 0, count: game.hand as u8 };
        let deal = Position { hands: [hands; 2], left: game.hand as u8, symmetric: true, ..Position::default() };
        let mut start = Start { deck, nodes: Vec::new(), ends: Vec::new(), size: 0 };

        // The nodes to add next, each with its face-up card and the decisions made before it.
        let mut todo = VecDeque::from([(deal, rank, 0)]);
        while let Some((pos, face_up, made)) = todo.pop_front() {
            let (player, moves) = match made {
                0 | 1 => (1 - made, swaps(deck, &pos, 1 - made, face_up)),
                _ => (pos.player(), moves(deck, &pos).to_vec()),
            };
            let next = moves.iter().map(|m| {
                let twin = deck.mirror_card(m.card);
                if pos.symmetric && twin < m.card {
                    return Next::Mirror(moves.iter().position(|other| other.card == twin).unwrap());
                }
                if made == 3 {
                    start.ends.push(m.next);
                    return Next::End(start.ends.len() - 1);
                }
                todo.push_back((m.next, if made < 2 && m.card != PASS { m.card } else { face_up }, made + 1));
                Next::Node(start.nodes.len() + todo.len())
            });
            let next = next.collect();
            let at = start.size;
            start.size += size(&moves);
            start.nodes.push(Node { player, pos, moves, next, at });
        }
        start
    }

    /// How often a player gets to each end with each hand. `play` works out how often each
    /// hand makes each move at one of their nodes, given how often it gets to the node.
    pub fn reaches(&self, player: usize, mut play: impl FnMut(&Node, &[f32], &mut [f32])) -> Vec<Vec<f32>> {
        let mut nodes = vec![Vec::new(); self.nodes.len()];
        let mut ends = vec![Vec::new(); self.ends.len()];
        nodes[0] = vec![1.0; self.nodes[0].pos.hands[player].len(self.deck)];
        for (i, node) in self.nodes.iter().enumerate() {
            let reach = std::mem::take(&mut nodes[i]);
            let mut by_move = Vec::new();
            if node.player == player {
                by_move = vec![0.0; size(&node.moves)];
                play(node, &reach, &mut by_move);
            }
            for ((m, range), next) in ranges(&node.moves).zip(&node.next) {
                let to = match *next {
                    Next::Node(j) => &mut nodes[j],
                    Next::End(j) => &mut ends[j],
                    Next::Mirror(_) => continue,
                };
                if node.player == player {
                    to.extend(&by_move[range]);
                } else {
                    to.resize(m.others, 0.0);
                    m.each_other(|after, before| to[after] = reach[before]);
                }
            }
        }
        ends
    }

    /// And back again: what each hand of a player gets in the whole round, given what it
    /// gets from each end on. `choose` works out what each hand gets at one of their nodes,
    /// given what it gets after each move.
    pub fn values(
        &self,
        player: usize,
        ends: &[Vec<f32>],
        mut choose: impl FnMut(&Node, &[f32], &mut [f32]),
    ) -> Vec<f32> {
        let mut nodes: Vec<Vec<f32>> = vec![Vec::new(); self.nodes.len()];
        for (i, node) in self.nodes.iter().enumerate().rev() {
            let mut values = vec![0.0; node.pos.hands[player].len(self.deck)];
            let mut by_move = Vec::new();
            for (j, m) in node.moves.iter().enumerate() {
                let mirrored;
                let results = match node.next[j] {
                    Next::Node(k) => &nodes[k],
                    Next::End(k) => &ends[k],
                    Next::Mirror(j) => {
                        let results = match node.next[j] {
                            Next::Node(k) => &nodes[k],
                            Next::End(k) => &ends[k],
                            Next::Mirror(_) => unreachable!(),
                        };
                        mirrored = self.mirror(results, &node.moves[j].next.hands[player], &m.next.hands[player]);
                        &mirrored
                    }
                };
                if node.player == player {
                    by_move.extend(results);
                } else {
                    m.each_other(|after, before| values[before] += results[after]);
                }
            }
            if node.player == player {
                choose(node, &by_move, &mut values);
            }
            nodes[i] = values;
        }
        nodes.swap_remove(0)
    }

    /// The results of the hands `from`, for the hands that mirror them.
    fn mirror(&self, results: &[f32], from: &Hands, to: &Hands) -> Vec<f32> {
        let deck = self.deck;
        (0..to.len(deck)).map(|i| results[from.number(deck, deck.mirror(to.hand(deck, i))).unwrap()]).collect()
    }
}

/// A player may put down a card and take the one that is face up, or pass.
fn swaps<'d>(deck: &'d Deck, pos: &Position, player: usize, face_up: u8) -> Vec<Move<'d>> {
    let mut moves = vec![Move::new(deck, PASS, player, [None, None], None, *pos)];
    for card in each(pos.hands[player].open) {
        let (hands, own) = pos.hands[player].play(deck, card).unwrap();
        let (others, other) = pos.hands[1 - player].lose(deck, card);
        let mut next = Position { trump: deck.suit(card), ..*pos };
        next.hands[player] = Hands { known: 1 << face_up, ..hands };
        next.hands[1 - player] = others;
        next.symmetric &= deck.suit(card) == 0;
        if next.possible() {
            moves.push(Move::new(deck, card, player, [own, None], other, next));
        }
    }
    moves
}
