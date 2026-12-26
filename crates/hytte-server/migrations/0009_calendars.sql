CREATE TABLE calendars (
  id BLOB PRIMARY KEY,
  project_id BLOB NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  color TEXT NOT NULL,
  revision INTEGER NOT NULL DEFAULT 0,
  deleted_at INTEGER
) STRICT;

CREATE INDEX calendars_project_id ON calendars(project_id);

CREATE VIEW live_calendars AS SELECT * FROM calendars WHERE deleted_at IS NULL;
