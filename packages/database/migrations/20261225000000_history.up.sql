-- Play histories, encrypted on the listener's devices. A row holds hundreds of plays at a fixed
-- size, and no time or counter, so the database shows neither what was played nor how often.
CREATE TABLE history_chapters (
  owner_id uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  id       uuid NOT NULL,
  -- Random, and new with every write.
  version  uuid NOT NULL,
  -- The id of the account's key that sealed it.
  kid      text NOT NULL,
  sealed   text NOT NULL,
  PRIMARY KEY (owner_id, id)
);
