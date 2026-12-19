import { ChangeDetectionStrategy, Component, inject, resource, signal } from '@angular/core';
import { TuiButton, TuiLoader } from '@taiga-ui/core';
import { Account, Desktop, errorCode, NewGoogleClient } from '../../core/desktop';
import { AccountError } from '../account-error/account-error';
import { AccountItem } from '../account-item/account-item';
import { GoogleClientForm } from '../google-client-form/google-client-form';

@Component({
  selector: 'app-accounts-page',
  imports: [AccountError, AccountItem, GoogleClientForm, TuiButton, TuiLoader],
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
      return { client, accounts };
    },
  });
  protected readonly editingClient = signal(false);
  protected readonly signingIn = signal(false);
  protected readonly error = signal<string | null>(null);

  protected readonly errorCode = errorCode;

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
    } catch (error) {
      const code = errorCode(error);
      this.error.set(code === 'cancelled' ? null : code);
    }
  }
}
