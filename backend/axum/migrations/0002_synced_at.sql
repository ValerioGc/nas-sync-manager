-- When a sync was last seen aligned on both sides, none until it happens.
ALTER TABLE syncs ADD COLUMN synced_at TEXT;
