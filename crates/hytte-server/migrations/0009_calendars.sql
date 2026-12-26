CREATE TABLE calendars (
  id BLOB PRIMARY KEY,
  project_id BLOB NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  color TEXT NOT NULL
) STRICT;

CREATE INDEX calendars_project_id ON calendars(project_id);
