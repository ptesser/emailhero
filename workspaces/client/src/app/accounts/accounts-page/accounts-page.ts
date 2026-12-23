import {
  ChangeDetectionStrategy,
  Component,
  DestroyRef,
  inject,
  resource,
  signal,
} from '@angular/core';
import { TuiButton, TuiLoader } from '@taiga-ui/core';
import {
  Account,
  AccountSync,
  Desktop,
  errorCode,
  NewGoogleClient,
  Signature,
} from '../../core/desktop';
import { CommandError } from '../../shared/command-error/command-error';
import { AccountItem } from '../account-item/account-item';
import { AccountSyncView } from '../account-sync/account-sync';
import { GoogleClientForm } from '../google-client-form/google-client-form';

const refreshEvery = 2000;

@Component({
  selector: 'app-accounts-page',
  imports: [CommandError, AccountItem, AccountSyncView, GoogleClientForm, TuiButton, TuiLoader],
  templateUrl: './accounts-page.html',
  styleUrl: './accounts-page.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AccountsPage {
  private readonly desktop = inject(Desktop);

  protected readonly page = resource({
    loader: async () => {
      const [client, accounts] = await Promise.all([
        this.desktop.googleClient(),
        this.desktop.accounts(),
      ]);
      const signatures = new Map<number, Signature>();
      await Promise.all(
        accounts
          .filter((account) => account.connected)
          .map(async (account) =>
            signatures.set(account.id, await this.desktop.signature(account.id)),
          ),
      );
      return { client, accounts, signatures };
    },
  });
  protected readonly syncs = resource({ loader: () => this.desktop.syncStatus() });
  protected readonly editingClient = signal(false);
  protected readonly signingIn = signal(false);
  protected readonly error = signal<string | null>(null);

  protected readonly errorCode = errorCode;

  constructor() {
    const timer = setInterval(() => this.syncs.reload(), refreshEvery);
    inject(DestroyRef).onDestroy(() => clearInterval(timer));
  }

  protected syncOf(account: Account): AccountSync | undefined {
    return this.syncs.hasValue()
      ? this.syncs.value().find((sync) => sync.accountId === account.id)
      : undefined;
  }

  protected sync(account: Account): Promise<void> {
    return this.run(() => this.desktop.syncAccount(account.id));
  }

  protected extend(account: Account, everything: boolean): Promise<void> {
    return this.run(() => this.desktop.extendSync(account.id, everything));
  }

  protected saveClient(client: NewGoogleClient): Promise<void> {
    return this.run(async () => {
      await this.desktop.setGoogleClient(client);
      this.editingClient.set(false);
    });
  }

  protected async connect(): Promise<void> {
    this.signingIn.set(true);
    await this.run(() =>
      this.desktop.connectGoogle(
        $localize`:@@accounts.landing:You can close this tab and go back to Email Enhancer.`,
      ),
    );
    this.signingIn.set(false);
  }

  protected cancelSignIn(): Promise<void> {
    return this.desktop.cancelSignIn();
  }

  protected saveSignature(account: Account, signature: Signature): Promise<void> {
    return this.run(() => this.desktop.setSignature(account.id, signature));
  }

  protected remove(account: Account, erase: boolean): Promise<void> {
    return this.run(() => this.desktop.removeAccount(account.id, erase));
  }

  protected openConsole(): Promise<void> {
    return this.run(() => this.desktop.openGoogleConsole());
  }

  private async run(command: () => Promise<unknown>): Promise<void> {
    this.error.set(null);
    try {
      await command();
      this.page.reload();
      this.syncs.reload();
    } catch (error) {
      const code = errorCode(error);
      this.error.set(code === 'cancelled' ? null : code);
    }
  }
}
