-- Read or unread as the user set it in the app, until Gmail has it too. By the Gmail id, as a
-- message may be downloaded again meanwhile.
CREATE TABLE label_changes (
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    remote_message_id TEXT NOT NULL,
    unread INTEGER NOT NULL,
    PRIMARY KEY (account_id, remote_message_id)
) STRICT, WITHOUT ROWID;
