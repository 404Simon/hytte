import { Link } from "@tanstack/react-router";
import { Inbox } from "lucide-react";

import { useCopy } from "../copy/copy";
import { useTexts } from "../texts";

interface Props {
  className: string;
  label?: boolean;
}

export function InboxLink({ className, label = false }: Props) {
  const { inbox: texts } = useTexts();
  const count = useCopy(
    ({ inbox }) =>
      inbox.projectInvites.length +
      inbox.eventInvites.length +
      inbox.news.filter(({ read }) => !read).length,
  );
  return (
    <Link to="/inbox" className={className}>
      <span className="relative">
        <Inbox size={22} />
        {count > 0 && (
          <span
            aria-hidden
            className="absolute -top-1.5 left-3 grid h-4.5 min-w-4.5 place-items-center rounded-full bg-accent px-1 text-[0.7rem] font-bold text-on-accent tabular-nums"
          >
            {count}
          </span>
        )}
      </span>
      <span className={label ? "" : "sr-only"}>{texts.title}</span>
      {count > 0 && <span className="sr-only">({count})</span>}
    </Link>
  );
}
