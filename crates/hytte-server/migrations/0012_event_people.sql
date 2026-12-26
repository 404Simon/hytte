ALTER TABLE events ADD COLUMN for_everyone INTEGER NOT NULL DEFAULT 1 CHECK (for_everyone IN (0, 1));

ALTER TABLE event_exceptions ADD COLUMN for_everyone INTEGER CHECK (for_everyone IN (0, 1));

CREATE TABLE event_participants (
  event_id BLOB NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  date TEXT NOT NULL,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  PRIMARY KEY (event_id, date, user_id)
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

DROP VIEW exceptions_by_event;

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
