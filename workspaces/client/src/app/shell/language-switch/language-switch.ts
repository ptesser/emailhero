import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { Language } from '../../core/language';
import { Choice } from '../../shared/choice-group/choice-group';
import { ChoiceSelect } from '../../shared/choice-select/choice-select';

@Component({
  selector: 'app-language-switch',
  imports: [ChoiceSelect],
  templateUrl: './language-switch.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LanguageSwitch {
  readonly current = input.required<Language>();
  readonly languageChange = output<Language>();

  // each language by its own name, so never translated
  protected readonly languages: readonly Choice<Language>[] = [
    { value: 'en', name: 'English' },
    { value: 'it', name: 'Italiano' },
  ];
}
