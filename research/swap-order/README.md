# Who should swap first?

**The dealer swaps first, and it stays that way** (decided on 2026-12-30). With that
order, leading a round is worth the same as dealing it. If the leader swapped first, the
leader would come out slightly ahead.

## Results

A strong bot played against itself under each version of the rules. The edge is the
leader's points minus the dealer's, per round.

| Who may swap | Leader's edge | Rounds the leader wins | Matches won by whoever leads round 1 |
| --- | --- | --- | --- |
| **The dealer, then the leader (our rules)** | **+0.01** | **49.3%** | **50.0%** |
| The leader, then the dealer | +0.10 | 52.5% | 50.3% |
| Nobody | +0.24 | 52.8% | 50.7% |
| Only the dealer | -1.50 | 34.5% | 46.5% |
| Only the leader | +1.74 | 69.1% | 54.3% |

Both orders would be fine to play. The lead alternates, so the difference nearly
disappears over a match to 21. Skill pays off equally in both: the strong bot won 94% of
matches against random moves, 87 to 88% against a player with a simple plan, and 70%
against itself making 30% of its moves at random.

## Why it comes out this way

**Leading is an advantage, because the other player has to follow suit.** On the first
trick the leader can play any of five cards. That leaves the dealer about two to choose
from, and in 30% of rounds only one. We also tried a made-up rule that let the dealer
play any card on the first trick. The leader then did about 1 point a round worse,
because playing second is better once you can answer with anything.

**Swapping first is an advantage too.** The second player gets the last word on trump,
and changes the trump suit in about 60% of rounds. Two things hold that back:

- The card you give up sets trump, so making a suit trump costs you a card of that suit.
  When play starts, both players hold about 1.4 trumps on average.
- The first player picks the card that the second is offered. About 85% of the time it's
  a jack, queen or king. When we offered the second player a random card instead, they
  did 0.11 and 0.26 points a round better in two tries.

**Our order gives one advantage to each player**, and they cancel out. The other order
gives both to the leader. When both players may swap, each advantage is worth only about
0.05 points a round.

**Both players need the swap.** If only one has it, that player comes out 1.5 to 1.7
points a round ahead.

## How sure is this?

Bots with less practice made both orders look less even, so short tests mislead:

| Practice deals | Dealer first | Leader first |
| --- | --- | --- |
| 0.8 million | -0.13 | +0.27 |
| 1.2 million | -0.06 | +0.19 |
| 2 million | -0.05 | +0.18 |
| 2 million (another run) | -0.02 | +0.15 |
| 6 million | +0.01 | +0.10 |

Our order was the more even one every time. To see how much better play could still shift
this, we trained more bots just to beat the strong one. Judging by what they gained,
perfect players would end up between -0.05 and +0.06 with our order, and between +0.05
and +0.17 with the leader first.

## How it was tested

- For each version, a bot learned by playing against itself (CFR with a lookup table),
  seeing only what a player could see. The two versions in which both players swap got
  6 million practice deals, and the other three got 2 million. The results come from
  another 4 to 6 million rounds each.
- The match figures are calculated from the round results. The bot plays every round for
  points and ignores the match score.
- The two made-up rules got 0.6 to 2 million practice deals. Each was compared with a run
  that had the same practice but not the made-up rule.
- We replayed 40,000 of the test program's rounds through
  [`src/engine/game.ts`](../../src/engine/game.ts). The legal moves, trick winners and
  points matched every time.
- The session that designed the game had tested three of these versions with another
  program. It got +0.24 with nobody swapping, -1.54 with only the dealer and -0.10 with
  our rules, in line with the shorter runs here.
- The test program was a throwaway, so it isn't in this repo.
