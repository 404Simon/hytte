CREATE TABLE events (
  id BLOB PRIMARY KEY,
  calendar_id BLOB NOT NULL REFERENCES calendars(id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  description TEXT NOT NULL,
  location TEXT NOT NULL,
  schedule TEXT NOT NULL,
  first_day TEXT NOT NULL,
  last_day TEXT,
  revision INTEGER NOT NULL DEFAULT 0,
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

CREATE VIEW exceptions_by_event AS
SELECT id AS event_id, (
  SELECT json_group_array(json_object(
    'date', date,
    'cancelled', json(iif(cancelled_at IS NULL, 'false', 'true')),
    'changes', json(changes)
  )) FROM event_exceptions WHERE event_id = events.id
) AS exceptions
FROM events;
