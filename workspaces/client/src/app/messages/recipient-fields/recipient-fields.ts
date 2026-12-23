import { ChangeDetectionStrategy, Component, input, linkedSignal, output } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiButton } from '@taiga-ui/core';
import { TuiInputChip } from '@taiga-ui/kit/components/input-chip';

export interface Recipients {
  to: string[];
  cc: string[];
  bcc: string[];
}

/** To, and Cc and Bcc once asked for or filled; each address a chip. */
@Component({
  selector: 'app-recipient-fields',
  imports: [FormsModule, TuiButton, TuiInputChip],
  templateUrl: './recipient-fields.html',
  styleUrl: './recipient-fields.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RecipientFields {
  readonly recipients = input.required<Recipients>();
  readonly changed = output<Recipients>();

  protected readonly copies = linkedSignal(
    () => this.recipients().cc.length > 0 || this.recipients().bcc.length > 0,
  );

  protected change(field: keyof Recipients, addresses: string[]): void {
    this.changed.emit({ ...this.recipients(), [field]: addresses });
  }
}
