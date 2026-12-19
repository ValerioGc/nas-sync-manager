-- The files each sync already has. Syncthing calls every written file modified, and only a file
-- missing from here is a new one.
CREATE TABLE files (
    sync TEXT NOT NULL REFERENCES syncs (id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    PRIMARY KEY (sync, path)
) STRICT, WITHOUT ROWID;

-- The latest changes of each sync.
CREATE TABLE changes (
    id     INTEGER PRIMARY KEY,
    sync   TEXT NOT NULL REFERENCES syncs (id) ON DELETE CASCADE,
    path   TEXT NOT NULL,
    action TEXT NOT NULL CHECK (action IN ('added', 'modified', 'deleted')),
    time   TEXT NOT NULL
) STRICT;

CREATE INDEX changes_by_sync ON changes (sync, id);

-- Whether `files` holds everything the sync has. The syncs that came before this table do not.
ALTER TABLE syncs ADD COLUMN files_known INTEGER NOT NULL DEFAULT 0 CHECK (files_known IN (0, 1));
