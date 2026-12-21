-- Whether the access of the account lets the app change the mail, such as marking it read; the
-- accounts connected before only read it.
ALTER TABLE accounts ADD COLUMN can_change_mail INTEGER NOT NULL DEFAULT 0;
