import {
  ChangeDetectionStrategy,
  Component,
  computed,
  DestroyRef,
  inject,
  resource,
} from '@angular/core';
import { Router, RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { TuiResizable, TuiResizer } from '@taiga-ui/cdk';
import { TuiButton, TuiIcon } from '@taiga-ui/core';
import { Desktop } from '../core/desktop';
import { LanguageSettings } from '../core/language';
import { MailFilters } from '../core/mail-filters';
import { ThemeSettings } from '../core/theme-settings';
import { sidebarWidths, ViewSettings } from '../core/view-settings';
import { LabelNav } from './label-nav/label-nav';
import { LanguageSwitch } from './language-switch/language-switch';
import { SyncNote } from './sync-note/sync-note';
import { ThemeSwitch } from './theme-switch/theme-switch';

const refreshEvery = 30_000;

@Component({
  selector: 'app-shell',
  imports: [
    LabelNav,
    LanguageSwitch,
    RouterLink,
    RouterLinkActive,
    RouterOutlet,
    SyncNote,
    ThemeSwitch,
    TuiButton,
    TuiIcon,
    TuiResizable,
    TuiResizer,
  ],
  templateUrl: './shell.html',
  styleUrl: './shell.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Shell {
  protected readonly desktop = inject(Desktop);
  protected readonly language = inject(LanguageSettings);
  protected readonly theme = inject(ThemeSettings);
  protected readonly view = inject(ViewSettings);
  protected readonly filters = inject(MailFilters);
  private readonly router = inject(Router);
  protected readonly title = 'Email Enhancer';
  protected readonly widths = sidebarWidths;
  private readonly widthStep = 16;

  protected readonly sections = [
    {
      path: '/dashboard',
      icon: '@tui.layout-dashboard',
      name: $localize`:@@shell.dashboard:Dashboard`,
    },
    { path: '/messages', icon: '@tui.mail', name: $localize`:@@shell.messages:Messages` },
    { path: '/topics', icon: '@tui.waypoints', name: $localize`:@@shell.topics:Topics` },
    { path: '/tags', icon: '@tui.tag', name: $localize`:@@shell.tags:Tags` },
    { path: '/accounts', icon: '@tui.user', name: $localize`:@@shell.accounts:Accounts` },
    { path: '/data', icon: '@tui.archive', name: $localize`:@@shell.data:Data` },
    { path: '/status', icon: '@tui.info', name: $localize`:@@shell.status:Status` },
  ];

  private readonly syncList = resource({
    loader: async () => (this.desktop.available ? this.desktop.syncStatus() : []),
  });
  protected readonly syncs = computed(() =>
    this.syncList.hasValue() ? this.syncList.value() : [],
  );

  private readonly labelList = resource({
    loader: async () => (this.desktop.available ? this.desktop.gmailLabels() : []),
  });
  protected readonly labels = computed(() =>
    this.labelList.hasValue() ? this.labelList.value() : [],
  );

  constructor() {
    const timer = setInterval(() => {
      this.syncList.reload();
      this.labelList.reload();
    }, refreshEvery);
    inject(DestroyRef).onDestroy(() => clearInterval(timer));
  }

  protected resizeBy(key: string): void {
    const steps: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1 };
    if (key in steps)
      this.view.useSidebarWidth(this.view.sidebarWidth() + steps[key] * this.widthStep);
    if (key === 'Home') this.view.useSidebarWidth(sidebarWidths.least);
    if (key === 'End') this.view.useSidebarWidth(sidebarWidths.most);
  }

  protected filterByLabel(name: string): void {
    this.filters.toggleLabel(name);
    const showsMail = ['/messages', '/dashboard', '/topics'].some((page) =>
      this.router.url.startsWith(page),
    );
    if (!showsMail) void this.router.navigate(['/messages']);
  }
}
