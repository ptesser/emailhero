DROP INDEX messages_by_thread;

-- A message without a conversation is one of its own. The same expression is in messages.rs.
CREATE INDEX messages_by_conversation
ON messages (account_id, coalesce(remote_thread_id, remote_message_id), sent_at);
