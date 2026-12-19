-- Times are Unix milliseconds in UTC.
-- Deleting an account that still has tags or notes fails: user data is never dropped implicitly.

CREATE TABLE accounts (
    id INTEGER PRIMARY KEY,
    provider TEXT NOT NULL,
    fingerprint TEXT NOT NULL,
    email TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    UNIQUE (provider, fingerprint)
) STRICT;

-- The messages that carry local data, by their stable key: cache.db may be rebuilt at any time.
CREATE TABLE message_refs (
    id INTEGER PRIMARY KEY,
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE RESTRICT,
    remote_message_id TEXT NOT NULL,
    rfc_message_id TEXT,
    UNIQUE (account_id, remote_message_id)
) STRICT;

CREATE INDEX message_refs_by_rfc_message_id ON message_refs (rfc_message_id COLLATE NOCASE)
WHERE rfc_message_id IS NOT NULL;

CREATE TABLE tags (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (trim(name) <> ''),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
) STRICT;

CREATE TABLE message_tags (
    message_ref_id INTEGER NOT NULL REFERENCES message_refs (id) ON DELETE RESTRICT,
    tag_id INTEGER NOT NULL REFERENCES tags (id) ON DELETE CASCADE,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (message_ref_id, tag_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX message_tags_by_tag ON message_tags (tag_id);

CREATE TABLE notes (
    id INTEGER PRIMARY KEY,
    message_ref_id INTEGER NOT NULL REFERENCES message_refs (id) ON DELETE RESTRICT,
    body TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
) STRICT;

CREATE INDEX notes_by_message_ref ON notes (message_ref_id);
