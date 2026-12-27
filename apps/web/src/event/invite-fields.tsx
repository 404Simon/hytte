import { Plus, X } from "lucide-react";
import { type KeyboardEvent, useId, useRef } from "react";

import { fill, useTexts } from "../texts";
import { Field } from "../ui/field";
import { Toggle } from "../ui/toggle";
import { addGuest, type Draft } from "./draft";
import { useKnownGuests } from "./people";

interface Props {
  draft: Draft;
  onChange: (draft: Draft) => void;
}

export function InviteFields({ draft, onChange }: Props) {
  const { editor } = useTexts();
  const input = useRef<HTMLInputElement>(null);
  const suggestions = useId();
  const known = useKnownGuests();
  const { guests, newGuest, videoCall } = draft;

  function add() {
    if (input.current?.reportValidity() !== true) return;
    onChange(addGuest(draft));
    input.current.focus();
  }

  function addOnEnter(event: KeyboardEvent) {
    if (event.key !== "Enter" || newGuest === "") return;
    event.preventDefault();
    add();
  }

  return (
    <div className="grid gap-2">
      <div className="flex items-end gap-2">
        <div className="min-w-0 flex-1">
          <Field
            ref={input}
            label={editor.guests}
            type="email"
            autoComplete="off"
            enterKeyHint="done"
            placeholder={editor.guestExample}
            list={suggestions}
            value={newGuest}
            onChange={({ target }) => onChange({ ...draft, newGuest: target.value })}
            onKeyDown={addOnEnter}
          />
        </div>
        <button
          type="button"
          aria-label={editor.addGuest}
          onClick={add}
          className="grid size-12 shrink-0 place-items-center rounded-2xl bg-hover transition-colors hover:bg-lifted"
        >
          <Plus size={20} />
        </button>
      </div>
      <datalist id={suggestions}>
        {known
          .filter((email) => !guests.includes(email))
          .map((email) => (
            <option key={email}>{email}</option>
          ))}
      </datalist>
      {guests.length > 0 && (
        <ul aria-label={editor.guests}>
          {guests.map((email) => (
            <li key={email} className="flex items-center justify-between gap-2">
              <span className="truncate font-semibold">{email}</span>
              <button
                type="button"
                aria-label={fill(editor.removeGuest, { email })}
                onClick={() =>
                  onChange({ ...draft, guests: guests.filter((other) => other !== email) })
                }
                className="grid size-10 shrink-0 place-items-center rounded-full text-soft transition-colors hover:bg-hover"
              >
                <X size={18} />
              </button>
            </li>
          ))}
        </ul>
      )}
      <p className="text-sm text-soft">{editor.guestHint}</p>
      <Toggle
        label={editor.videoCall}
        checked={videoCall}
        onChange={(checked) => onChange({ ...draft, videoCall: checked })}
      />
    </div>
  );
}
