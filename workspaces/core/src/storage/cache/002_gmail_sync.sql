DROP TABLE sync_cursors;

CREATE TABLE gmail_sync (
    account_id INTEGER PRIMARY KEY REFERENCES accounts (id) ON DELETE CASCADE,
    history_id TEXT NOT NULL,
    -- How far back the mailbox was listed.
    listed_since INTEGER NOT NULL,
    last_synced_at INTEGER
) STRICT;

-- Messages listed and still to download, so that an interrupted sync goes on from here.
CREATE TABLE pending_messages (
    id INTEGER PRIMARY KEY,
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    remote_message_id TEXT NOT NULL,
    labels_only INTEGER NOT NULL DEFAULT 0,
    is_new INTEGER NOT NULL DEFAULT 0,
    UNIQUE (account_id, remote_message_id)
) STRICT;

CREATE INDEX pending_messages_in_order ON pending_messages (account_id, is_new DESC, id);

CREATE TABLE labels (
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    remote_label_id TEXT NOT NULL,
    name TEXT NOT NULL,
    is_system INTEGER NOT NULL,
    PRIMARY KEY (account_id, remote_label_id)
) STRICT, WITHOUT ROWID;

ALTER TABLE message_labels RENAME COLUMN label TO remote_label_id;

-- Gmail changes the attachment id at every read; the position of the part in the message is stable.
ALTER TABLE attachments RENAME COLUMN remote_attachment_id TO part_id;
ALTER TABLE attachments ADD COLUMN is_inline INTEGER NOT NULL DEFAULT 0;
