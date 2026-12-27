import {
  CircleDashed,
  DoorOpen,
  ExternalLink as LinkIcon,
  Lock,
  Paperclip,
  Phone,
  UserRound,
  Video,
} from "lucide-react";

import type { Schemas } from "../api/client";
import { fill, useTexts } from "../texts";
import { ExternalLink } from "../ui/external-link";
import { Row } from "./row";

type Extras = Schemas["Extras"];

export function JoinButton({ calls }: Pick<Extras, "calls">) {
  const { event: texts } = useTexts();
  const video = calls.find(({ kind }) => kind === "video");
  if (video === undefined) return null;
  return (
    <div className="mt-6">
      <ExternalLink
        href={video.url}
        className="grid h-11 place-items-center rounded-full bg-accent px-5 font-bold text-on-accent transition ease-out hover:brightness-105 active:scale-97"
      >
        {texts.join}
      </ExternalLink>
      <Code code={video.code} />
    </div>
  );
}

export function ExtraRows({ extras }: { extras: Extras }) {
  const { event: texts } = useTexts();
  const { organizer, creator, rooms, calls, attachments, url } = extras;
  return (
    <>
      {extras.callRequested && <Row icon={<Video size={20} />}>{texts.callRequested}</Row>}
      {rooms.length > 0 && <Row icon={<DoorOpen size={20} />}>{rooms.join("\n")}</Row>}
      {calls
        .filter(({ kind }) => kind !== "video")
        .map((call) => (
          <Row key={call.url} icon={<Phone size={20} />}>
            <ExternalLink href={call.url} className="underline">
              {call.kind === "more" ? texts.moreCalls : (call.label ?? call.url)}
            </ExternalLink>
            <Code code={call.code} />
          </Row>
        ))}
      {attachments.map((attachment) => (
        <Row key={attachment.url} icon={<Paperclip size={20} />}>
          <ExternalLink href={attachment.url} className="underline">
            {attachment.title || attachment.url}
          </ExternalLink>
        </Row>
      ))}
      {organizer != null && (
        <Row icon={<UserRound size={20} />}>{fill(texts.organizer, { name: organizer })}</Row>
      )}
      {creator != null && (
        <Row icon={<UserRound size={20} />}>{fill(texts.creator, { name: creator })}</Row>
      )}
      {extras.private && <Row icon={<Lock size={20} />}>{texts.private}</Row>}
      {extras.free && <Row icon={<CircleDashed size={20} />}>{texts.free}</Row>}
      {url != null && (
        <Row icon={<LinkIcon size={20} />}>
          <ExternalLink href={url} className="underline">
            {texts.openInGoogle}
          </ExternalLink>
        </Row>
      )}
    </>
  );
}

function Code({ code }: { code: string | null | undefined }) {
  const { event: texts } = useTexts();
  if (code == null) return null;
  return <span className="mt-1 block text-sm text-soft">{fill(texts.code, { code })}</span>;
}
