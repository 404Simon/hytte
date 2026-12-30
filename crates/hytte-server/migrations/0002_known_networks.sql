CREATE TABLE known_networks (
  user_id BLOB NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  network TEXT NOT NULL,
  last_login_at INTEGER NOT NULL DEFAULT (unixepoch()),
  PRIMARY KEY (user_id, network)
) STRICT, WITHOUT ROWID;
