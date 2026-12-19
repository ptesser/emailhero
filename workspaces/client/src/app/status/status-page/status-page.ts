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
  protected readonly desktop = inject(Desktop);
  protected readonly info = resource({
    params: () => (this.desktop.available ? {} : undefined),
    loader: () => this.desktop.appInfo(),
  });
}
