import { Injectable } from '@angular/core';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow, Theme } from '@tauri-apps/api/window';

export interface AppInfo {
  version: string;
  workspaceDb: string;
}

export interface Account {
  id: number;
  provider: string;
  email: string;
  /** False when it was removed and its tags and notes were kept. */
  connected: boolean;
  /** False when it was connected while the app only asked to read the mail. */
  canChangeMail: boolean;
}

export interface GoogleClientInfo {
  clientId: string;
  hasSecret: boolean;
}

export interface NewGoogleClient {
  clientId: string;
  clientSecret: string | null;
}

export interface AccountSync {
  accountId: number;
  running: boolean;
  /** The code of the last failure, until a sync succeeds. */
  error: string | null;
  messages: number;
  /** Messages found and still to download. */
  pending: number;
  /** Unix milliseconds; null before the first sync, zero for all the mail. */
  since: number | null;
  lastSyncedAt: number | null;
  /** Changes made in the app that Gmail does not have yet. */
  changes: number;
}

export interface TagLabel {
  id: number;
  name: string;
  /** The position in `tagColors`. */
  color: number;
}

/** Shared by all the accounts; the labels of Gmail are something else. */
export interface Tag extends TagLabel {
  messages: number;
  accounts: string[];
}

export interface Note {
  id: number;
  body: string;
  /** Unix milliseconds. */
  createdAt: number;
}

export interface MessageSummary {
  id: number;
  account: string;
  senderName: string;
  senderAddress: string;
  subject: string;
  snippet: string;
  /** Unix milliseconds. */
  sentAt: number;
  unread: boolean;
  hasAttachments: boolean;
  hasNotes: boolean;
  tags: TagLabel[];
  labels: GmailLabel[];
  starred: boolean;
  important: boolean;
  inbox: boolean;
  /** The message in Gmail. */
  url: string;
}

/** A label the user made in Gmail, with the colours chosen there as `#rrggbb`. */
export interface GmailLabel {
  name: string;
  background: string | null;
  text: string | null;
}

/** A colour Gmail offers for a label, as `#rrggbb`. */
export interface LabelColor {
  background: string;
  text: string;
}

/** What to put on a conversation or take off it; a label the user made goes by name. */
export type Mark =
  { kind: 'label'; name: string } | { kind: 'inbox' } | { kind: 'starred' } | { kind: 'important' };

/** Where to make a label: in these accounts, or in those of these messages. */
export type LabelAccounts = { kind: 'listed'; ids: number[] } | { kind: 'of'; ids: number[] };

/** The same label in every account that has it. */
export interface LabelCount extends GmailLabel {
  messages: number;
}

/** Conversations with a message in the inbox of Gmail, with none, or all of them. */
export type Place = 'inbox' | 'archived' | 'all';

/** What the user chose beside the words of a search, the same for the list and the figures. */
export interface MessageFilters {
  accountId: number | null;
  place: Place;
  /** Conversations with this Gmail label. */
  label: string | null;
  /** Calendar months that end now, the current one included; null for all the mail. */
  months: number | null;
}

export interface FoundMessages {
  total: number;
  /** The newest ones, up to the limit asked for. */
  messages: MessageSummary[];
}

export interface FoundThreads {
  total: number;
  /** Conversations, each with all its messages from the oldest. */
  threads: MessageSummary[][];
}

export interface Recipient {
  kind: string;
  name: string;
  address: string;
}

export interface Attachment {
  fileName: string;
  mimeType: string;
  sizeBytes: number | null;
  isInline: boolean;
  /** The message in Gmail, as an attachment has no address of its own. */
  url: string;
}

/** What one deletion moved to Gmail's trash, to take it back. */
export interface Trashed {
  account: number;
  messages: string[];
}

export interface MessageDetail extends MessageSummary {
  text: string;
  html: string | null;
  recipients: Recipient[];
  attachments: Attachment[];
  notes: Note[];
  /** False when the account was connected to read only. */
  canChangeMail: boolean;
  /** Read or unread was changed here and Gmail does not have it yet. */
  changePending: boolean;
}

export interface WaitingThread {
  /** The last message. */
  messageId: number;
  subject: string;
  /** Whoever wrote it, or got it from the user. */
  person: string;
  sentAt: number;
  /** Here for its Gmail label, not for a question. */
  byLabel: boolean;
}

