import type { Schemas } from "../api/client";
import { occurrenceId } from "../calendar/occurrences";
import type { Inbox } from "../copy/copy";
import { fill, useTexts } from "../texts";
import { useScheduleText } from "./use-schedule-text";

type News = Inbox["news"][number];
type Changed = Extract<News["content"], { kind: "eventChanged" }>;

interface NewsText {
  title: string;
  detail?: string;
  occurrence?: string;
}

export function useNewsText(): (news: News) => NewsText {
  const { inbox } = useTexts();
  const scheduleText = useScheduleText();

  function describeChange({ before, after }: Changed) {
    if (after.cancelled)
      return { text: inbox.cancelled, detail: scheduleText(before.schedule).text };
    if (before.cancelled)
      return { text: inbox.restored, detail: scheduleText(after.schedule).text };
    if (!sameSchedule(before, after)) {
      return {
        text: inbox.moved,
        detail: fill(inbox.change, {
          before: scheduleText(before.schedule).text,
          after: scheduleText(after.schedule).text,
        }),
      };
    }
    return {
      text: inbox.relocated,
      detail: fill(inbox.change, {
        before: before.location || inbox.noPlace,
        after: after.location || inbox.noPlace,
      }),
    };
  }

  return ({ content, causedBy, itemId, date }) => {
    const name = causedBy ?? inbox.someone;
    switch (content.kind) {
      case "calendar": {
        const text = content.deleted ? inbox.calendarDeleted : inbox.calendarRestored;
        return { title: fill(text, { name, title: content.name }) };
      }
      case "eventAnswered": {
        const title = fill(inbox.answered[content.answer ?? "none"], {
          name,
          title: content.title,
        });
        return { title, ...(date != null && { occurrence: occurrenceId(itemId, date) }) };
      }
      case "eventChanged": {
        const { text, detail } = describeChange(content);
        const day = date ?? scheduleText(content.after.schedule).date;
        return {
          title: fill(text, { name, title: content.title }),
          detail,
          ...(!content.after.cancelled && { occurrence: occurrenceId(itemId, day) }),
        };
      }
    }
  };
}

function sameSchedule(a: Schemas["EventDetails"], b: Schemas["EventDetails"]): boolean {
  return JSON.stringify(a.schedule) === JSON.stringify(b.schedule);
}
