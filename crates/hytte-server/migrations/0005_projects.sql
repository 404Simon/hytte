CREATE TABLE projects (
  id BLOB PRIMARY KEY,
  name TEXT,
  personal_of BLOB UNIQUE REFERENCES users(id) ON DELETE CASCADE,
  CHECK ((name IS NULL) = (personal_of IS NOT NULL))
) STRICT;

CREATE TABLE project_members (
  project_id BLOB NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  role TEXT NOT NULL CHECK (role IN ('owner', 'editor', 'viewer')),
  PRIMARY KEY (project_id, user_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX project_members_user_id ON project_members(user_id);

INSERT INTO projects (id, personal_of) SELECT randomblob(16), id FROM users;
INSERT INTO project_members (project_id, user_id, role) SELECT id, personal_of, 'owner' FROM projects;
