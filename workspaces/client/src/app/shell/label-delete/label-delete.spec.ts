import { TestBed } from '@angular/core/testing';
import { LabelCount } from '../../core/desktop';
import { LabelDelete } from './label-delete';

const label = (name: string, messages = 1): LabelCount => ({
  name,
  background: null,
  text: null,
  messages,
});

async function render(name: string) {
  const fixture = TestBed.createComponent(LabelDelete);
  const labels = [
    label('Viaggi', 7),
    label('Viaggi/Roma'),
    label('Viaggi/Roma/2026'),
    label('Viaggio'),
  ];
  fixture.componentRef.setInput(
    'label',
    labels.find((each) => each.name === name),
  );
  fixture.componentRef.setInput('labels', labels);
  await fixture.whenStable();
  return { fixture, element: fixture.nativeElement as HTMLElement };
}

it('tells what the label is on and which labels right inside it go to the first level', async () => {
  const { element } = await render('Viaggi');

  expect(element.textContent).toContain('comes off 7 messages');
  expect(element.textContent).toContain('first level: Roma.');
});

it('says nothing of the first level for a label with none inside, and answers both ways', async () => {
  const { fixture, element } = await render('Viaggio');
  const said: string[] = [];
  fixture.componentInstance.confirmed.subscribe(() => said.push('yes'));
  fixture.componentInstance.cancelled.subscribe(() => said.push('no'));

  expect(element.textContent).not.toContain('first level');
  element.querySelector<HTMLButtonElement>('.confirm')!.click();
  element.querySelector<HTMLButtonElement>('button')!.click();

  expect(said).toEqual(['yes', 'no']);
});
