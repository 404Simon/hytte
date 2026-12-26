import { useTexts } from "../texts";
import { Button } from "../ui/button";
import type { Scope } from "./scope";

interface Props {
  scopes: readonly Scope[];
  disabled: boolean;
  onChoose: (scope: Scope) => void;
}

export function ScopeButtons({ scopes, disabled, onChoose }: Props) {
  const { event: texts } = useTexts();
  return (
    <div className="grid gap-2">
      {scopes.map((scope) => (
        <Button key={scope} look="quiet" disabled={disabled} onClick={() => onChoose(scope)}>
          {texts.scopes[scope]}
        </Button>
      ))}
    </div>
  );
}
