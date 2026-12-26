import { fill, type Texts } from "../texts";

export function invitation(
  { invitedBy, projectName }: { invitedBy?: string | null | undefined; projectName: string },
  { invites }: Texts,
): string {
  return invitedBy == null
    ? fill(invites.project, { project: projectName })
    : fill(invites.projectBy, { inviter: invitedBy, project: projectName });
}
