import {
  ChangeDetectionStrategy,
  Component,
  computed,
  input,
  linkedSignal,
  output,
  signal,
} from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiButton, TuiInput } from '@taiga-ui/core';
import { GoogleClientInfo, NewGoogleClient } from '../../core/desktop';

@Component({
  selector: 'app-google-client-form',
  imports: [FormsModule, TuiButton, TuiInput],
  templateUrl: './google-client-form.html',
  styleUrl: './google-client-form.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class GoogleClientForm {
  readonly current = input<GoogleClientInfo | null>(null);
  readonly saved = output<NewGoogleClient>();
  readonly cancelled = output();
  readonly consoleOpened = output();

  protected readonly clientId = linkedSignal(() => this.current()?.clientId ?? '');
  protected readonly clientSecret = signal('');
  protected readonly complete = computed(() => this.clientId().trim() !== '');

  protected submit(): void {
    if (this.complete()) {
      this.saved.emit({
        clientId: this.clientId().trim(),
        clientSecret: this.clientSecret().trim() || null,
      });
    }
  }
}
