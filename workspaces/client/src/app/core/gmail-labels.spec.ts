import { TestBed } from '@angular/core/testing';
import { Desktop, LabelCount } from './desktop';
import { GmailLabels } from './gmail-labels';

const clienti: LabelCount = { name: 'Clienti', background: null, text: null, messages: 2 };
const color = { background: '#c9daf8', text: '#1c4587' };

it('loads the labels and the colours once, and again when asked', async () => {
  const gmailLabels = vi.fn(async () => [clienti]);
  TestBed.configureTestingModule({
    providers: [
      {
        provide: Desktop,
        useValue: { available: true, gmailLabels, labelPalette: async () => [color] },
      },
    ],
  });
  const labels = TestBed.inject(GmailLabels);

  await vi.waitFor(() => expect(labels.labels()).toEqual([clienti]));
  expect(labels.palette()).toEqual([color]);
  labels.reload();
  await vi.waitFor(() => expect(gmailLabels).toHaveBeenCalledTimes(2));
});
