-- What a message means to a model, by the stable key of the message, so that it outlives a rebuilt
-- cache. Unit-length little-endian f32; empty for a message with nothing to read.
CREATE TABLE vectors (
    id INTEGER PRIMARY KEY,
    provider TEXT NOT NULL,
    fingerprint TEXT NOT NULL,
    remote_message_id TEXT NOT NULL,
    model TEXT NOT NULL,
    vector BLOB NOT NULL,
    UNIQUE (provider, fingerprint, remote_message_id, model)
) STRICT;
