import { useCallback, useState } from "react";

export type Difficulty = "easy" | "hard";

// The browser remembers your choice under this name.
const KEY = "fox-mini-difficulty";

export function useDifficulty(): [Difficulty, (difficulty: Difficulty) => void] {
  const [difficulty, setDifficulty] = useState<Difficulty>(saved);
  const choose = useCallback((difficulty: Difficulty) => {
    setDifficulty(difficulty);
    try {
      localStorage.setItem(KEY, difficulty);
    } catch {
      // The browser doesn't let the app save anything, so it's only for this visit.
    }
  }, []);
  return [difficulty, choose];
}

function saved(): Difficulty {
  try {
    return localStorage.getItem(KEY) === "hard" ? "hard" : "easy";
  } catch {
    return "easy";
  }
}
