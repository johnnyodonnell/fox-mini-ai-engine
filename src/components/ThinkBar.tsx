// Under the bot's cards while you wait for its move, like in the poker repos. You rarely see
// it: most moves are in before it shows up (see app.css).
export default function ThinkBar() {
  return (
    <div className="think-bar" role="progressbar" aria-label="The bot is thinking">
      <div className="think-bar__fill" />
    </div>
  );
}
