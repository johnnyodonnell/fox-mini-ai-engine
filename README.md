# Fox Mini — AI Engine

A browser version of **Fox Mini**, a quick trick-taking card game for two players,
inspired by *The Fox in the Forest* (React 19 + TypeScript 7 + Vite 8). You play
against a bot.

For now, the bot plays random legal moves. The app gets every bot move from one
function, `bestMove(state)`, so a stronger bot can take over without touching the UI.
This is the same pattern as the sibling `fox-lite-ai-engine` and `euchre-ai-engine`.

## Running locally

```sh
./run-local.sh     # installs the packages first if needed, then runs `npm run dev`
```

Then open the printed URL. A refresh starts a new match. Desktop browsers only.

- `npm run build` type-checks and makes a production build in `dist/`.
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
  two things.

## Project layout

```
RULES.md                the rules of the game
research/swap-order/    why the dealer swaps first, with the test results
src/
  main.tsx              entry — mounts <App>
  App.tsx               the game hook -> the table, or the rules page at #rules
  engine/
    game.ts             pure rules — no React, no side effects
    random.ts           the bot — bestMove(state) picks a random legal move
  hooks/
    useGame.ts          holds the state; runs the bot to your next decision
    playOn.ts           the bot's turns and the one-second holds
    useHash.ts          the end of the address, which says which page to show
  components/
    BotHand, Hand       the bot's cards face down; yours, clickable on your turn
    FaceUpCard          the card that sets trump, and what each player did with it
    Table               the trick, its winner, the trick counts and the dealer button
    Scores              both match scores
    SwapPrompt          the text and the Pass button under your hand
    Banner              a round's result, and the match's end
    RulesLink           the info icon that opens the rules
    RulesPage           the rules for players, with PointsTable
    Card, CardName, SuitIcon, labels
  styles/app.css        every style, in fox-lite's look
```

The tests sit next to what they test (`*.test.ts`). One of them plays 5,000 random
matches and checks the rules after every move.

## Plugging in another bot

`hooks/useGame.ts` imports `bestMove` from exactly one engine file. To use a different
bot, change that one line:

```ts
import { bestMove } from "../engine/random.ts";
```

```ts
bestMove(state)   // state: GameState (see engine/game.ts)
                  // -> an Action for state.toAct, or a promise of one
```

Actions are `{ type: "pass" }`, `{ type: "swap", card }` (give up this card for the
face-up one) and `{ type: "play", card }`. `legalActions(state)` returns exactly what
the player to act may do.

`state` holds both hands, so a bot has to leave `state.hands.human` alone. Everything
else in it is public: `faceUp`, `swaps` (so the bot knows which card you took), `trick`,
`tricks`, `tricksWon`, `score` and `firstLeader`.

Node can run `src/engine` as it is, so a training program can import `game.ts` and
replay matches from it to check its own copy of the rules.
