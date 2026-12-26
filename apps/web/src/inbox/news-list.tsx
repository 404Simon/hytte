import { Link } from "@tanstack/react-router";
import { useEffect, useEffectEvent, useState } from "react";

import { api } from "../api/client";
import type { NewsId } from "../api/schema";
import type { Inbox } from "../copy/copy";
import { useTexts } from "../texts";
import { localMoment } from "../time/clock";
import { useFormat } from "../time/format";
import { ErrorText } from "../ui/error-text";
import { useAction } from "../ui/use-action";
import { useNewsText } from "./use-news-text";

const SECOND = 1000;

type News = Inbox["news"][number];

export function NewsList({ news }: { news: News[] }) {
  const [readBefore] = useState(() => new Set(news.filter(({ read }) => read).map(({ id }) => id)));
  const newest = news.find(({ read }) => !read)?.id;
  const { run, error } = useAction();
  const markRead = useEffectEvent((until: NewsId) => {
    run(() => api.POST("/inbox/read", { body: { until } }));
  });

  useEffect(() => {
    if (newest !== undefined) markRead(newest);
  }, [newest]);

  return (
    <>
      <ErrorText>{error}</ErrorText>
      <ul className="-mx-3">
        {news.map((item) => (
          <NewsItem key={item.id} news={item} unread={!readBefore.has(item.id)} />
        ))}
      </ul>
    </>
  );
}

function NewsItem({ news, unread }: { news: News; unread: boolean }) {
  const { inbox } = useTexts();
  const { shortDay } = useFormat();
  const { title, detail, occurrence } = useNewsText()(news);
  const content = (
    <>
      <span
        className={`mt-2 size-2 shrink-0 rounded-full ${unread ? "bg-accent" : ""}`}
        {...(unread && { role: "img", "aria-label": inbox.unread })}
      />
      <span className="min-w-0 flex-1 wrap-break-word">
        <span className="block font-semibold">{title}</span>
        {detail !== undefined && <span className="block text-sm text-soft">{detail}</span>}
      </span>
      <time className="mt-0.5 text-sm text-faint">
        {shortDay(localMoment(news.createdAt * SECOND))}
      </time>
    </>
  );
  const row = "flex gap-3 rounded-2xl px-3 py-2.5";
  return (
    <li>
      {occurrence === undefined ? (
        <div className={row}>{content}</div>
      ) : (
        <Link to="/" search={{ event: occurrence }} className={`${row} hover:bg-hover`}>
          {content}
        </Link>
      )}
    </li>
  );
}
