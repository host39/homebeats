-- The index of the music folder. The files' own tags are the source of truth.

-- One row whose counter orders every change a client can sync. Updating it first in a
-- transaction makes writers take turns, so revisions become visible in order.
CREATE TABLE library_state (
  revision  bigint  NOT NULL DEFAULT 0,
  -- Tells clients that a rebuilt index starts over.
  index_id  uuid    NOT NULL DEFAULT gen_random_uuid(),
  singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton)
);

INSERT INTO library_state DEFAULT VALUES;

-- `key` is the folded name (`homebeats_core::fold`): lowercase, without accents.
CREATE TABLE artists (
  id   uuid PRIMARY KEY,
  name text NOT NULL,
  key  text NOT NULL UNIQUE
);

CREATE TABLE albums (
  id        uuid PRIMARY KEY,
  artist_id uuid NOT NULL REFERENCES artists (id),
  title     text NOT NULL,
  key       text NOT NULL,
  UNIQUE (artist_id, key)
);

CREATE TABLE tracks (
  added_at      timestamptz NOT NULL,
  modified_at   timestamptz NOT NULL,
  missing_since timestamptz,
  -- The time of the lyrics file beside the track, which a scan compares.
  lyrics_modified_at timestamptz,
  duration_ms   bigint      NOT NULL,
  size          bigint      NOT NULL,
  revision      bigint      NOT NULL UNIQUE,
  bitrate_kbps  integer,
  sample_rate   integer,
  channels      integer,
  bit_depth     integer,
  year          integer,
  track_number  integer,
  disc_number   integer,
  id            uuid        PRIMARY KEY,
  album_id      uuid        NOT NULL REFERENCES albums (id),
  artist_id     uuid        NOT NULL REFERENCES artists (id),
  uploaded_by   uuid        REFERENCES auth.users (id) ON DELETE SET NULL,
  compilation   boolean     NOT NULL,
  path          text        NOT NULL UNIQUE,
  folder        text        NOT NULL,
  format        text        NOT NULL,
  fingerprint   text        NOT NULL,
  title_key     text        NOT NULL,
  search_text   text        NOT NULL,
  title         text,
  artist        text,
  album         text,
  album_artist  text,
  genre         text,
  -- Words only, one line each, and the same lines folded for searching.
  lyrics        text,
  lyrics_text   text
);

CREATE INDEX tracks_album_id_idx ON tracks (album_id);
CREATE INDEX tracks_artist_id_idx ON tracks (artist_id);
CREATE INDEX tracks_uploaded_by_idx ON tracks (uploaded_by);
CREATE INDEX tracks_folder_idx ON tracks (folder);
CREATE INDEX tracks_fingerprint_idx ON tracks (fingerprint);

-- Deleted tracks, so that clients with a copy hear about them.
CREATE TABLE removed_tracks (
  revision bigint PRIMARY KEY,
  id       uuid   NOT NULL
);
