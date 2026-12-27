import { useTexts } from "../texts";
import { ErrorText } from "../ui/error-text";
import { Section } from "../ui/page";
import { Toggle } from "../ui/toggle";
import { useAction } from "../ui/use-action";
import { turnOff, turnOn, useDevice } from "./device";

export function DeviceReminders() {
  const { reminders: texts } = useTexts();
  const { state } = useDevice();
  const { run, pending, error } = useAction();
  const hint = state === "noService" ? texts.noService : texts.where;
  return (
    <Section title={texts.title}>
      {state === "unsupported" || state === "blocked" ? (
        <p className="text-soft">{texts[state]}</p>
      ) : (
        <>
          <Toggle
            label={texts.onThisDevice}
            checked={state === "on"}
            onChange={(on) => run(on ? turnOn : turnOff)}
          />
          <p className="mt-1 text-soft">{pending ? texts.pending : hint}</p>
        </>
      )}
      <ErrorText>{error}</ErrorText>
    </Section>
  );
}
