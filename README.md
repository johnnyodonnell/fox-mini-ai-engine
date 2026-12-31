# Fox Mini — AI Engine

A browser version of **Fox Mini**, a quick trick-taking card game for two players,
inspired by *The Fox in the Forest* (React 19 + TypeScript 7 + Vite 8). You play
against a bot, and choose how good it is:

- **Easy** plays random legal moves.
- **Hard** plays almost perfectly. It has [solved the game](#the-hard-bot).

## Running locally

```sh
./run-local.sh     # installs the packages first if needed, then runs `npm run dev`
```

Then open the printed URL. A refresh starts a new match. Desktop browsers only.

- `npm run build` type-checks and makes a production build in `dist/`. That is plain
  files, the Hard bot included, so any static host can serve it, from any folder.
- `npm test` runs the unit tests.

## Rules

The full rules are in [RULES.md](RULES.md). In short:

- **Deck**: 15 cards, A K Q J 10 of hearts, spades and diamonds. Each player gets
  five, and one more is turned face up. Its suit is trump.
- **Swap**: each player may swap one card for the face-up card, or pass. The dealer
  decides first. The card that's face up at the end sets trump.
- **Play**: five tricks, and the player who didn't deal leads the first. Follow suit if
  you can. The highest trump wins, or else the highest card of the suit led, and the
  winner leads next.
- **Score**: 6 points for 0, 3 or 4 tricks, 1 for one trick, 3 for two, and nothing
  for all five.
- **Match**: to 21. The higher total wins, and if they're level, the winner of the
  last round does. The deal alternates from round to round.

## On screen

- **Easy | Hard**, next to the bot's cards, sets how strong the bot is, and your browser
  remembers it. Easy takes over at once. Hard starts with the next round if Easy has already
  moved in this one, because it goes by how it would have played the round so far.
- **One click** on a card swaps it for the face-up card, or plays it once the swap is
  over. While it's your turn to swap, the text under your hand says "Swap Trump or Pass".
- **The red D** marks the dealer, as in `euchre-ai-engine`. The dealer decides on the
  swap first, and the other player leads.
- **The info icon** in the top right corner opens the rules page, with the points table.
  Your match is still there when you come back.
- **Swaps stay listed** under the face-up card for the whole round, because both
  players saw them.
- **Your hand** always runs hearts, spades, diamonds, and high to low in each suit.
- **The bot moves at once**, but the game holds for a second after each deal, swap and
  finished trick. Your hand is locked meanwhile, so an accidental double-click can't do
  two things. The Hard bot uses the first holds of a round to load its table and to think.
- **The thinking bar** shows up under the bot's cards if the bot needs longer than that, and
  drains until it moves, like in the poker repos. You'll rarely see it, unless your
  connection or your computer is slow.

## The Hard bot

Fox Mini is small enough to solve. The program in `solver/` (Rust) played the game against
itself with CFR+, the method behind the strongest poker bots, until neither side could gain
more than a sliver by playing differently. What's left is a bot that bluffs, reads what your
plays say about your hand, and mixes its moves so that you can't read it.

The whole solution is far too big for a browser, so the bot plays in two parts:

- **The swaps and trick 1** come from a table: one file for each rank that can be turned
  up and each seat, 0.8 to 1.3 MB each. The bot loads the one that it needs for the round,
  and the browser saves it. After a new match or a refresh it's still there, so each one is
  downloaded only once. The dev server is an exception: there, the page loads all of them as
  soon as it opens, so you can stop the server and keep playing.
- **From trick 2 on**, it solves the rest of the round in your browser, with the same Rust
  code compiled to WebAssembly. The table says what each of your hands is worth against the
  whole solution, and the live solve sees to it that none of them gets more than that. It
  takes about half a second on a laptop, which the hold after trick 1 hides.

All of it is ordinary files in this repo, 10.6 MB in all, and nothing runs on a server.

### How good it is

- **Against a perfect player**: it gives away 0.019 points a round, and a good round pays
  6. That is what somebody would gain, on average over both seats, who knew exactly how the
  bot plays and always had the best answer. It's worked out exactly, over every deal, from
  the files in the app.
- **Against Easy**: it wins about 94 of 100 matches.
- **Against a simple plan** (try to lose every trick, and go for three after winning one):
  it wins about 90 of 100. Each of these two numbers comes from about 1,100 matches with
  the app's own files.

It plays for points and ignores the match score. Near the end of a match that's a small
weakness: a perfect player who also uses the score would win about 55 of 100 matches.
[How could the Hard bot be stronger?](research/stronger-bot/README.md) says what it would
take to fix that, and why we haven't. The bot also expects both players to make a random
move once in 100, so it knows how to punish mistakes.

### Working on it

```sh
cd solver
cargo test --release   # solves small games and compares them with brute force
./build-wasm.sh        # builds src/bot/solver.wasm, after a change to the Rust code
./train.sh             # trains the bot again: 32 GB of memory, 45 minutes with 20 cores
./check.sh             # works out how much a perfect player would gain against it
```

`solver.wasm` and the tables are kept in the repo, so running the app doesn't take Rust.

## Project layout

```
RULES.md                the rules of the game
research/swap-order/    why the dealer swaps first, with the test results
research/stronger-bot/  how the Hard bot could be stronger, and why we left it as it is
solver/                 solves the game for the Hard bot (Rust)
  src/
    cards, play         the rules, for all the hands that a player can have at once
    walk, last_two      one pass of CFR+ over the rest of a round
    start               the swaps and trick 1, written out as a list
    solve               solves the whole game, to train the bot
    book                the bot's tables: how they're made, packed and read
    live                solves the rest of a round, while the game is being played
    bot, wasm           the finished bot, and what the browser calls
    check               how much a perfect player gains against it
    bin/                train and check, the programs that train.sh and check.sh run
src/
  main.tsx              entry — mounts <App>
  App.tsx               the game hook -> the table, or the rules page at #rules
  engine/
    game.ts             pure rules — no React, no side effects
    random.ts           the Easy bot — bestMove(state) picks a random legal move
    seeded.ts           repeatable random numbers for the tests
  bot/
    client.ts           the Hard bot for the app — bestMove(state) asks the worker
    worker.ts           its own thread, so that the page stays quick
    files.ts            loads the bot's files, and saves them in the browser
    hard.ts             turns the game into the solver's terms, and picks a move
    solver.wasm         the solver, compiled for the browser
    tables/             what it does in the swaps and trick 1 (rank turned up - seat)
  hooks/
    useGame.ts          holds the state; runs the bot to your next decision
    playOn.ts           the bot's turns and the one-second holds
    useDifficulty.ts    Easy or Hard, remembered by the browser
    useHash.ts          the end of the address, which says which page to show
  components/
    BotHand, Hand       the bot's cards face down; yours, clickable on your turn
    ThinkBar            under the bot's cards, if you have to wait for its move
    FaceUpCard          the card that sets trump, and what each player did with it
    Table               the trick, its winner, the trick counts and the dealer button
    Scores              both match scores
    Prompt              the text and the button under your hand
    Banner              a round's result, and the match's end
    DifficultyPicker    Easy | Hard
    RulesLink           the info icon that opens the rules
    RulesPage           the rules for players, with PointsTable
    Card, CardName, SuitIcon, labels
  styles/app.css        every style, in fox-lite's look
```

The tests sit next to what they test (`*.test.ts`, and at the end of the Rust files). One
of them plays 5,000 random matches and checks the rules after every move.

## Plugging in another bot

`BOTS` in `hooks/useGame.ts` has one bot for each difficulty. A bot is a file that
exports `bestMove`, as in the sibling `fox-lite-ai-engine` and `euchre-ai-engine`:

```ts
bestMove(state)   // state: GameState (see engine/game.ts)
                  // -> an Action for state.toAct, or a promise of one
prepare(state)    // optional: called whenever the game holds, for a head start
```

Actions are `{ type: "pass" }`, `{ type: "swap", card }` (give up this card for the
face-up one) and `{ type: "play", card }`. `legalActions(state)` returns exactly what
the player to act may do.

`state` holds both hands, so a bot has to leave `state.hands.human` alone. Everything
else in it is public: `faceUp`, `swaps` (so the bot knows which card you took), `trick`,
`tricks`, `tricksWon`, `score` and `firstLeader`.

Node can run `src/engine` as it is, so a training program can import `game.ts` and
replay matches from it to check its own copy of the rules.
