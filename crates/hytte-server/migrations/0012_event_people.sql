ALTER TABLE events ADD COLUMN for_everyone INTEGER NOT NULL DEFAULT 1 CHECK (for_everyone IN (0, 1));

CREATE TABLE event_participants (
  event_id BLOB NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  PRIMARY KEY (event_id, user_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX event_participants_user_id ON event_participants(user_id);

CREATE TABLE event_answers (
  event_id BLOB NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  date TEXT NOT NULL,
  answer TEXT NOT NULL CHECK (answer IN ('yes', 'no', 'maybe')),
  PRIMARY KEY (event_id, user_id, date)
) STRICT, WITHOUT ROWID;

CREATE INDEX event_answers_user_id ON event_answers(user_id);
