-- Times are Unix milliseconds in UTC. Everything here can be downloaded again.

-- Matched to the accounts of workspace.db by provider and fingerprint, never by id.
CREATE TABLE accounts (
    id INTEGER PRIMARY KEY,
    provider TEXT NOT NULL,
    fingerprint TEXT NOT NULL,
    UNIQUE (provider, fingerprint)
) STRICT;

-- scope is empty for a whole account (Gmail historyId) or names a mailbox (IMAP UIDVALIDITY).
CREATE TABLE sync_cursors (
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    scope TEXT NOT NULL,
    value TEXT NOT NULL,
    synced_at INTEGER NOT NULL,
    PRIMARY KEY (account_id, scope)
) STRICT, WITHOUT ROWID;

CREATE TABLE messages (
    id INTEGER PRIMARY KEY,
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    remote_message_id TEXT NOT NULL,
    remote_thread_id TEXT,
    rfc_message_id TEXT,
    sender_name TEXT NOT NULL DEFAULT '',
    sender_address TEXT NOT NULL DEFAULT '',
    subject TEXT NOT NULL DEFAULT '',
    snippet TEXT NOT NULL DEFAULT '',
    body_text TEXT NOT NULL DEFAULT '',
    body_html TEXT,
    sent_at INTEGER NOT NULL,
    size_bytes INTEGER,
    UNIQUE (account_id, remote_message_id)
) STRICT;

CREATE INDEX messages_by_date ON messages (sent_at);
CREATE INDEX messages_by_thread ON messages (account_id, remote_thread_id, sent_at);
CREATE INDEX messages_by_sender ON messages (sender_address COLLATE NOCASE, sent_at);

CREATE TABLE message_recipients (
    message_id INTEGER NOT NULL REFERENCES messages (id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('to', 'cc', 'bcc')),
    position INTEGER NOT NULL,
    name TEXT NOT NULL DEFAULT '',
    address TEXT NOT NULL,
    PRIMARY KEY (message_id, kind, position)
) STRICT, WITHOUT ROWID;

CREATE INDEX message_recipients_by_address ON message_recipients (address COLLATE NOCASE);

CREATE TABLE message_labels (
    message_id INTEGER NOT NULL REFERENCES messages (id) ON DELETE CASCADE,
    label TEXT NOT NULL,
    PRIMARY KEY (message_id, label)
) STRICT, WITHOUT ROWID;

CREATE INDEX message_labels_by_label ON message_labels (label);

-- References only: the content stays at the provider.
CREATE TABLE attachments (
    id INTEGER PRIMARY KEY,
    message_id INTEGER NOT NULL REFERENCES messages (id) ON DELETE CASCADE,
    remote_attachment_id TEXT NOT NULL,
    file_name TEXT NOT NULL DEFAULT '',
    mime_type TEXT NOT NULL,
    size_bytes INTEGER
) STRICT;

CREATE INDEX attachments_by_message ON attachments (message_id);

CREATE VIRTUAL TABLE messages_fts USING fts5 (
    subject, sender_name, sender_address, body_text,
    content = 'messages', content_rowid = 'id', tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TRIGGER messages_fts_insert AFTER INSERT ON messages BEGIN
    INSERT INTO messages_fts (rowid, subject, sender_name, sender_address, body_text)
    VALUES (new.id, new.subject, new.sender_name, new.sender_address, new.body_text);
END;

CREATE TRIGGER messages_fts_delete AFTER DELETE ON messages BEGIN
    INSERT INTO messages_fts (messages_fts, rowid, subject, sender_name, sender_address, body_text)
    VALUES ('delete', old.id, old.subject, old.sender_name, old.sender_address, old.body_text);
END;

CREATE TRIGGER messages_fts_update
AFTER UPDATE OF subject, sender_name, sender_address, body_text ON messages BEGIN
    INSERT INTO messages_fts (messages_fts, rowid, subject, sender_name, sender_address, body_text)
    VALUES ('delete', old.id, old.subject, old.sender_name, old.sender_address, old.body_text);
    INSERT INTO messages_fts (rowid, subject, sender_name, sender_address, body_text)
    VALUES (new.id, new.subject, new.sender_name, new.sender_address, new.body_text);
END;
