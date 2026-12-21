import {
  ChangeDetectionStrategy,
  Component,
  computed,
  DestroyRef,
  inject,
  resource,
} from '@angular/core';
import { RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { TuiButton, TuiIcon } from '@taiga-ui/core';
import { Desktop } from '../core/desktop';
import { LanguageSettings } from '../core/language';
import { ViewSettings } from '../core/view-settings';
import { LanguageSwitch } from './language-switch/language-switch';
import { SyncNote } from './sync-note/sync-note';

const refreshEvery = 30_000;

@Component({
  selector: 'app-shell',
  imports: [
    LanguageSwitch,
    RouterLink,
    RouterLinkActive,
    RouterOutlet,
    SyncNote,
    TuiButton,
    TuiIcon,
  ],
  templateUrl: './shell.html',
  styleUrl: './shell.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Shell {
  protected readonly desktop = inject(Desktop);
  protected readonly language = inject(LanguageSettings);
  protected readonly view = inject(ViewSettings);
  protected readonly title = 'Email Enhancer';

  protected readonly sections = [
    {
      path: '/dashboard',
      icon: '@tui.layout-dashboard',
      name: $localize`:@@shell.dashboard:Dashboard`,
    },
    { path: '/messages', icon: '@tui.mail', name: $localize`:@@shell.messages:Messages` },
    { path: '/tags', icon: '@tui.tag', name: $localize`:@@shell.tags:Tags` },
    {
      path: '/semantic',
      icon: '@tui.sparkles',
      name: $localize`:@@shell.semantic:Search by meaning`,
    },
    { path: '/accounts', icon: '@tui.user', name: $localize`:@@shell.accounts:Accounts` },
    { path: '/status', icon: '@tui.info', name: $localize`:@@shell.status:Status` },
  ];

  private readonly syncList = resource({
    loader: async () => (this.desktop.available ? this.desktop.syncStatus() : []),
  });
  protected readonly syncs = computed(() =>
    this.syncList.hasValue() ? this.syncList.value() : [],
  );

  constructor() {
    const timer = setInterval(() => this.syncList.reload(), refreshEvery);
    inject(DestroyRef).onDestroy(() => clearInterval(timer));
  }
}
