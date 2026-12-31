import type { Difficulty } from "../hooks/useDifficulty.ts";

interface DifficultyPickerProps {
  difficulty: Difficulty;
  // The other bot has already moved, so your choice counts from the next round on.
  fromNextRound: boolean;
  onChange: (difficulty: Difficulty) => void;
}

const LEVELS: [Difficulty, string][] = [
  ["easy", "Easy"],
  ["hard", "Hard"],
];

// How strong the bot is, next to its cards.
export default function DifficultyPicker({ difficulty, fromNextRound, onChange }: DifficultyPickerProps) {
  return (
    <fieldset className="difficulty">
      <legend>How strong the bot is</legend>
      <div className="difficulty__levels">
        {LEVELS.map(([level, label]) => (
          <label key={level}>
            <input type="radio" name="difficulty" checked={level === difficulty} onChange={() => onChange(level)} />
            {label}
          </label>
        ))}
      </div>
      {fromNextRound && <p role="status">From the next round</p>}
    </fieldset>
  );
}
