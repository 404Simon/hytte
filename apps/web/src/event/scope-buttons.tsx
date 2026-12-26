import type { Occurrence } from "../calendar/occurrences";
import { useTexts } from "../texts";
import { Button } from "../ui/button";
import { type Scope, scopesOf } from "./scope";

interface Props {
  occurrence: Occurrence;
  disabled: boolean;
  onChoose: (scope: Scope) => void;
}

export function ScopeButtons({ occurrence, disabled, onChoose }: Props) {
  const { event: texts } = useTexts();
  return (
    <div className="grid gap-2">
      {scopesOf(occurrence).map((scope) => (
        <Button key={scope} look="quiet" disabled={disabled} onClick={() => onChoose(scope)}>
          {texts.scopes[scope]}
        </Button>
      ))}
    </div>
  );
}
