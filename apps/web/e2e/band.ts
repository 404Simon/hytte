import { expect, type Locator, type Page } from "@playwright/test";

import { newEventId } from "../src/api/event-id";
import { required, type Schemas } from "../src/api/client";
import { asDay } from "../src/time/days";
import { asMoment } from "../src/time/moments";
import { apiOf, createPerson, logIn } from "./people";

const ZONE = "Europe/Berlin";

export function timed(day: string, start: string, end: string): Schemas["Span"] {
  const at = (time: string) => ({ local: asMoment(`${day}T${time}:00`), zone: ZONE });
  return { kind: "timed", start: at(start), end: at(end) };
}

function allDay(start: string, end: string): Schemas["Span"] {
  return { kind: "allDay", start: asDay(start), end: asDay(end) };
}

export async function openBand(page: Page) {
  const nina = await createPerson("Nina");
  const api = await apiOf(nina);
  const project = await required(api.POST("/projects", { body: { name: "Band" } }));
  const addCalendar = (name: string) =>
    required(
      api.POST("/projects/{id}/calendars", {
        params: { path: { id: project.id } },
        body: { name, color: "#a45bd6" },
      }),
    );
  const calendar = await addCalendar("Rehearsals");

  const createEvent = (
    event: Partial<Schemas["CreateEvent"]> & Pick<Schemas["CreateEvent"], "title" | "schedule">,
  ) => api.POST("/events", { body: { id: newEventId(), calendarId: calendar.id, ...event } });

  const createToday = (title: string) =>
    createEvent({ title, schedule: { span: timed("2037-12-26", "15:00", "16:30") } });

  const rehearsal = newEventId();
  await createEvent({
    id: rehearsal,
    title: "Rehearsal",
    location: "Studio 4",
    schedule: {
      span: timed("2037-12-01", "19:00", "21:30"),
      repeat: { rule: "FREQ=WEEKLY", end: { kind: "never" } },
    },
  });
  await createEvent({ title: "Recording", schedule: { span: allDay("2037-12-28", "2038-01-02") } });

  await page.clock.setFixedTime("2037-12-26T12:00:00Z");
  await page.goto("/login");
  await logIn(page, nina);
  await expect(page.getByRole("heading", { level: 1 })).toContainText("December");

  async function addMember(name: string, role: Schemas["ProjectRole"]) {
    const member = await createPerson(name);
    const params = { path: { id: project.id } };
    const invite = await required(
      api.POST("/projects/{id}/invites", { params, body: { email: member.email, role } }),
    );
    const theirs = await apiOf(member);
    await theirs.POST("/project-invites/{id}/accept", { params: { path: { id: invite.id } } });
    return { ...member, api: theirs };
  }

  return {
    nina,
    api,
    project,
    calendar,
    addCalendar,
    createEvent,
    createToday,
    addMember,
    rehearsal,
  };
}

export async function openAgenda(page: Page) {
  const band = await openBand(page);
  await page.getByRole("link", { name: "Agenda" }).click();
  return band;
}

export function eventOn(page: Page, day: string, name: string) {
  return page.getByRole("region", { name: day }).getByRole("link", { name });
}

export function overflowOf(element: Locator) {
  return element.evaluate(({ scrollWidth, clientWidth }) => scrollWidth - clientWidth);
}
