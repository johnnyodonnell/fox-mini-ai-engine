// The bot's cards, face down and overlapped.
export default function BotHand({ count }: { count: number }) {
  return (
    <div className="hand hand--bot" role="img" aria-label={`The bot's hand: ${count} cards`}>
      {Array.from({ length: count }, (_, i) => (
        <div key={i} className="card card--face-down" />
      ))}
    </div>
  );
}
