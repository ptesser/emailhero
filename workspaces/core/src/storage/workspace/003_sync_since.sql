-- How far back the user wants the mail; null until the first sync.
ALTER TABLE accounts ADD COLUMN sync_since INTEGER;
