import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TuiButton } from '@taiga-ui/core';

/** Asks to connect again the accounts that were connected to read only. */
@Component({
  selector: 'app-reconnect-note',
  imports: [RouterLink, TuiButton],
  templateUrl: './reconnect-note.html',
  styleUrl: './reconnect-note.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ReconnectNote {
  readonly emails = input.required<readonly string[]>();
}
