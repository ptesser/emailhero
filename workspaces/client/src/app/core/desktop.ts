import { Injectable } from '@angular/core';
import { invoke, isTauri } from '@tauri-apps/api/core';

export interface AppInfo {
  version: string;
  workspaceDb: string;
}

/** The commands of src-tauri. */
@Injectable({ providedIn: 'root' })
export class Desktop {
  /** False in a plain browser, where no command can be called. */
  readonly available = isTauri();

  appInfo(): Promise<AppInfo> {
    return invoke<AppInfo>('app_info');
  }
}
