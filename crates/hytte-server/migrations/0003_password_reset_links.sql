DROP TABLE password_resets;

CREATE TABLE password_resets (
  token_hash BLOB PRIMARY KEY,
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  emailed INTEGER NOT NULL CHECK (emailed IN (0, 1)),
  expires_at INTEGER NOT NULL
) STRICT;

CREATE INDEX password_resets_user_id ON password_resets(user_id);
