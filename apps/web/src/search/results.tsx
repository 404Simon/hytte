import { useState } from "react";

import type { Occurrence } from "../calendar/occurrences";
import { fill, useTexts } from "../texts";
import { Button } from "../ui/button";
import type { Found } from "./find-events";
import { ResultLink } from "./result-link";

const STEP = 30;

export function Results({ found: { upcoming, past } }: { found: Found }) {
  const { search } = useTexts();
  const [limit, setLimit] = useState(STEP);
  const count = upcoming.length + past.length;
  return (
    <>
      <output className={count === 0 ? "block py-3 text-faint" : "sr-only"}>
        {count === 0 ? search.nothing : fill(search.count, { count: String(count) })}
      </output>
      <ResultList title={search.upcoming} occurrences={upcoming.slice(0, limit)} />
      <ResultList
        title={search.past}
        occurrences={past.slice(0, Math.max(0, limit - upcoming.length))}
      />
      {count > limit && (
        <Button look="quiet" onClick={() => setLimit(limit + STEP)} className="mt-4 w-full">
          {search.more}
        </Button>
      )}
    </>
  );
}

function ResultList({ title, occurrences }: { title: string; occurrences: Occurrence[] }) {
  if (occurrences.length === 0) return null;
  return (
    <section aria-label={title} className="not-first-of-type:mt-6">
      <h3 className="mb-2 text-sm font-bold text-soft">{title}</h3>
      <ul className="grid gap-2">
        {occurrences.map((occurrence) => (
          <li key={occurrence.id}>
            <ResultLink occurrence={occurrence} />
          </li>
        ))}
      </ul>
    </section>
  );
}
