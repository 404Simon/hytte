ALTER TABLE events ADD COLUMN created_by BLOB REFERENCES users(id) ON DELETE SET NULL;
ALTER TABLE event_participants ADD COLUMN invited_by BLOB REFERENCES users(id) ON DELETE SET NULL;

CREATE INDEX events_created_by ON events(created_by);
CREATE INDEX event_participants_invited_by ON event_participants(invited_by);

CREATE TABLE news (
  id BLOB PRIMARY KEY,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  event_id BLOB NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  date TEXT NOT NULL,
  caused_by BLOB REFERENCES users(id) ON DELETE SET NULL,
  content TEXT NOT NULL,
  created_at INTEGER NOT NULL DEFAULT (unixepoch()),
  read_at INTEGER
) STRICT;

CREATE INDEX news_user_id ON news(user_id);
CREATE INDEX news_event_id ON news(event_id);
CREATE INDEX news_caused_by ON news(caused_by);
