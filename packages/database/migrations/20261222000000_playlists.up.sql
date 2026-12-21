CREATE TABLE playlists (
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  revision   bigint      NOT NULL,
  id         uuid        PRIMARY KEY,
  owner_id   uuid        NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  name       text        NOT NULL
);

CREATE INDEX playlists_owner_id_idx ON playlists (owner_id);

-- Entries sort by position; removing one leaves a gap.
CREATE TABLE playlist_entries (
  position    bigint NOT NULL,
  id          uuid   PRIMARY KEY,
  playlist_id uuid   NOT NULL REFERENCES playlists (id) ON DELETE CASCADE,
  track_id    uuid   NOT NULL REFERENCES tracks (id) ON DELETE CASCADE
);

CREATE INDEX playlist_entries_playlist_id_position_idx ON playlist_entries (playlist_id, position);
CREATE INDEX playlist_entries_track_id_idx ON playlist_entries (track_id);
