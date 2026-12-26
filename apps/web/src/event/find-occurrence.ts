import { type Occurrence, occurrenceOn } from "../calendar/occurrences";
import { type Project, useCopy } from "../copy/copy";
import { isDay } from "../time/days";

export function useOccurrence(id: string | undefined): Occurrence | undefined {
  const projects = useCopy((copy) => copy.projects);
  return id === undefined ? undefined : findOccurrence(projects, id);
}

function findOccurrence(projects: Project[], id: string): Occurrence | undefined {
  const [eventId, date] = id.split("_");
  if (!isDay(date)) return undefined;
  for (const project of projects) {
    const event = project.events.find((candidate) => candidate.id === eventId);
    const calendar = project.calendars.find(({ id: known }) => known === event?.calendarId);
    if (event && calendar) return occurrenceOn({ project, event, calendar }, date);
  }
  return undefined;
}
