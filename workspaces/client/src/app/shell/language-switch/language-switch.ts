import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';
import { Language } from '../../core/language';

@Component({
  selector: 'app-language-switch',
  imports: [TuiButton],
  templateUrl: './language-switch.html',
  styleUrl: './language-switch.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LanguageSwitch {
  readonly current = input.required<Language>();
  readonly languageChange = output<Language>();

  // each language by its own name, so never translated
  protected readonly languages: readonly { code: Language; name: string }[] = [
    { code: 'en', name: 'English' },
    { code: 'it', name: 'Italiano' },
  ];
}
