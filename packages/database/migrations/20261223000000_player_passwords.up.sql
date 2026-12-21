-- One generated password for each account, for players that speak the Subsonic protocol.
CREATE TABLE player_passwords (
  created_at timestamptz NOT NULL,
  user_id    uuid        PRIMARY KEY REFERENCES auth.users (id) ON DELETE CASCADE,
  username   text        NOT NULL,
  sealed     bytea       NOT NULL
);

CREATE UNIQUE INDEX player_passwords_username_idx ON player_passwords (lower(username));
