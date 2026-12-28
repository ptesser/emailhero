import { Component, signal } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { provideTaiga, TuiRoot } from '@taiga-ui/core';
import { LabelCount } from '../../core/desktop';
import { LabelSelect } from './label-select';

const label = (name: string, messages = 1): LabelCount => ({
  name,
  background: '#285bac',
  text: '#ffffff',
  messages,
});

@Component({
  imports: [LabelSelect, TuiRoot],
  template: `<tui-root>
    <app-label-select
      label="Gmail label"
      none="Any label"
      [labels]="labels"
      [selected]="selected()"
      (picked)="picked($event)"
    />
  </tui-root>`,
})
class Host {
  readonly labels = [label('Clienti', 12), label('Clienti/Alfa', 7), label('Viaggi/2026', 1)];
  readonly selected = signal<string | null>(null);
  readonly picked = vi.fn();
}

async function render(selected: string | null = null) {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(Host);
  fixture.componentInstance.selected.set(selected);
  const picked = fixture.componentInstance.picked;
  await fixture.whenStable();
  const input = fixture.nativeElement.querySelector('input') as HTMLInputElement;
  return { fixture, input, picked };
}

const options = () => [...document.querySelectorAll<HTMLElement>('[tuiOption], .parent')];

function lines(): string[] {
  return options().map((line) => {
    const parts = [...line.querySelectorAll('.name, .count')].map((part) => part.textContent);
    return parts.length ? parts.join(' ') : line.textContent!.trim();
  });
}

async function open(fixture: { whenStable(): Promise<unknown> }, input: HTMLInputElement) {
  input.click();
  await fixture.whenStable();
  return lines();
}

it('lists the labels as a tree, with their messages', async () => {
  const { fixture, input } = await render();

  expect(await open(fixture, input)).toEqual([
    'Any label',
    'Clienti 12',
    'Alfa 7',
    'Viaggi',
    '2026 1',
  ]);
  const options = [...document.querySelectorAll<HTMLElement>('[tuiOption]')].slice(1);
  expect(options.map((option) => option.title)).toEqual(['Clienti', 'Clienti/Alfa', 'Viaggi/2026']);
});

it('finds a label by part of its whole name', async () => {
  const { fixture, input } = await render();
  input.value = 'alf';
  input.dispatchEvent(new Event('input'));
  await fixture.whenStable();

  expect(lines()).toEqual(['Clienti/Alfa 7']);
});

it('hands over the label picked, or none', async () => {
  const { fixture, input, picked } = await render('Clienti');
  expect(input.value).toBe('Clienti');

  for (const name of ['Alfa', 'Any label']) {
    await open(fixture, input);
    options()
      .find((option) => lines()[options().indexOf(option)].startsWith(name))!
      .click();
    await fixture.whenStable();
  }

  expect(picked.mock.calls).toEqual([['Clienti/Alfa'], [null]]);
});

it('keeps a chosen label that Gmail no longer lists', async () => {
  const { fixture, input } = await render('Old');

  expect(await open(fixture, input)).toContain('Old 0');
});
