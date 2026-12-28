import {
  ChangeDetectionStrategy,
  Component,
  computed,
  DestroyRef,
  inject,
  resource,
  signal,
} from '@angular/core';
import { Router, RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { TuiResizable, TuiResizer } from '@taiga-ui/cdk';
import { TuiButton, TuiIcon } from '@taiga-ui/core';
import { Desktop, errorCode } from '../core/desktop';
import { GmailLabels } from '../core/gmail-labels';
import { LanguageSettings } from '../core/language';
import { MailFilters } from '../core/mail-filters';
import { ThemeSettings } from '../core/theme-settings';
import { sidebarWidths, ViewSettings } from '../core/view-settings';
import { CommandError } from '../shared/command-error/command-error';
import { LabelForm, LabelSave } from '../shared/label-form/label-form';
import { LabelDelete } from './label-delete/label-delete';
import { LabelNav, LabelTask } from './label-nav/label-nav';
import { LanguageSwitch } from './language-switch/language-switch';
import { SyncNote } from './sync-note/sync-note';
import { ThemeSwitch } from './theme-switch/theme-switch';

const refreshEvery = 30_000;

@Component({
  selector: 'app-shell',
  imports: [
    CommandError,
    LabelDelete,
    LabelForm,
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
  protected readonly gmailLabels = inject(GmailLabels);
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

  private readonly accountList = resource({
    loader: async () => (this.desktop.available ? this.desktop.accounts() : []),
  });
  /** The accounts whose labels can change. */
  protected readonly accounts = computed(() =>
    this.accountList.hasValue()
      ? this.accountList.value().filter((account) => account.connected && account.canChangeMail)
      : [],
  );
  protected readonly labelTask = signal<LabelTask | null>(null);
  protected readonly labelError = signal<string | null>(null);

  constructor() {
    const timer = setInterval(() => {
      this.syncList.reload();
      this.gmailLabels.reload();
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

  protected askLabel(task: LabelTask): void {
    this.labelError.set(null);
    this.labelTask.set(task);
  }

  protected async saveLabel({ name, color, accountId }: LabelSave): Promise<void> {
    const task = this.labelTask();
    if (task?.kind === 'edit') {
      const old = task.label.name;
      await this.runLabel(() => this.desktop.editLabel(old, name, color));
      if (!this.labelError() && this.filters.label() === old) this.filters.label.set(name);
    } else {
      const ids = accountId === null ? this.accounts().map((account) => account.id) : [accountId];
      await this.runLabel(() => this.desktop.createLabel(name, color, { kind: 'listed', ids }));
    }
  }

  protected async deleteLabel(name: string): Promise<void> {
    await this.runLabel(() => this.desktop.deleteLabel(name));
    if (!this.labelError() && this.filters.label() === name) this.filters.label.set(null);
  }

  private async runLabel(command: () => Promise<void>): Promise<void> {
    this.labelError.set(null);
    try {
      await command();
      this.labelTask.set(null);
    } catch (error) {
      this.labelError.set(errorCode(error));
    }
    this.gmailLabels.reload();
    this.syncList.reload();
  }
}
