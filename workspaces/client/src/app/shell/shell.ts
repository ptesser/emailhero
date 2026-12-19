import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { Desktop } from '../core/desktop';
import { LanguageSettings } from '../core/language';
import { LanguageSwitch } from './language-switch/language-switch';

@Component({
  selector: 'app-shell',
  imports: [LanguageSwitch, RouterLink, RouterLinkActive, RouterOutlet],
  templateUrl: './shell.html',
  styleUrl: './shell.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Shell {
  protected readonly desktop = inject(Desktop);
  protected readonly language = inject(LanguageSettings);
  protected readonly title = 'Email Enhancer';
}
