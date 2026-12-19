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
}

/** The code of a failed command, as src-tauri names it. */
export function errorCode(error: unknown): string {
  return typeof error === 'object' && error !== null && 'code' in error
    ? String(error.code)
    : 'unknown';
}
