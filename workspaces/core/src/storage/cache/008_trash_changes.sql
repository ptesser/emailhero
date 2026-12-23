-- Messages the user moved to Gmail's trash in the app, or took back out of it. By the Gmail id,
-- as the message may leave cache.db and come back. A trashed message is hidden at once; once sent
-- it stays hidden until Gmail's history drops it.
CREATE TABLE trash_changes (
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    remote_message_id TEXT NOT NULL,
    trashed INTEGER NOT NULL,
    sent INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (account_id, remote_message_id)
) STRICT, WITHOUT ROWID;
