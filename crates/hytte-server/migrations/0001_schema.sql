CREATE TABLE settings (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  owners_invite_new_people INTEGER NOT NULL CHECK (owners_invite_new_people IN (0, 1)),
  reminded_until INTEGER NOT NULL DEFAULT 0
) STRICT;

INSERT INTO settings (id, owners_invite_new_people) VALUES (1, 1);

CREATE TABLE users (
  id BLOB PRIMARY KEY,
  email TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL,
  password_hash TEXT NOT NULL,
  role TEXT NOT NULL CHECK (role IN ('admin', 'member')),
  language TEXT NOT NULL CHECK (language IN ('de', 'en')),
  sidebar TEXT NOT NULL DEFAULT '{"projectOrder":[],"calendarOrder":[],"hiddenProjects":[],"hiddenCalendars":[]}',
  created_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;

CREATE TABLE sessions (
  token_hash BLOB PRIMARY KEY,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  last_used_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;

CREATE INDEX sessions_user_id ON sessions(user_id);

CREATE VIEW active_sessions AS
SELECT * FROM sessions WHERE last_used_at > unixepoch('now', '-90 days');

CREATE TABLE push_devices (
  token_hash BLOB PRIMARY KEY REFERENCES sessions(token_hash) ON DELETE CASCADE,
  endpoint TEXT NOT NULL UNIQUE,
  public_key BLOB NOT NULL,
  secret BLOB NOT NULL,
  zone TEXT NOT NULL
) STRICT;

CREATE TABLE password_resets (
  user_id BLOB PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
  token_hash BLOB NOT NULL UNIQUE,
  expires_at INTEGER NOT NULL
) STRICT;

CREATE TABLE projects (
  id BLOB PRIMARY KEY,
  name TEXT,
  personal_of BLOB UNIQUE REFERENCES users(id) ON DELETE CASCADE,
  revision INTEGER NOT NULL DEFAULT 0,
  CHECK ((name IS NULL) = (personal_of IS NOT NULL))
) STRICT;

CREATE TABLE project_members (
  project_id BLOB NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  role TEXT NOT NULL CHECK (role IN ('owner', 'editor', 'viewer')),
  joined_at_ms INTEGER NOT NULL,
  PRIMARY KEY (project_id, user_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX project_members_user_id ON project_members(user_id);

CREATE TABLE project_invites (
  id BLOB PRIMARY KEY,
  project_id BLOB NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  email TEXT NOT NULL,
  role TEXT NOT NULL CHECK (role IN ('owner', 'editor', 'viewer')),
  invited_by BLOB REFERENCES users(id) ON DELETE SET NULL,
  user_id BLOB REFERENCES users(id) ON DELETE CASCADE,
  UNIQUE (project_id, email)
) STRICT;

CREATE INDEX project_invites_user_id ON project_invites(user_id);

CREATE TABLE invites (
  id BLOB PRIMARY KEY,
  token_hash BLOB NOT NULL UNIQUE,
  email TEXT,
  project_invite_id BLOB UNIQUE REFERENCES project_invites(id) ON DELETE CASCADE,
  expires_at INTEGER NOT NULL
) STRICT;

CREATE TABLE item_revisions (
  project_id BLOB NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  item_id BLOB NOT NULL,
  revision INTEGER NOT NULL,
  removed INTEGER NOT NULL CHECK (removed IN (0, 1)),
  PRIMARY KEY (project_id, item_id)
) STRICT, WITHOUT ROWID;

CREATE TABLE subscriptions (
  id BLOB PRIMARY KEY,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  color TEXT NOT NULL,
  loaded_at INTEGER NOT NULL DEFAULT (unixepoch()),
  failed INTEGER NOT NULL DEFAULT 0 CHECK (failed IN (0, 1))
) STRICT;

CREATE INDEX subscriptions_user_id ON subscriptions(user_id);

CREATE TABLE ics_files (
  subscription_id BLOB PRIMARY KEY REFERENCES subscriptions(id) ON DELETE CASCADE,
  address TEXT NOT NULL,
  zone TEXT NOT NULL,
  content TEXT NOT NULL
) STRICT;

CREATE TABLE google_client (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  client_id TEXT NOT NULL,
  client_secret BLOB NOT NULL
) STRICT;

CREATE TABLE google_logins (
  state_hash BLOB PRIMARY KEY,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  redirect_uri TEXT NOT NULL,
  verifier TEXT NOT NULL,
  expires_at INTEGER NOT NULL
) STRICT;

CREATE INDEX google_logins_user_id ON google_logins(user_id);

CREATE TABLE google_accounts (
  id BLOB PRIMARY KEY,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  google_id TEXT NOT NULL,
  email TEXT NOT NULL,
  refresh_token BLOB NOT NULL,
  expired INTEGER NOT NULL DEFAULT 0 CHECK (expired IN (0, 1)),
  UNIQUE (user_id, google_id)
) STRICT;

CREATE TABLE google_calendars (
  subscription_id BLOB PRIMARY KEY REFERENCES subscriptions(id) ON DELETE CASCADE,
  account_id BLOB NOT NULL REFERENCES google_accounts(id) ON DELETE CASCADE,
  calendar_id TEXT NOT NULL,
  editable INTEGER NOT NULL CHECK (editable IN (0, 1)),
  zone TEXT NOT NULL,
  sync_token TEXT NOT NULL,
  UNIQUE (account_id, calendar_id)
) STRICT;

CREATE TABLE google_events (
  subscription_id BLOB NOT NULL REFERENCES google_calendars(subscription_id) ON DELETE CASCADE,
  id TEXT NOT NULL,
  resource TEXT NOT NULL,
  PRIMARY KEY (subscription_id, id)
) STRICT, WITHOUT ROWID;

CREATE TABLE unsent_removals (
  subscription_id BLOB NOT NULL REFERENCES subscriptions(id) ON DELETE CASCADE,
  source TEXT NOT NULL,
  PRIMARY KEY (subscription_id, source)
) STRICT, WITHOUT ROWID;

CREATE TABLE calendars (
  id BLOB PRIMARY KEY,
  project_id BLOB NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  color TEXT NOT NULL,
  subscription_id BLOB REFERENCES subscriptions(id) ON DELETE CASCADE,
  access TEXT CHECK (access IN ('busy', 'details', 'edit')),
  deleted_at INTEGER,
  UNIQUE (project_id, subscription_id),
  CHECK ((subscription_id IS NULL) = (access IS NULL))
) STRICT;

CREATE INDEX calendars_subscription_id ON calendars(subscription_id);

CREATE TRIGGER members_take_their_subscriptions_along AFTER DELETE ON project_members
BEGIN
  DELETE FROM calendars
  WHERE project_id = OLD.project_id
    AND subscription_id IN (SELECT id FROM subscriptions WHERE user_id = OLD.user_id);
END;

CREATE TRIGGER removed_members_take_their_invites_along AFTER DELETE ON project_members
BEGIN
  DELETE FROM project_invites WHERE project_id = OLD.project_id AND invited_by = OLD.user_id;
END;

CREATE TRIGGER former_owners_take_their_invites_along AFTER UPDATE OF role ON project_members
WHEN OLD.role = 'owner' AND NEW.role <> 'owner'
BEGIN
  DELETE FROM project_invites WHERE project_id = OLD.project_id AND invited_by = OLD.user_id;
END;

CREATE TRIGGER removed_users_take_their_invites_along BEFORE DELETE ON users
BEGIN
  DELETE FROM project_invites WHERE invited_by = OLD.id;
END;

CREATE TRIGGER unlinked_calendars_are_removed AFTER DELETE ON calendars
WHEN OLD.subscription_id IS NOT NULL
BEGIN
  UPDATE projects SET revision = revision + 1 WHERE id = OLD.project_id;
  INSERT OR REPLACE INTO item_revisions (project_id, item_id, revision, removed)
  SELECT id, OLD.id, revision, 1 FROM projects WHERE id = OLD.project_id;
END;

CREATE TABLE calendar_preferences (
  calendar_id BLOB NOT NULL REFERENCES calendars(id) ON DELETE CASCADE,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  preferences TEXT NOT NULL,
  PRIMARY KEY (calendar_id, user_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX calendar_preferences_user_id ON calendar_preferences(user_id);

CREATE TABLE events (
  id BLOB PRIMARY KEY,
  calendar_id BLOB NOT NULL REFERENCES calendars(id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  description TEXT NOT NULL,
  location TEXT NOT NULL,
  schedule TEXT NOT NULL,
  first_day TEXT NOT NULL,
  last_day TEXT,
  for_everyone INTEGER NOT NULL DEFAULT 1 CHECK (for_everyone IN (0, 1)),
  created_by BLOB REFERENCES users(id) ON DELETE SET NULL,
  deleted_at INTEGER
) STRICT;

CREATE INDEX events_calendar_id ON events(calendar_id);
CREATE INDEX events_created_by ON events(created_by);

CREATE TABLE imported_events (
  event_id BLOB PRIMARY KEY REFERENCES events(id) ON DELETE CASCADE,
  source TEXT NOT NULL,
  content TEXT,
  extras TEXT NOT NULL DEFAULT '[]',
  locked INTEGER NOT NULL DEFAULT 0 CHECK (locked IN (0, 1)),
  unsent INTEGER NOT NULL DEFAULT 0,
  moved_from BLOB REFERENCES subscriptions(id) ON DELETE SET NULL
) STRICT;

CREATE INDEX imported_events_moved_from ON imported_events(moved_from);

CREATE INDEX imported_events_unsent ON imported_events(event_id) WHERE unsent > 0;

CREATE TABLE event_exceptions (
  event_id BLOB NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  date TEXT NOT NULL,
  cancelled_at INTEGER,
  changes TEXT NOT NULL,
  for_everyone INTEGER CHECK (for_everyone IN (0, 1)),
  PRIMARY KEY (event_id, date)
) STRICT, WITHOUT ROWID;

CREATE TABLE event_participants (
  event_id BLOB NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  date TEXT NOT NULL,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  invited_by BLOB REFERENCES users(id) ON DELETE SET NULL,
  PRIMARY KEY (event_id, date, user_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX event_participants_user_id ON event_participants(user_id);
CREATE INDEX event_participants_invited_by ON event_participants(invited_by);

CREATE TABLE event_answers (
  event_id BLOB NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  date TEXT NOT NULL,
  answer TEXT NOT NULL CHECK (answer IN ('yes', 'no', 'maybe')),
  PRIMARY KEY (event_id, user_id, date)
) STRICT, WITHOUT ROWID;

CREATE INDEX event_answers_user_id ON event_answers(user_id);

CREATE TABLE event_reminders (
  event_id BLOB NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  reminders TEXT NOT NULL,
  PRIMARY KEY (event_id, user_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX event_reminders_user_id ON event_reminders(user_id);

CREATE TABLE news (
  id BLOB PRIMARY KEY,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  project_id BLOB NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  item_id BLOB NOT NULL,
  date TEXT NOT NULL,
  caused_by BLOB REFERENCES users(id) ON DELETE SET NULL,
  content TEXT NOT NULL,
  created_at INTEGER NOT NULL DEFAULT (unixepoch()),
  read_at INTEGER
) STRICT;

CREATE INDEX news_user_id ON news(user_id);
CREATE INDEX news_project_id ON news(project_id);
CREATE INDEX news_item_id ON news(item_id);
CREATE INDEX news_caused_by ON news(caused_by);

CREATE VIEW live_calendars AS SELECT * FROM calendars WHERE deleted_at IS NULL;

CREATE VIEW live_events AS
SELECT events.*, project_id, access, coalesce(locked, 0) AS locked
FROM events
JOIN live_calendars ON live_calendars.id = calendar_id
LEFT JOIN imported_events ON event_id = events.id
WHERE events.deleted_at IS NULL;

CREATE VIEW audiences AS
SELECT event_id, date, iif(for_everyone, json_object('kind', 'everyone'), json_object(
  'kind', 'chosen',
  'members', json((
    SELECT json_group_array(lower(hex(user_id)))
    FROM event_participants JOIN project_members USING (user_id)
    WHERE event_id = choices.event_id AND date = choices.date AND project_id = choices.project_id
  ))
)) AS audience
FROM (
  SELECT id AS event_id, '' AS date, for_everyone, project_id FROM live_events
  UNION ALL
  SELECT event_id, date, event_exceptions.for_everyone, project_id
  FROM event_exceptions JOIN live_events ON id = event_id
  WHERE event_exceptions.for_everyone IS NOT NULL
) AS choices;

CREATE VIEW exceptions_by_event AS
SELECT id AS event_id, (
  SELECT json_group_array(json_object(
    'date', date,
    'cancelled', json(iif(cancelled_at IS NULL, 'false', 'true')),
    'changes', json_patch(changes, json_object('audience', json(audience)))
  ))
  FROM event_exceptions LEFT JOIN audiences USING (event_id, date)
  WHERE event_id = live_events.id
) AS exceptions
FROM live_events;
