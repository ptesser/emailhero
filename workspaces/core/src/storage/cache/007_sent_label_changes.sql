-- What the app sent to Gmail, until the sync has read Gmail's history past it: there it is the
-- app's own change, not one the user made on Gmail.
CREATE TABLE sent_label_changes (
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    remote_message_id TEXT NOT NULL,
    unread INTEGER NOT NULL,
    PRIMARY KEY (account_id, remote_message_id)
) STRICT, WITHOUT ROWID;