/** The latest conversations without a reply; `total` counts those left out too. */
export interface Waiting {
  total: number;
  threads: WaitingThread[];
}

export interface MonthFigures {
  /** As `2026-01`. */
  month: string;
  received: number;
  sent: number;
}

export interface Dashboard {
  /** The first day, as `2026-01-01`. */
  since: string;
  days: number;
  received: number;
  sent: number;
  /** Received messages still unread, here or on Gmail. */
  unread: number;
  /** The median time to reply; null when the user never did. */
  replyMinutes: number | null;
  months: MonthFigures[];
  senders: { name: string; address: string; messages: number }[];
  /** Received messages by day of the week, from Monday, and by two hours. */
  arrivals: number[][];
  waitingForUser: Waiting;
  waitingForOthers: Waiting;
  tags: { tag: TagLabel; messages: number }[];
  /** The Gmail labels with the most messages. */
  labels: LabelCount[];
}

/** A conversation about a topic. */
export interface TopicNode {
  /** The last message. */
  messageId: number;
  subject: string;
  /** Who wrote or got its messages, the user left out. */
  people: string[];
  messages: number;
  firstAt: number;
  lastAt: number;
  /** How close it is to the topic, from 0 to 1. */
  score: number;
  tag: TagLabel | null;
}

/** Two similar conversations, by their position among the nodes. */
export interface TopicEdge {
  from: number;
  to: number;
  similarity: number;
  strong: boolean;
  sharedPeople: number;
}

/** The conversations closest to a topic first. */
export interface Topic {
  nodes: TopicNode[];
  edges: TopicEdge[];
}

export type SemanticState =
  'off' | 'not-running' | 'missing-model' | 'waiting' | 'working' | 'paused' | 'ready' | 'failed';

export interface SemanticStatus {
  enabled: boolean;
  model: string;
  state: SemanticState;
  /** Messages the model has read, of those it has to. */
  done: number;
  total: number;
}

/** The commands of src-tauri. */
@Injectable({ providedIn: 'root' })
export class Desktop {
  /** False in a plain browser, where no command can be called. */
  readonly available = isTauri();

  appInfo(): Promise<AppInfo> {
    return invoke('app_info');
  }

  /** The look of the title bar; null follows macOS. */
  useWindowTheme(theme: Theme | null): Promise<void> {
    return getCurrentWindow().setTheme(theme);
  }

  googleClient(): Promise<GoogleClientInfo | null> {
    return invoke('google_client');
  }

  setGoogleClient(client: NewGoogleClient): Promise<void> {
    return invoke('set_google_client', { client });
  }

  openGoogleConsole(): Promise<void> {
    return invoke('open_google_console');
  }

  accounts(): Promise<Account[]> {
    return invoke('list_accounts');
  }

  /** Ends when the user completes the sign-in in the browser, which then shows the landing text. */
  connectGoogle(landingText: string): Promise<Account> {
    return invoke('connect_google', { landingText });
  }

  cancelSignIn(): Promise<void> {
    return invoke('cancel_sign_in');
  }

  removeAccount(id: number, erase: boolean): Promise<void> {
    return invoke('remove_account', { id, erase });
  }

  semanticStatus(): Promise<SemanticStatus> {
    return invoke('semantic_status');
  }

  setSemantic(enabled: boolean, model: string): Promise<void> {
    return invoke('set_semantic', { enabled, model });
  }

  pauseIndex(paused: boolean): Promise<void> {
    return invoke('pause_index', { paused });
  }

  /** The conversations about a topic, by what they mean. */
  findTopic(query: string, filters: MessageFilters): Promise<Topic> {
    return invoke('find_topic', { query, filters });
  }

  syncStatus(): Promise<AccountSync[]> {
    return invoke('sync_status');
  }

  syncAccount(id: number): Promise<void> {
    return invoke('sync_account', { id });
  }

  /** Downloads one more year of older mail, or all of it. */
  extendSync(id: number, everything: boolean): Promise<void> {
    return invoke('extend_sync', { id, everything });
  }

  /** Searches one account, or all of them with null. An empty query finds every message. */
  findMessages(query: string, filters: MessageFilters, limit: number): Promise<FoundMessages> {
    return invoke('find_messages', { query, filters, limit });
  }

