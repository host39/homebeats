-- Links that open one track, album, or playlist without an account.
CREATE TABLE shares (
  created_at  timestamptz NOT NULL,
  expires_at  timestamptz NOT NULL,
  id          uuid        PRIMARY KEY,
  owner_id    uuid        NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  track_id    uuid        REFERENCES tracks (id) ON DELETE CASCADE,
  album_id    uuid        REFERENCES albums (id) ON DELETE CASCADE,
  playlist_id uuid        REFERENCES playlists (id) ON DELETE CASCADE,
  downloadable boolean    NOT NULL,
  name        text        NOT NULL,
  CHECK (num_nonnulls(track_id, album_id, playlist_id) = 1)
);

CREATE INDEX shares_owner_id_idx ON shares (owner_id);
CREATE INDEX shares_track_id_idx ON shares (track_id);
CREATE INDEX shares_album_id_idx ON shares (album_id);
CREATE INDEX shares_playlist_id_idx ON shares (playlist_id);
