import { useState } from "react";

import { api } from "../api/client";
import type { ProjectId, ProjectInviteId } from "../api/schema";
import { change } from "../copy/sync";
import { useSession } from "../session";
import { fill, useTexts } from "../texts";
import { Button } from "../ui/button";
import { ConfirmDialog } from "../ui/confirm-dialog";
import { ErrorText } from "../ui/error-text";
import { Section } from "../ui/page";
import { Select } from "../ui/select";
import { useAction } from "../ui/use-action";
import { InviteDialog } from "./invite-dialog";
import { type Member, type ProjectRole, useInvites, useMembers } from "./members";
import { Person } from "./person";

interface Props {
  projectId: ProjectId;
  projectName: string;
  manages: boolean;
}

export function MemberList({ projectId, projectName, manages }: Props) {
  const { projects: texts } = useTexts();
  const { data: members = [], error: missing } = useMembers(projectId);
  const userId = useSession(({ user }) => user?.id);
  const { run, pending, error } = useAction({ 409: texts.lastOwner });
  const [inviting, setInviting] = useState(false);
  const [leaving, setLeaving] = useState<Member | null>(null);
  const leaves = leaving?.id === userId;

  function changeRole({ id }: Member, role: ProjectRole) {
    const params = { path: { id: projectId, user_id: id } };
    return change(api.PATCH("/projects/{id}/members/{user_id}", { params, body: { role } }));
  }

  function remove({ id }: Member) {
    const params = { path: { id: projectId, user_id: id } };
    return change(api.DELETE("/projects/{id}/members/{user_id}", { params }));
  }

  return (
    <Section
      title={texts.members}
      action={
        manages && (
          <Button look="quiet" onClick={() => setInviting(true)}>
            {texts.invite}
          </Button>
        )
      }
    >
      <ErrorText>{error ?? missing}</ErrorText>
      <ul className="grid gap-4">
        {members.map((member) => (
          <Person key={member.id} name={member.name} detail={member.email}>
            {manages ? (
              <Select
                label={fill(texts.roleOf, { name: member.name })}
                options={texts.roles}
                value={member.role}
                disabled={pending}
                onChoose={(role) => run(() => changeRole(member, role))}
              />
            ) : (
              <span className="text-sm text-soft">{texts.roles[member.role]}</span>
            )}
            {(manages || member.id === userId) && (
              <Button look="quiet" onClick={() => setLeaving(member)}>
                {member.id === userId ? texts.leave : texts.remove}
              </Button>
            )}
          </Person>
        ))}
      </ul>
      {manages && <PendingInvites projectId={projectId} />}
      <InviteDialog open={inviting} onClose={() => setInviting(false)} projectId={projectId} />
      {leaving !== null && (
        <ConfirmDialog
          open
          onClose={() => setLeaving(null)}
          title={
            leaves
              ? fill(texts.leaveTitle, { project: projectName })
              : fill(texts.removeTitle, { name: leaving.name })
          }
          text={texts.removeText}
          confirm={leaves ? texts.leave : texts.remove}
          messages={{ 409: texts.lastOwner }}
          onConfirm={() => remove(leaving)}
        />
      )}
    </Section>
  );
}

function PendingInvites({ projectId }: { projectId: ProjectId }) {
  const { projects: texts } = useTexts();
  const { data: invites = [], error: missing } = useInvites(projectId);
  const { run, pending, error } = useAction();

  function revoke(inviteId: ProjectInviteId) {
    const params = { path: { id: projectId, invite_id: inviteId } };
    return change(api.DELETE("/projects/{id}/invites/{invite_id}", { params }));
  }

  return (
    <>
      <ErrorText>{error ?? missing}</ErrorText>
      <ul className="mt-4 grid gap-4">
        {invites.map(({ id, email, role }) => (
          <Person key={id} name={email} detail={`${texts.invited} · ${texts.roles[role]}`}>
            <Button look="quiet" disabled={pending} onClick={() => run(() => revoke(id))}>
              {texts.revoke}
            </Button>
          </Person>
        ))}
      </ul>
    </>
  );
}