  /** The conversations with at least a message that matches. */
  findThreads(query: string, filters: MessageFilters, limit: number): Promise<FoundThreads> {
    return invoke('find_threads', { query, filters, limit });
  }

  /** Null when the message is no longer here. */
  readMessage(id: number): Promise<MessageDetail | null> {
    return invoke('read_message', { id });
  }

  /** As on opening it; tells whether anything changed. */
  markConversationRead(id: number): Promise<boolean> {
    return invoke('mark_conversation_read', { id });
  }

  /** Here at once, then on Gmail. */
  markRead(id: number, unread: boolean): Promise<void> {
    return invoke('mark_read', { id, unread });
  }

  /** To Gmail's trash, here at once, then on Gmail; null when the message is gone. */
  trash(id: number, conversation: boolean): Promise<Trashed | null> {
    return invoke('trash_messages', { id, conversation });
  }

  untrash(trashed: Trashed): Promise<void> {
    return invoke('untrash_messages', { trashed });
  }

  /**
   * Puts a mark on the conversations of messages, or takes it off, here at once, then on Gmail.
   * Returns a message of each conversation that changed, to undo.
   */
  markConversations(ids: readonly number[], mark: Mark, added: boolean): Promise<number[]> {
    return invoke('mark_conversations', { ids, mark, added });
  }

  labelPalette(): Promise<LabelColor[]> {
    return invoke('label_palette');
  }

  createLabel(name: string, color: LabelColor | null, accounts: LabelAccounts): Promise<void> {
    return invoke('create_label', { name, color, accounts });
  }

  /** Renames a label, with those inside it, and changes its colour when given. */
  editLabel(name: string, newName: string, color: LabelColor | null): Promise<void> {
    return invoke('edit_label', { name, newName, color });
  }

  /** In every account; the labels inside it go up to the first level. */
  deleteLabel(name: string): Promise<void> {
    return invoke('delete_label', { name });
  }

  /** On the conversations of its messages; with `removeTag`, the tag goes. */
  tagToLabel(tag: number, removeTag: boolean): Promise<void> {
    return invoke('tag_to_label', { tag, removeTag });
  }

  /** The figures of the mail that passes the filters. */
  dashboard(filters: MessageFilters, waitingLabel: string | null): Promise<Dashboard> {
    return invoke('read_dashboard', { filters, waitingLabel });
  }

  /** The labels the user made in Gmail. */
  gmailLabels(): Promise<LabelCount[]> {
    return invoke('gmail_labels');
  }

  tags(): Promise<Tag[]> {
    return invoke('list_tags');
  }

  createTag(name: string): Promise<void> {
    return invoke('create_tag', { name });
  }

  updateTag({ id, name, color }: TagLabel): Promise<void> {
    return invoke('update_tag', { tag: { id, name, color } });
  }

  /** Gives the messages of a tag to another one, and deletes it. */
  mergeTag(id: number, into: number): Promise<void> {
    return invoke('merge_tag', { id, into });
  }

  deleteTag(id: number): Promise<void> {
    return invoke('delete_tag', { id });
  }

  /** Creates the tag when there is none with this name. */
  tagMessage(messageId: number, name: string): Promise<void> {
    return invoke('tag_message', { messageId, name });
  }

  untagMessage(messageId: number, tagId: number): Promise<void> {
    return invoke('untag_message', { messageId, tagId });
  }

  addNote(messageId: number, body: string): Promise<void> {
    return invoke('add_note', { messageId, body });
  }

  updateNote(id: number, body: string): Promise<void> {
    return invoke('update_note', { id, body });
  }

  deleteNote(id: number): Promise<void> {
    return invoke('delete_note', { id });
  }

  exportEstimate(): Promise<ExportEstimate> {
    return invoke('export_estimate');
  }

  /** The path written, or null when the user closed the dialog. */
  exportData(
    dialog: FileDialog,
    choice: ExportChoice,
    clientSettings: Record<string, string> | null,
  ): Promise<string | null> {
    return invoke('export_data', { dialog, choice, clientSettings });
  }

  /** The file chosen and what importing it would do, or null when the user closed the dialog. */
  chooseImport(dialog: FileDialog): Promise<ImportFile | null> {
    return invoke('choose_import', { dialog });
  }

