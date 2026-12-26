CREATE TABLE events (
  id BLOB PRIMARY KEY,
  calendar_id BLOB NOT NULL REFERENCES calendars(id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  description TEXT NOT NULL,
  location TEXT NOT NULL,
  schedule TEXT NOT NULL,
  first_day TEXT NOT NULL,
  last_day TEXT
) STRICT;

CREATE INDEX events_calendar_id ON events(calendar_id);

CREATE TABLE event_exceptions (
  event_id BLOB NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  date TEXT NOT NULL,
  cancelled INTEGER NOT NULL CHECK (cancelled IN (0, 1)),
  changes TEXT NOT NULL,
  PRIMARY KEY (event_id, date)
) STRICT, WITHOUT ROWID;
