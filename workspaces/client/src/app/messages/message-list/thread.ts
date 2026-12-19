import { MessageSummary } from '../../core/desktop';

/** A conversation as a single line: its newest message, with what all of them have. */
export function threadCover(thread: readonly MessageSummary[]): MessageSummary {
  const newest = thread[thread.length - 1];
  if (thread.length === 1) {
    return newest;
  }
  const senders = new Set(thread.map((message) => message.senderName || message.senderAddress));
  const tags = new Map(thread.flatMap((message) => message.tags).map((tag) => [tag.id, tag]));
  return {
    ...newest,
    senderName: [...senders].join(', '),
    subject: thread[0].subject,
    unread: thread.some((message) => message.unread),
    hasAttachments: thread.some((message) => message.hasAttachments),
    hasNotes: thread.some((message) => message.hasNotes),
    tags: [...tags.values()],
  };
}
