import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { Theme } from '../../core/theme-settings';
import { Choice, ChoiceGroup } from '../../shared/choice-group/choice-group';

@Component({
  selector: 'app-theme-switch',
  imports: [ChoiceGroup],
  templateUrl: './theme-switch.html',
  styleUrl: './theme-switch.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ThemeSwitch {
  readonly current = input.required<Theme>();
  readonly themeChange = output<Theme>();

  protected readonly label = $localize`:@@theme.label:Theme`;
  protected readonly themes: readonly Choice<Theme>[] = [
    { value: 'system', name: $localize`:@@theme.system:System` },
    { value: 'light', name: $localize`:@@theme.light:Light` },
    { value: 'dark', name: $localize`:@@theme.dark:Dark` },
  ];
}
