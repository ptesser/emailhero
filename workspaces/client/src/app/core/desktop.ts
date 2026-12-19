import { Injectable } from '@angular/core';
import { invoke, isTauri } from '@tauri-apps/api/core';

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
}

export interface FoundMessages {
  total: number;
  /** The newest ones, up to the limit asked for. */
  messages: MessageSummary[];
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

export interface MessageDetail extends MessageSummary {
  text: string;
  html: string | null;
  recipients: Recipient[];
  labels: string[];
  attachments: Attachment[];
  url: string;
}

/** The commands of src-tauri. */
@Injectable({ providedIn: 'root' })
export class Desktop {
  /** False in a plain browser, where no command can be called. */
  readonly available = isTauri();

  appInfo(): Promise<AppInfo> {
    return invoke('app_info');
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
  findMessages(query: string, accountId: number | null, limit: number): Promise<FoundMessages> {
    return invoke('find_messages', { query, accountId, limit });
  }

  /** Null when the message is no longer here. */
  readMessage(id: number): Promise<MessageDetail | null> {
    return invoke('read_message', { id });
  }
}

/** The code of a failed command, as src-tauri names it. */
export function errorCode(error: unknown): string {
  return typeof error === 'object' && error !== null && 'code' in error
    ? String(error.code)
    : 'unknown';
}
