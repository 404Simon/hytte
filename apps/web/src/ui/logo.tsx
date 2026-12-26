export const CABIN =
  "M120 96a16 16 0 0 1 16-16h48a16 16 0 0 1 16 16v103l40-33a25 25 0 0 1 32 0l109 90a30 30 0 0 1 11 23v137a16 16 0 0 1-16 16h-48a16 16 0 0 1-16-16V298l-56-46-56 46v118a16 16 0 0 1-16 16h-48a16 16 0 0 1-16-16z";

export function LogoMark() {
  return (
    <svg viewBox="0 0 512 512" className="size-9" aria-hidden>
      <rect width="512" height="512" rx="116" className="fill-accent" />
      <path d={CABIN} className="fill-on-accent" />
      <circle cx="256" cy="380" r="46" className="fill-window" />
    </svg>
  );
}

export function Logo() {
  return (
    <div className="flex items-center gap-2.5">
      <LogoMark />
      <span className="poster pb-1 text-4xl">hytte</span>
    </div>
  );
}
