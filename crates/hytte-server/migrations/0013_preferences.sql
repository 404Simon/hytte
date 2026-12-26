CREATE TABLE calendar_preferences (
  calendar_id BLOB NOT NULL REFERENCES calendars(id) ON DELETE CASCADE,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  preferences TEXT NOT NULL,
  PRIMARY KEY (calendar_id, user_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX calendar_preferences_user_id ON calendar_preferences(user_id);

CREATE TABLE event_reminders (
  event_id BLOB NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  reminders TEXT NOT NULL,
  PRIMARY KEY (event_id, user_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX event_reminders_user_id ON event_reminders(user_id);
