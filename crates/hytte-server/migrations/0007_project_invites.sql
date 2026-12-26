CREATE TABLE project_invites (
  id BLOB PRIMARY KEY,
  project_id BLOB NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  email TEXT NOT NULL,
  role TEXT NOT NULL CHECK (role IN ('owner', 'editor', 'viewer')),
  invited_by BLOB REFERENCES users(id) ON DELETE SET NULL,
  user_id BLOB REFERENCES users(id) ON DELETE CASCADE,
  UNIQUE (project_id, email)
) STRICT;

CREATE INDEX project_invites_user_id ON project_invites(user_id);

ALTER TABLE invites ADD COLUMN project_invite_id BLOB REFERENCES project_invites(id) ON DELETE CASCADE;

CREATE UNIQUE INDEX invites_project_invite_id ON invites(project_invite_id);
