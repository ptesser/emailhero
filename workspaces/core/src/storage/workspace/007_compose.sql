-- The signature of each account, as HTML; empty for none. It goes in new mail, and in replies and
-- forwards when signature_on_replies says so.
ALTER TABLE accounts ADD COLUMN signature_html TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD COLUMN signature_on_replies INTEGER NOT NULL DEFAULT 0;

-- Mail being written, until it is sent or thrown away; content is a compose::DraftContent as JSON.
CREATE TABLE drafts (
    id INTEGER PRIMARY KEY,
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    content TEXT NOT NULL,
    updated_at INTEGER NOT NULL
) STRICT;
