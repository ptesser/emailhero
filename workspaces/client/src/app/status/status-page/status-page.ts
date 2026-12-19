import { ChangeDetectionStrategy, Component, inject, resource } from '@angular/core';
import { TuiLoader } from '@taiga-ui/core';
import { Desktop } from '../../core/desktop';

@Component({
  selector: 'app-status-page',
  imports: [TuiLoader],
  templateUrl: './status-page.html',
  styleUrl: './status-page.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class StatusPage {
  private readonly desktop = inject(Desktop);
  protected readonly info = resource({ loader: () => this.desktop.appInfo() });
}
