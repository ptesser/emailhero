-- Any label put on or taken off a message in the app, not only UNREAD, until Gmail has it too.
CREATE TABLE message_label_changes (
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    remote_message_id TEXT NOT NULL,
    remote_label_id TEXT NOT NULL,
    added INTEGER NOT NULL,
    PRIMARY KEY (account_id, remote_message_id, remote_label_id)
) STRICT, WITHOUT ROWID;
INSERT INTO message_label_changes
SELECT account_id, remote_message_id, 'UNREAD', unread FROM label_changes;
DROP TABLE label_changes;
ALTER TABLE message_label_changes RENAME TO label_changes;

CREATE TABLE sent_message_label_changes (
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    remote_message_id TEXT NOT NULL,
    remote_label_id TEXT NOT NULL,
    added INTEGER NOT NULL,
    PRIMARY KEY (account_id, remote_message_id, remote_label_id)
) STRICT, WITHOUT ROWID;
INSERT INTO sent_message_label_changes
SELECT account_id, remote_message_id, 'UNREAD', unread FROM sent_label_changes;
DROP TABLE sent_label_changes;
ALTER TABLE sent_message_label_changes RENAME TO sent_label_changes;

-- A label made, changed or deleted in the app, until Gmail has it. One made here has an id
-- starting with 'app:' until Gmail gives it its own.
ALTER TABLE labels ADD COLUMN change TEXT CHECK (change IN ('save', 'delete'));
