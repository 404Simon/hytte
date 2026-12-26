CREATE TABLE events (
  id BLOB PRIMARY KEY,
  calendar_id BLOB NOT NULL REFERENCES calendars(id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  description TEXT NOT NULL,
  location TEXT NOT NULL,
  schedule TEXT NOT NULL,
  first_day TEXT NOT NULL,
  last_day TEXT,
  deleted_at INTEGER
) STRICT;

CREATE INDEX events_calendar_id ON events(calendar_id);

CREATE TABLE event_exceptions (
  event_id BLOB NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  date TEXT NOT NULL,
  cancelled_at INTEGER,
  changes TEXT NOT NULL,
  PRIMARY KEY (event_id, date)
) STRICT, WITHOUT ROWID;

CREATE VIEW live_events AS
SELECT events.*, project_id FROM events JOIN live_calendars ON live_calendars.id = calendar_id
WHERE events.deleted_at IS NULL;
