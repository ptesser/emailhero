import { TestBed } from '@angular/core/testing';
import { LabelCount } from '../../core/desktop';
import { LabelNav } from './label-nav';

const labels: LabelCount[] = [
  { name: 'Clienti', background: '#16a765', text: '#ffffff', messages: 12 },
  { name: 'Viaggi', background: null, text: null, messages: 3 },
  { name: 'Viaggi/Roma', background: null, text: null, messages: 1 },
];

function render(selected: string | null) {
  const fixture = TestBed.createComponent(LabelNav);
  fixture.componentRef.setInput('labels', labels);
  fixture.componentRef.setInput('selected', selected);
  fixture.detectChanges();
  const buttons = [...fixture.nativeElement.querySelectorAll('button')] as HTMLButtonElement[];
  return { fixture, buttons };
}

describe('LabelNav', () => {
  it('lists each label with its messages and tells the chosen one', () => {
    const { buttons } = render('Viaggi');

    const parts = buttons.map((button) =>
      [...button.querySelectorAll('span')].map((span) => span.textContent),
    );
    expect(parts).toEqual([
      ['Clienti', '12'],
      ['Viaggi', '3'],
      ['Roma', '1'],
    ]);
    expect(buttons[2].title).toBe('Viaggi/Roma');
    expect(buttons[2].style.getPropertyValue('--depth')).toBe('1');
    expect(buttons.map((button) => button.getAttribute('aria-pressed'))).toEqual([
      'false',
      'true',
      'false',
    ]);
  });

  it('tells which label was picked', () => {
    const { fixture, buttons } = render(null);
    const picked: string[] = [];
    fixture.componentInstance.picked.subscribe((name) => picked.push(name));

    buttons[0].click();

    expect(picked).toEqual(['Clienti']);
  });
});

it('asks to change, nest or delete a label from its menu when the labels can change', async () => {
  const fixture = TestBed.createComponent(LabelNav);
  fixture.componentRef.setInput('labels', labels);
  fixture.componentRef.setInput('canManage', true);
  await fixture.whenStable();
  const nav = fixture.nativeElement as HTMLElement;
  const asked: unknown[] = [];
  fixture.componentInstance.asked.subscribe((task) => asked.push(task));

  nav.querySelector<HTMLButtonElement>('.new-label')!.click();
  const more = nav.querySelectorAll<HTMLButtonElement>('.more')[1];
  expect(more.getAttribute('aria-label')).toBe('Actions for Viaggi');
  more.click();
  await fixture.whenStable();
  expect(more.getAttribute('aria-expanded')).toBe('true');
  nav.querySelectorAll<HTMLButtonElement>('.menu button')[1].click();
  await fixture.whenStable();

  expect(nav.querySelector('.menu')).toBeNull();
  expect(asked).toEqual([
    { kind: 'new', start: '' },
    { kind: 'new', start: 'Viaggi/' },
  ]);
});

it('leaves out the hidden labels and those inside them, and offers to show them', async () => {
  const fixture = TestBed.createComponent(LabelNav);
  fixture.componentRef.setInput('labels', labels);
  fixture.componentRef.setInput('hidden', ['viaggi']);
  await fixture.whenStable();
  const nav = fixture.nativeElement as HTMLElement;
  let shown = 0;
  fixture.componentInstance.shownHidden.subscribe(() => shown++);

  expect([...nav.querySelectorAll('.label .name')].map((name) => name.textContent)).toEqual([
    'Clienti',
  ]);
  nav.querySelector<HTMLButtonElement>('.show-hidden')!.click();

  expect(nav.querySelector('.show-hidden')?.textContent).toContain('(2)');
  expect(shown).toBe(1);
});
