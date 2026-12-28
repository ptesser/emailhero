import { TestBed } from '@angular/core/testing';
import { LabelCount } from '../../core/desktop';
import { LabelPicker, LabelState, LabelToggle } from './label-picker';

const label = (name: string): LabelCount => ({ name, background: null, text: null, messages: 1 });
const labels = [label('Clienti'), label('Fatture'), label('Viaggi')];

async function render(states: [string, LabelState][] = []) {
  const fixture = TestBed.createComponent(LabelPicker);
  fixture.componentRef.setInput('labels', labels);
  fixture.componentRef.setInput('states', new Map(states));
  await fixture.whenStable();
  const element: HTMLElement = fixture.nativeElement;
  const boxes = () => [...element.querySelectorAll<HTMLInputElement>('li input')];
  const search = element.querySelector<HTMLInputElement>('input[name="label"]')!;
  const type = async (text: string) => {
    search.value = text;
    search.dispatchEvent(new Event('input'));
    await fixture.whenStable();
  };
  return { fixture, element, boxes, type };
}

describe('LabelPicker', () => {
  it('ticks the labels all have, dashes those some have, and tells which goes on or off', async () => {
    const { fixture, boxes, element } = await render([
      ['clienti', 'all'],
      ['fatture', 'some'],
    ]);
    const toggled: LabelToggle[] = [];
    fixture.componentInstance.toggled.subscribe((toggle) => toggled.push(toggle));

    expect(boxes().map((box) => [box.checked, box.indeterminate])).toEqual([
      [true, false],
      [false, true],
      [false, false],
    ]);
    expect(element.querySelector('.hint')).not.toBeNull();
    boxes().forEach((box) => box.dispatchEvent(new Event('change')));

    expect(toggled).toEqual([
      { name: 'Clienti', added: false },
      { name: 'Fatture', added: true },
      { name: 'Viaggi', added: true },
    ]);
  });

  it('finds a label by part of its name and offers to create a new one', async () => {
    const { fixture, boxes, element, type } = await render();
    const created: string[] = [];
    fixture.componentInstance.createAsked.subscribe((name) => created.push(name));

    await type('tur');
    expect(boxes()).toHaveLength(1);
    await type('FATTURE');
    expect(element.querySelector('.create')).toBeNull();

    await type(' Preventivi ');
    element.querySelector<HTMLButtonElement>('.create')!.click();
    expect(created).toEqual(['Preventivi']);
  });
});
