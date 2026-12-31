// The info icon in the top right corner, which opens the rules.
export default function RulesLink() {
  return (
    <a className="rules-link" href="#rules" aria-label="Rules" title="Rules">
      <svg viewBox="0 0 24 24" width="28" height="28" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
        <circle cx="12" cy="12" r="10" />
        <path d="M12 11.5v5M12 7.5v.01" />
      </svg>
    </a>
  );
}
