import { useCopy } from "../copy/copy";
import { useTexts } from "../texts";
import { invitation } from "../ui/invitation";
import { Page, Section } from "../ui/page";
import { EventInviteCard } from "./event-invite-card";
import { InviteAnswers } from "./invite-answers";
import { NewsList } from "./news-list";

export function InboxPage() {
  const texts = useTexts();
  const { projectInvites, eventInvites, news } = useCopy(({ inbox }) => inbox);
  return (
    <Page title={texts.inbox.title}>
      <Section title={texts.inbox.invites}>
        {projectInvites.length + eventInvites.length === 0 && (
          <p className="text-soft">{texts.inbox.noInvites}</p>
        )}
        <ul className="grid gap-3">
          {projectInvites.map((invite) => (
            <li key={invite.id} className="rounded-3xl bg-raised p-5">
              <h3 className="poster mb-4 text-3xl">{invitation(invite, texts)}</h3>
              <InviteAnswers inviteId={invite.id} />
            </li>
          ))}
          {eventInvites.map((invite) => (
            <EventInviteCard key={`${invite.eventId} ${invite.date}`} invite={invite} />
          ))}
        </ul>
      </Section>
      <Section title={texts.inbox.news}>
        {news.length === 0 && <p className="text-soft">{texts.inbox.empty}</p>}
        <NewsList news={news} />
      </Section>
    </Page>
  );
}
