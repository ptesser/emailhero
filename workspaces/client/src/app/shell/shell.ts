import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { LanguageSettings } from '../core/language';
import { LanguageSwitch } from './language-switch/language-switch';

@Component({
  selector: 'app-shell',
  imports: [LanguageSwitch, RouterOutlet],
  templateUrl: './shell.html',
  styleUrl: './shell.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Shell {
  protected readonly language = inject(LanguageSettings);
  protected readonly title = 'Email Enhancer';
}
