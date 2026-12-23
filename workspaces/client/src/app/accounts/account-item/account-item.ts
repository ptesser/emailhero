import { ChangeDetectionStrategy, Component, input, output, signal } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';
import { Account, Signature } from '../../core/desktop';
import { SignatureForm } from '../signature-form/signature-form';

@Component({
  selector: 'app-account-item',
  imports: [TuiButton, SignatureForm],
  templateUrl: './account-item.html',
  styleUrl: './account-item.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AccountItem {
  readonly account = input.required<Account>();
  readonly busy = input(false);
  /** Null until it is read. */
  readonly signature = input<Signature | null>(null);
  readonly signatureSaved = output<Signature>();
  readonly reconnected = output();
  readonly removed = output<{ erase: boolean }>();

  protected readonly confirming = signal(false);
  protected readonly signing = signal(false);

  protected saveSignature(signature: Signature): void {
    this.signing.set(false);
    this.signatureSaved.emit(signature);
  }

  protected remove(erase: boolean): void {
    this.confirming.set(false);
    this.removed.emit({ erase });
  }
}
