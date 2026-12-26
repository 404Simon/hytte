CREATE TABLE settings (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  owners_invite_new_people INTEGER NOT NULL CHECK (owners_invite_new_people IN (0, 1))
) STRICT;

INSERT INTO settings (id, owners_invite_new_people) VALUES (1, 1);
