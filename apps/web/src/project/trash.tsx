import { useCallback } from "react";

import { api, required, type Schemas } from "../api/client";
import type { ProjectId } from "../api/schema";
import { change } from "../copy/sync";
import { useRemote } from "../copy/use-remote";
import { useTexts } from "../texts";
import { useFormat } from "../time/format";
import { Button } from "../ui/button";
import { ErrorText } from "../ui/error-text";
import { Section } from "../ui/page";
import { useAction } from "../ui/use-action";
import { Person } from "./person";

interface Item {
  id: string;
  name: string;
  detail: string;
  restore: () => Promise<unknown>;
}

export function Trash({ projectId }: { projectId: ProjectId }) {
  const { projects: texts } = useTexts();
  const { data, error: missing } = useTrash(projectId);
  const itemsOf = useItems(projectId);
  const { run, pending, error } = useAction();
  const items = data && itemsOf(data);
  return (
    <Section title={texts.trash}>
      <ErrorText>{error ?? missing}</ErrorText>
      {items && (
        <p className="mb-4 text-soft">{items.length === 0 ? texts.trashEmpty : texts.trashText}</p>
      )}
      <ul className="grid gap-4">
        {items?.map(({ id, name, detail, restore }) => (
          <Person key={id} name={name} detail={detail}>
            <Button look="quiet" disabled={pending} onClick={() => run(() => change(restore()))}>
              {texts.restore}
            </Button>
          </Person>
        ))}
      </ul>
    </Section>
  );
}

function useTrash(id: ProjectId) {
  return useRemote(
    useCallback(
      () => required(api.GET("/projects/{id}/trash", { params: { path: { id } } })),
      [id],
    ),
  );
}

function useItems(projectId: ProjectId): (trash: Schemas["Trash"]) => Item[] {
  const { calendars: texts } = useTexts();
  const { longDate } = useFormat();
  return ({ calendars, events, occurrences }) => [
    ...calendars.map(({ id, name }) => ({
      id,
      name,
      detail: texts.title,
      restore: () =>
        api.POST("/projects/{id}/calendars/{calendar_id}/restore", {
          params: { path: { id: projectId, calendar_id: id } },
        }),
    })),
    ...events.map(({ id, title, firstDay }) => ({
      id,
      name: title,
      detail: longDate(firstDay),
      restore: () => api.POST("/events/{id}/restore", { params: { path: { id } } }),
    })),
    ...occurrences.map(({ eventId, date, title }) => ({
      id: `${eventId}_${date}`,
      name: title,
      detail: longDate(date),
      restore: () =>
        api.POST("/events/{id}/occurrences/{date}/restore", {
          params: { path: { id: eventId, date } },
        }),
    })),
  ];
}
