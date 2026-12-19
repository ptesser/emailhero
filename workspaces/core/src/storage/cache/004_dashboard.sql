DROP INDEX messages_by_conversation;

-- With the sender too, the dashboard reads every message without opening its text.
CREATE INDEX messages_by_conversation
ON messages (account_id, coalesce(remote_thread_id, remote_message_id), sent_at, sender_address);
