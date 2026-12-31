# How could the Hard bot be stronger?

**It could play to the match score. We left that out to keep the bot small** (decided on
2026-12-31). The bot plays every round for points, whatever the score is. Because of that,
a perfect player would win about 55 of 100 matches against it. Fixing this completely would
take about 800 MB instead of 10.6 MB. If we ever want a stronger bot, we'd start with a
middle way: 40 to 80 MB would bring it down to 51 or 52 of 100.

A perfect player here is somebody who knows exactly how the bot plays and always has the
best answer to it.

## What it would take

A different score calls for different play, and so for its own set of tables. One set is 10
files (one for each rank that can be turned up and each seat). It takes 10.5 MB, and 43
minutes of training on a computer with 20 cores. There are 76 scores that need different
play, but many of them are nearly alike and could share a set.

| Sets of tables | A perfect player wins | Size | Training |
| --- | --- | --- | --- |
| **1 for all scores (our bot)** | **55 of 100** | **10.6 MB** | **43 minutes** |
| 4 | 52 of 100 | 40 MB | 3 hours |
| 8 | 51 of 100 | 80 MB | 6 hours |
| 24 | 50.5 of 100 | 250 MB | 17 hours |
| 76, one for each score | 50.4 of 100 | 800 MB | 54 hours |

The first few sets bring most of the gain. Two perfect players would each win 50.

## Why the score matters

Playing for points is usually also the best way to win the match. Near the end it often
isn't. Say the bot has 15 points and you have 20. By points, three tricks are a good result
for the bot: it gets 6 and you get 3. But then the match ends 21 to 23, and you win. In that
round, the bot only wins the match with no tricks or with exactly four.

Once somebody has 15 points, a round can end the match. That's about 3 of 10 rounds, and
about two thirds of this weakness comes from them.

## Why we left it out

- **Everything has to come from this repo.** The app is meant for GitHub Pages, with no
  server and no other place for big files. A site there can have
  [1 GB at most](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits),
  and GitHub recommends the same limit for a repo. Git also keeps every old version of a
  file, so each training adds the full size again. With 24 sets, the repo would be full
  after four trainings. With one set, that takes almost a hundred.
- **You'd hardly notice it.** It takes a perfect player to win 55 of 100. In a test with
  simpler bots, one that used the score won 51.5 of 100 matches against the same bot without
  it. Ordinary mistakes cost much more: somebody who plays perfectly, but makes 3 of 10
  moves at random, wins only about 30 of 100.
- **Training again is quick.** After a change to the rules or to the bot, a new one is ready
  in 43 minutes.
- **There's less to download.** Each round needs one table of about 1 MB. There are only ten
  now, so your browser soon has them all. With many sets, nearly every round would need a
  new one.

## Smaller improvements

Everything else together matters far less. Against a perfect player who ignores the score
as well, the bot gives away 0.019 points a round. That's worth about 0.4 matches in 100, a
tenth of what the score costs.

- **Not expecting mistakes.** The bot expects both players to make a random move once in
  100. Going by a version of the game with 12 cards, that's 0.008 of the 0.019. We kept it,
  because in the same tests it won 0.2 to 0.3 points a round more against weak players.
- **Thinking longer.** With twice the time after trick 1, the bot would give away 0.002
  points less. It now takes about half a second, which the one-second hold hides. Twice
  that wouldn't always fit.
- **More training.** The bot was trained with 240 passes over the whole game. With 12 cards,
  going from 60 to 240 passes saved 0.003 points a round, and going on to 480 saved nothing.
- **Tables for the whole round.** The bot wouldn't have to think at all, but it would take
  300 MB and give away about as much as now.

## Beating weak players by more

The bot plays to be hard to beat, not to win by as much as it can. It doesn't look for your
habits. With a queen turned up, a bot made only to beat Easy would win 97 of 100 matches
instead of 94. One made only to beat a simple plan (try to lose every trick, and go for
three after winning one) would win 99 instead of 89. But a bot like that only works against
the player it was made for, and a match of about five rounds is too short to get to know
somebody.

## If we want more later

We'd start with four to eight sets. Each round would still need just one table, and the
method stays the same:

- **The solver** reads what each number of tricks is worth from `points` in
  [`solver/src/lib.rs`](../../solver/src/lib.rs). Each set would have its own numbers there,
  based on the chance of winning the match after each result.
- **The training** would make every set, and the file names would say which one they're from.
- **The bot** ([`src/bot/hard.ts`](../../src/bot/hard.ts)) would pick the set by the score,
  and give the solver in the browser the same numbers.

Using the score only from trick 2 on, where the bot solves live, would save the new tables,
but it isn't a shortcut. The live solve needs to know what each of your hands is worth, and
the tables say that in points. Without it, the bot gets easy to beat: with 12 cards, it gave
away 0.1 to 0.7 points a round.

## How sure is this?

- **Exact:** the 0.019 points a round. It's worked out over every deal, from the files in
  the app. `solver/check.sh` works it out again.
- **Measured with a queen turned up:** the 55 of 100. At each of the 76 scores, we worked
  out what a bot that plays for points gives away. Then we added that up, by how often a
  match gets to that score and how much is at stake there. We didn't check this for the
  other four ranks.
- **Partly estimated:** the other rows of the table. With 4 sets, 70 of the 76 scores are
  measured. With more sets, most are estimated, from 255 measured pairs of a score and a
  set. We tried three of the 24 sets, and they did slightly better than estimated.
- **Scaled up:** the sizes and the training times, from the finished tables.

The programs for these tests were throwaways, so they aren't in this repo.
