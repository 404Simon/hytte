CREATE TABLE item_revisions (
  project_id BLOB NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  item_id BLOB NOT NULL,
  revision INTEGER NOT NULL,
  removed INTEGER NOT NULL CHECK (removed IN (0, 1)),
  PRIMARY KEY (project_id, item_id)
) STRICT, WITHOUT ROWID;

INSERT INTO item_revisions SELECT project_id, item_id, revision, 1 FROM removals;
INSERT INTO item_revisions SELECT project_id, id, revision, 0 FROM live_calendars;
INSERT INTO item_revisions SELECT project_id, id, revision, 0 FROM live_events;

DROP TABLE removals;
ALTER TABLE calendars DROP COLUMN revision;
ALTER TABLE events DROP COLUMN revision;