  importData(path: string, strategy: MergeStrategy): Promise<ImportOutcome> {
    return invoke('import_data', { path, strategy });
  }

  signature(accountId: number): Promise<Signature> {
    return invoke('signature', { accountId });
  }

  setSignature(accountId: number, signature: Signature): Promise<void> {
    return invoke('set_signature', { accountId, signature });
  }

  /** A new mail, or the reply to or forward of a message, from its account; not saved yet. */
  startDraft(kind: DraftKind, messageId: number | null, accountId: number): Promise<StartedDraft> {
    return invoke('start_draft', { kind, messageId, accountId });
  }

  /** Saves a new draft when `id` is null. */
  saveDraft(id: number | null, accountId: number, content: DraftContent): Promise<Draft> {
    return invoke('save_draft', { id, accountId, content });
  }

  drafts(): Promise<Draft[]> {
    return invoke('list_drafts');
  }

  deleteDraft(id: number): Promise<void> {
    return invoke('delete_draft', { id });
  }

  /** Copies the files the user picks; none when the dialog is closed. */
  attachFiles(dialog: FileDialog): Promise<OutgoingFile[]> {
    return invoke('attach_files', { dialog });
  }

  detachFile(id: string): Promise<void> {
    return invoke('detach_file', { id });
  }

  /** `html` is the body as the reader will see it, with the signature and the quoted message. */
  sendDraft(id: number, html: string): Promise<void> {
    return invoke('send_draft', { id, html });
  }
}

export interface Signature {
  html: string;
  /** Also in replies and forwards, not only in new mail. */
  onReplies: boolean;
}

export type DraftKind = 'new' | 'reply' | 'replyAll' | 'forward';

/** A copy of a file the user attached. */
export interface OutgoingFile {
  id: string;
  name: string;
  sizeBytes: number;
}

/** An attachment of the forwarded message that goes with it. */
export interface ForwardedFile {
  name: string;
  mimeType: string;
  sizeBytes: number | null;
}

export interface DraftContent {
  kind: DraftKind;
  /** The Gmail id of the message answered or forwarded. */
  original: string | null;
  to: string[];
  cc: string[];
  bcc: string[];
  subject: string;
  /** What the user wrote, without the signature and the quoted message. */
  html: string;
  signature: boolean;
  files: OutgoingFile[];
  forwarded: ForwardedFile[];
  /** The quoted message is in `html`, cut into pieces answered one by one. */
  inlineQuote: boolean;
}

export interface StartedDraft {
  accountId: number;
  content: DraftContent;
}

export interface Draft extends StartedDraft {
  id: number;
  /** Unix milliseconds. */
  updatedAt: number;
}

/** Gmail refuses a message whose files and text weigh more. */
export const MAX_MAIL_BYTES = 25 * 1024 * 1024;

/** What goes in the export besides tags and notes, which always do. */
export interface ExportChoice {
  settings: boolean;
  accounts: boolean;
  mail: boolean;
}

/** About how many bytes each part of an export takes before compression. */
export interface ExportEstimate {
  annotations: number;
  mail: number;
}

/** The texts of a file dialog of the system. */
export interface FileDialog {
  title: string;
  fileName?: string;
}

export type ExportSection = 'annotations' | 'settings' | 'accounts' | 'mail';

export interface ImportCounts {
  new: number;
  conflicting: number;
  /** On mail not downloaded here: they show once it is. */
  orphaned: number;
}

export interface ImportPreview {
  appVersion: string;
  createdAt: number;
  sections: ExportSection[];
  counts: ImportCounts;
  newAccounts: string[];
}

export interface ImportFile {
  path: string;
  name: string;
  preview: ImportPreview;
}

/** What happens to a tag or a note both here and in the file, but different. */
export type MergeStrategy = 'keep_newest' | 'skip' | 'overwrite';

export interface ImportOutcome {
  counts: ImportCounts;
  newAccounts: string[];
  backup: string;
  clientSettings: Record<string, string> | null;
}

/** The code of a failed command, as src-tauri names it. */
export function errorCode(error: unknown): string {
  return typeof error === 'object' && error !== null && 'code' in error
    ? String(error.code)
    : 'unknown';
}
