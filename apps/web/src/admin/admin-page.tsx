import { useTexts } from "../texts";
import { Column, Page } from "../ui/page";
import { OpenInvites } from "./open-invites";
import { OwnersInvite } from "./owners-invite";
import { People } from "./people";
import { SharedProjects } from "./shared-projects";

export function AdminPage() {
  const { admin } = useTexts();
  return (
    <Page title={admin.title}>
      <Column>
        <People />
      </Column>
      <Column>
        <OpenInvites />
        <OwnersInvite />
        <SharedProjects />
      </Column>
    </Page>
  );
}
