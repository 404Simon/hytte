import { useTexts } from "../texts";
import { TextLink } from "../ui/text-link";
import { useDevice } from "./device";

export function DeviceHint() {
  const { reminders: texts } = useTexts();
  const { state } = useDevice();
  if (state === "on") return null;
  return (
    <p className="text-sm text-soft">
      {texts.deviceOff}
      <span className="whitespace-nowrap">
        <TextLink to="/settings">{texts.openSettings}</TextLink>
      </span>
    </p>
  );
}
