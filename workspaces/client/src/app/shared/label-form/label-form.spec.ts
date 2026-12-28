import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { Account, LabelColor, LabelCount } from '../../core/desktop';
import { choose, menu, menuLabels } from '../choice-select/choice-select.testing';
import { LabelForm, LabelSave } from './label-form';

const label = (name: string, background: string | null = null): LabelCount => ({
  name,
  background,
  text: background && '#ffffff',
  messages: 1,
});
const palette: LabelColor[] = Array.from({ length: 6 }, (_, i) => ({
  background: `#00000${i}`,
  text: '#ffffff',
}));
const labels = [label('Clienti', '#000001'), label('Clienti/Rossi'), label('Viaggi')];
const ada = { id: 1, email: 'ada@example.com' } as Account;
const work = { id: 2, email: 'work@example.com' } as Account;

async function render(inputs: Record<string, unknown> = {}) {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(LabelForm);
  fixture.componentRef.setInput('labels', labels);
  fixture.componentRef.setInput('palette', palette);
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value);
  await fixture.whenStable();
  const element: HTMLElement = fixture.nativeElement;
  const saved: LabelSave[] = [];
  fixture.componentInstance.saved.subscribe((save) => saved.push(save));
  const type = async (text: string) => {
    const input = element.querySelector<HTMLInputElement>('input[name="name"]')!;
    input.value = text;
    input.dispatchEvent(new Event('input'));
    await fixture.whenStable();
  };
  const submit = element.querySelector<HTMLButtonElement>('[type="submit"]')!;
  return { fixture, element, saved, type, submit };
}

describe('LabelForm', () => {
  it('makes a new label inside another, in the account chosen, with a colour of Gmail', async () => {
    const { fixture, element, saved, type, submit } = await render({
      start: 'Clienti/',
      accounts: [ada, work],
      applyCount: 2,
    });
    expect(element.querySelector('.hint')?.textContent).toContain('2 conversations');

    await type('Bianchi');
    choose(menu(fixture, 'Account'), 'work@example.com');
    element
      .querySelectorAll<HTMLInputElement>('[type="radio"]')[1]
      .dispatchEvent(new Event('change'));
    await fixture.whenStable();
    submit.click();

    expect(saved).toEqual([{ name: 'Clienti/Bianchi', color: palette[1], accountId: 2 }]);
  });

  it('refuses a slash and a name taken, but not the name of the label changed', async () => {
    const { element, saved, type, submit, fixture } = await render({ editing: labels[0] });
    expect(menuLabels(fixture)).toEqual(['Inside']);
    const parents = (menu(fixture, 'Inside').componentInstance as { choices(): { name: string }[] })
      .choices()
      .map((choice) => choice.name);
    expect(parents).toEqual(['None: first level', 'Viaggi']);

    await type('a/b');
    expect(element.querySelector('.problem')?.textContent).toContain('“/”');
    await type('viaggi');
    expect(element.querySelector('.problem')?.textContent).toContain('already');
    expect(submit.disabled).toBe(true);

    await type('clienti');
    submit.click();
    expect(saved).toEqual([{ name: 'clienti', color: palette[1], accountId: null }]);
  });
});
