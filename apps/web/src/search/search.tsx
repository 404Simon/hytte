import { Dialog as Base } from "@base-ui/react/dialog";
import { ListFilter, Search as SearchIcon, X } from "lucide-react";
import { type KeyboardEvent, useEffect, useMemo, useRef, useState } from "react";

import type { ProjectId } from "../api/schema";
import { useCopy } from "../copy/copy";
import { type Member, useMembersByProject } from "../project/members";
import { useProjectName } from "../project/use-project-name";
import { useSession } from "../session";
import { useTexts } from "../texts";
import { useNow } from "../time/clock";
import { Button } from "../ui/button";
import { Modal } from "../ui/modal";
import { FilterPanel } from "./filter-panel";
import { countFilters, NO_FILTERS } from "./filters";
import { createSearch } from "./find-events";
import { Results } from "./results";
import { closeSearch, useSearchDialog } from "./use-search";

const NOBODY: ReadonlyMap<ProjectId, Member[]> = new Map();

export function Search() {
  const { open } = useSearchDialog();
  if (!open) return null;
  return (
    <Modal
      open
      onClose={closeSearch}
      className="fixed inset-0 z-8 mx-auto bg-popup shadow-2xl transition-opacity duration-200 ease-out data-starting-style:opacity-0 fold:top-[10dvh] fold:bottom-auto fold:max-h-[80dvh] fold:max-w-2xl fold:rounded-[2rem]"
    >
      <SearchPanel />
    </Modal>
  );
}

function SearchPanel() {
  const { search: texts, common } = useTexts();
  const [text, setText] = useState("");
  const panel = useRef<HTMLDivElement>(null);
  const field = useRef<HTMLInputElement>(null);
  useEffect(() => queueMicrotask(() => field.current?.focus()), []);
  const [filters, setFilters] = useState(NO_FILTERS);
  const [filtering, setFiltering] = useState(false);
  const { data: members = NOBODY, error: membersError } = useMembersByProject();
  const ownEmail = useSession(({ user }) => user?.email);
  const search = useSearch();
  const now = useNow();
  const active = countFilters(filters);
  const idle = text.trim() === "" && active === 0;
  const found = useMemo(
    () => (idle ? undefined : search({ text, filters, members, ownEmail, now })),
    [idle, search, text, filters, members, ownEmail, now],
  );

  const stops = () => [...(panel.current?.querySelectorAll<HTMLElement>("[data-stop]") ?? [])];

  function moveFocus(event: KeyboardEvent) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    const all = stops();
    const current = all.findIndex((stop) => stop === document.activeElement);
    if (step === undefined || current === -1) return;
    event.preventDefault();
    all[current + step]?.focus();
  }

  return (
    <div ref={panel} onKeyDown={moveFocus} role="presentation">
      <Base.Title className="sr-only">{texts.title}</Base.Title>
      <search className="sticky top-0 z-1 block bg-popup p-4 pt-[max(1rem,env(safe-area-inset-top))]">
        <form
          onSubmit={(event) => {
            event.preventDefault();
            stops()[1]?.click();
          }}
          className="flex items-center gap-2"
        >
          <label className="flex h-12 min-w-0 flex-1 items-center gap-3 rounded-full bg-hover px-4 has-focus-visible:outline-2 has-focus-visible:outline-accent">
            <SearchIcon size={20} className="shrink-0 text-soft" />
            <input
              type="search"
              aria-label={texts.field}
              placeholder={texts.field}
              enterKeyHint="search"
              autoComplete="off"
              value={text}
              onChange={({ target }) => setText(target.value)}
              ref={field}
              data-initial-focus
              data-stop
              className="min-w-0 flex-1 text-base outline-none placeholder:text-faint [&::-webkit-search-cancel-button]:hidden"
            />
          </label>
          <button
            type="button"
            aria-expanded={filtering}
            onClick={() => setFiltering(!filtering)}
            className="relative grid size-12 shrink-0 place-items-center rounded-full text-soft hover:bg-hover aria-expanded:bg-hover aria-expanded:text-ink"
          >
            <ListFilter size={20} />
            <span className="sr-only">{texts.filters}</span>
            {active > 0 && (
              <span
                aria-hidden
                className="absolute top-1 right-1 grid size-4.5 place-items-center rounded-full bg-accent text-[0.7rem] font-bold text-on-accent tabular-nums"
              >
                {active}
              </span>
            )}
            {active > 0 && <span className="sr-only">({active})</span>}
          </button>
          <Base.Close
            aria-label={common.close}
            className="grid size-12 shrink-0 place-items-center rounded-full text-soft hover:bg-hover"
          >
            <X size={20} />
          </Base.Close>
        </form>
      </search>
      <div className="px-4 pb-[max(1rem,env(safe-area-inset-bottom))]">
        {filtering && (
          <FilterPanel
            filters={filters}
            members={[...members.values()].flat()}
            membersError={membersError}
            onChange={setFilters}
          />
        )}
        {active > 0 && (
          <Button look="quiet" onClick={() => setFilters(NO_FILTERS)} className="mb-4">
            {texts.clear}
          </Button>
        )}
        {found === undefined ? (
          <p className="py-3 text-faint">{texts.hint}</p>
        ) : (
          <Results key={JSON.stringify([text, filters])} found={found} />
        )}
      </div>
    </div>
  );
}

function useSearch() {
  const projects = useCopy((copy) => copy.projects);
  const nameOf = useProjectName();
  const { calendar } = useTexts();
  return useMemo(() => createSearch(projects, nameOf, calendar), [projects, nameOf, calendar]);
}
