import { useState } from "react";

import { api, required } from "../api/client";
import { useRemote } from "../copy/use-remote";
import { change } from "../copy/sync";
import { Person } from "../project/person";
import type { User } from "../session";
import { fill, useTexts } from "../texts";
import { Button } from "../ui/button";
import { ConfirmDialog } from "../ui/confirm-dialog";
import { Dialog } from "../ui/dialog";
import { ErrorText } from "../ui/error-text";
import { LinkField } from "../ui/link-field";
import { Section } from "../ui/page";
import { Select } from "../ui/select";
import { useAction } from "../ui/use-action";

const loadPeople = () => required(api.GET("/users"));

export function People() {
  const { admin: texts } = useTexts();
  const { data: people = [], error: missing } = useRemote(loadPeople);
  const { run, pending, error } = useAction({ 409: texts.lastAdmin });
  const [removing, setRemoving] = useState<User | null>(null);
  const [reset, setReset] = useState<{ name: string; token: string } | null>(null);

  async function createReset({ id, name }: User) {
    const { token } = await required(
      api.POST("/users/{id}/password-reset", { params: { path: { id } } }),
    );
    setReset({ name, token });
  }

  return (
    <Section title={texts.people}>
      <ErrorText>{error ?? missing}</ErrorText>
      <ul className="grid gap-5">
        {people.map((person) => (
          <Person key={person.id} name={person.name} detail={person.email}>
            <Select
              label={fill(texts.roleOf, { name: person.name })}
              options={texts.roles}
              value={person.role}
              disabled={pending}
              onChoose={(role) => run(() => changeRole(person, role))}
            />
            <Button look="quiet" disabled={pending} onClick={() => run(() => createReset(person))}>
              {texts.reset}
            </Button>
            <Button look="quiet" onClick={() => setRemoving(person)}>
              {texts.remove}
            </Button>
          </Person>
        ))}
      </ul>
      <Dialog open={reset !== null} onClose={() => setReset(null)} title={texts.reset}>
        {reset && (
          <>
            <p className="mb-4">{fill(texts.resetFor, { name: reset.name })}</p>
            <LinkField path={`/reset-password#${reset.token}`} />
          </>
        )}
      </Dialog>
      {removing && (
        <ConfirmDialog
          open
          onClose={() => setRemoving(null)}
          title={fill(texts.removeTitle, { name: removing.name })}
          text={texts.removeText}
          confirm={texts.remove}
          messages={{ 409: texts.lastAdmin }}
          onConfirm={() => remove(removing)}
        />
      )}
    </Section>
  );
}

function changeRole({ id }: User, role: User["role"]) {
  return change(api.PATCH("/users/{id}", { params: { path: { id } }, body: { role } }));
}

function remove({ id }: User) {
  return change(api.DELETE("/users/{id}", { params: { path: { id } } }));
}
