import { Plus } from "lucide-react";
import { useState } from "react";

import { api, required, type Schemas } from "../api/client";
import type { SubscriptionId } from "../api/schema";
import { useRemote } from "../copy/use-remote";
import { fill, useTexts } from "../texts";
import { localMoment } from "../time/clock";
import { useFormat } from "../time/format";
import { Button } from "../ui/button";
import { ErrorText } from "../ui/error-text";
import { Section } from "../ui/page";
import { SubscribeDialog } from "./subscribe-dialog";
import { SubscriptionDialog } from "./subscription-dialog";

const SECOND = 1000;
const loadSubscriptions = () => required(api.GET("/subscriptions"));

export function Subscriptions() {
  const { subscriptions: texts } = useTexts();
  const { data: subscriptions = [], error } = useRemote(loadSubscriptions);
  const [creating, setCreating] = useState(false);
  const [openId, setOpenId] = useState<SubscriptionId | null>(null);
  const statusOf = useStatus();

  return (
    <Section
      title={texts.title}
      action={
        <Button look="quiet" aria-label={texts.create} onClick={() => setCreating(true)}>
          <Plus size={20} />
        </Button>
      }
    >
      <ErrorText>{error}</ErrorText>
      <p className="mb-4 text-soft">{texts.text}</p>
      <ul className="grid gap-2">
        {subscriptions.map((subscription) => (
          <li key={subscription.id}>
            <button
              type="button"
              onClick={() => setOpenId(subscription.id)}
              style={{ "--calendar": subscription.color }}
              className="calendar-color w-full rounded-[17px] bg-(--slab) px-4 py-3 text-left text-(--slab-ink) transition ease-out hover:brightness-105 active:scale-98"
            >
              <span className="poster block text-3xl">{subscription.name}</span>
              <span className="block text-sm font-semibold text-(--slab-soft)">
                {statusOf(subscription)}
              </span>
              {subscription.unreadable > 0 && (
                <span className="block text-sm font-semibold text-(--slab-soft)">
                  {fill(texts.unreadable, { count: String(subscription.unreadable) })}
                </span>
              )}
            </button>
          </li>
        ))}
      </ul>
      <SubscribeDialog open={creating} onClose={() => setCreating(false)} />
      <SubscriptionDialog
        key={openId}
        subscription={subscriptions.find(({ id }) => id === openId)}
        onClose={() => setOpenId(null)}
      />
    </Section>
  );
}

function useStatus(): (subscription: Schemas["Subscription"]) => string {
  const { subscriptions: texts } = useTexts();
  const { shortDay, time } = useFormat();
  return ({ failed, loadedAt }) => {
    const at = localMoment(loadedAt * SECOND);
    return fill(failed ? texts.failed : texts.loaded, { day: shortDay(at), time: time(at) });
  };
}
