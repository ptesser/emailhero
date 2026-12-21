import { LabelCount } from '../../core/desktop';
import { labelTree } from './label-tree';

describe('labelTree', () => {
  const label = (name: string): LabelCount => ({ name, background: null, text: null, messages: 1 });

  it('puts each sublabel under its parent, by the last part of its name', () => {
    const lines = labelTree(['Clienti-old', 'clienti/Beta', 'Clienti', 'Clienti/Alfa'].map(label));

    expect(lines.map(({ name, depth }) => `${depth}:${name}`)).toEqual([
      '0:Clienti',
      '1:Alfa',
      '1:Beta',
      '0:Clienti-old',
    ]);
    expect(lines[2].label?.name).toBe('clienti/Beta');
  });

  it('shows a parent that Gmail does not list, without a label to pick', () => {
    const lines = labelTree([label('Viaggi/2026/Roma')]);

    expect(lines.map(({ path, label }) => [path, label !== null])).toEqual([
      ['Viaggi', false],
      ['Viaggi/2026', false],
      ['Viaggi/2026/Roma', true],
    ]);
  });
});
