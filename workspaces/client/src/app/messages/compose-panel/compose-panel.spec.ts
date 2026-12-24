import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { Account, Desktop, Draft, DraftContent, MessageDetail } from '../../core/desktop';
import { ComposePanel, Opening, savePause } from './compose-panel';

const ada: Account = {
  id: 1,
  provider: 'gmail',
  email: 'ada@example.com',
  connected: true,
  canChangeMail: true,
};

const reply: DraftContent = {
  kind: 'reply',
  original: 'r1',
  to: ['Bob <bob@shop.example>'],
  cc: [],
  bcc: [],
  subject: 'Re: Fattura',
  html: '',
  signature: true,
  files: [],
  forwarded: [],
  inlineQuote: false,
};

const original = {
  id: 7,
  senderName: 'Bob',
  senderAddress: 'bob@shop.example',
  subject: 'Fattura',
  sentAt: Date.UTC(2026, 2, 1, 9),
  text: 'Ecco la fattura',
  html: null,
  recipients: [],
} as unknown as MessageDetail;

function saved(id: number, content: DraftContent): Draft {
  return { id, accountId: 1, updatedAt: Date.UTC(2026, 2, 1, 10), content };
}

async function render(opening: Opening, desktop: Partial<Desktop> = {}) {
  const calls = {
    saveDraft: vi.fn(async (id: number | null, _account: number, content: DraftContent) =>
      saved(id ?? 4, content),
    ),
    deleteDraft: vi.fn(async () => undefined),
  };
  TestBed.configureTestingModule({
    providers: [
      provideTaiga(),
      {
        provide: Desktop,
        useValue: {
          startDraft: async () => ({ accountId: 1, content: reply }),
          drafts: async () => [],
          signature: async () => ({ html: '<b>Ada</b>', onReplies: true }),
          ...calls,
          ...desktop,
        },
      },
    ],
  });
  const fixture = TestBed.createComponent(ComposePanel);
  fixture.componentRef.setInput('opening', opening);
  fixture.componentRef.setInput('accounts', [ada]);
  fixture.componentRef.setInput('original', original);
  const sendAsked = vi.fn();
  const closed = vi.fn();
  fixture.componentInstance.sendAsked.subscribe(sendAsked);
  fixture.componentInstance.closed.subscribe(closed);
  await settle(fixture);
  const panel = fixture.nativeElement as HTMLElement;
  return { fixture, panel, sendAsked, closed, ...calls };
}

async function settle(fixture: { whenStable: () => Promise<unknown> }) {
  for (let round = 0; round < 3; round++) {
    await fixture.whenStable();
    await new Promise((resolve) => setTimeout(resolve));
  }
}

const opening: Opening = { kind: 'reply', messageId: 7, accountId: 1 };

it('begins a reply with its recipients in a line, signature and quote', async () => {
  const { panel } = await render(opening);

  expect(panel.querySelector('h3')?.textContent).toContain('Reply');
  const summary = panel.querySelector('.summary')?.textContent;
  expect(summary).toContain('Bob');
  expect(summary).not.toContain('bob@shop.example');
  expect(summary).toContain('ada@example.com');
  expect(summary).toContain('Re: Fattura');
  expect(panel.querySelector('input[name="subject"]')).toBeNull();
  expect(panel.querySelector('.signature app-message-body')).not.toBeNull();
  expect(panel.querySelector('.quote summary')?.textContent).toContain('Quoted message');
  expect(panel.querySelector('.state')).toBeNull();
});

it('opens the fields of a reply when asked, and folds them back', async () => {
  const { fixture, panel } = await render(opening);

  panel.querySelector<HTMLButtonElement>('.edit-fields')!.click();
  await settle(fixture);
  expect(panel.querySelector('.from')?.textContent).toContain('ada@example.com');
  expect(panel.querySelector('tui-input-chip')?.textContent).toContain('bob@shop.example');
  expect(panel.querySelector<HTMLInputElement>('input[name="subject"]')?.value).toBe('Re: Fattura');

  panel.querySelector<HTMLButtonElement>('.hide-fields')!.click();
  await settle(fixture);
  expect(panel.querySelector('.summary')).not.toBeNull();
});

it('shows the fields of a forward from the start', async () => {
  const { panel } = await render(opening, {
    startDraft: async () => ({ accountId: 1, content: { ...reply, kind: 'forward', to: [] } }),
  });

  expect(panel.querySelector('input[name="subject"]')).not.toBeNull();
  expect(panel.querySelector('.hide-fields')).toBeNull();
});

it('reduces a reply to a bar, or spreads it over the pane', async () => {
  const { fixture, panel } = await render(opening);

  panel.querySelector<HTMLButtonElement>('.collapse')!.click();
  await settle(fixture);
  expect(panel.classList).toContain('bar');
  expect(panel.querySelector('form')?.hidden).toBe(true);

  panel.querySelector<HTMLButtonElement>('.resume')!.click();
  await settle(fixture);
  panel.querySelector<HTMLButtonElement>('.expand')!.click();
  await settle(fixture);
  expect(panel.classList).not.toContain('bar');
  expect(panel.classList).toContain('whole');
  expect(panel.querySelector('form')?.hidden).toBe(false);

  panel.querySelector<HTMLButtonElement>('.dock')!.click();
  await settle(fixture);
  expect(panel.classList).not.toContain('whole');
});

it('gives a new mail the whole pane', async () => {
  const { fixture, panel } = await render(opening);
  fixture.componentRef.setInput('original', null);
  await settle(fixture);

  expect(panel.classList).toContain('whole');
  expect(panel.querySelector('.collapse')).toBeNull();
});

it('says why the last send failed and offers to try again', async () => {
  const { fixture, panel } = await render(opening);
  fixture.componentRef.setInput('failure', 'invalid-address');
  await settle(fixture);

  expect(panel.querySelector('app-command-error')).not.toBeNull();
  expect(panel.querySelector('.send')?.textContent).toContain('Try again');
  expect(panel.querySelector('input[name="subject"]')).not.toBeNull();
});

it('goes on with the draft kept for the same message', async () => {
  const kept = saved(9, { ...reply, subject: 'Re: Fattura (bozza)' });
  const { panel } = await render(opening, { drafts: async () => [kept] });

  expect(panel.querySelector('.summary')?.textContent).toContain('Re: Fattura (bozza)');
  expect(panel.querySelector('.state')?.textContent).toContain('Draft saved at');
});

it('saves the draft once typing rests', async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  const { fixture, panel, saveDraft } = await render(opening);
  panel.querySelector<HTMLButtonElement>('.edit-fields')!.click();
  await settle(fixture);
  const subject = panel.querySelector<HTMLInputElement>('input[name="subject"]')!;

  subject.value = 'Re: Fattura di marzo';
  subject.dispatchEvent(new Event('input'));
  expect(saveDraft).not.toHaveBeenCalled();
  await vi.advanceTimersByTimeAsync(savePause);
  await settle(fixture);
  vi.useRealTimers();

  expect(saveDraft).toHaveBeenCalledExactlyOnceWith(null, 1, {
    ...reply,
    subject: 'Re: Fattura di marzo',
  });
  expect(panel.querySelector('.state')?.textContent).toContain('Draft saved at');
});

it('asks to send the saved draft with the whole body', async () => {
  const { fixture, panel, sendAsked } = await render(opening);

  panel.querySelector<HTMLButtonElement>('.send')!.click();
  await settle(fixture);

  const [{ draft, html }] = sendAsked.mock.calls[0];
  expect(draft.id).toBe(4);
  expect(html).toContain('<div class="signature"><b>Ada</b></div>');
  expect(html).toContain('<blockquote');
});

it('does not send a mail without recipients', async () => {
  const { fixture, panel, sendAsked } = await render(opening, {
    startDraft: async () => ({ accountId: 1, content: { ...reply, to: [] } }),
  });

  panel.querySelector<HTMLButtonElement>('.send')!.click();
  await settle(fixture);

  expect(sendAsked).not.toHaveBeenCalled();
  expect(panel.querySelector('app-command-error')).not.toBeNull();
  expect(panel.querySelector('app-recipient-fields')).not.toBeNull();
});

it('deletes the draft once confirmed', async () => {
  const kept = saved(9, reply);
  const { fixture, panel, deleteDraft, closed } = await render({ draft: kept });

  panel.querySelector<HTMLButtonElement>('.discard')!.click();
  await settle(fixture);
  panel.querySelector<HTMLButtonElement>('.discard-yes')!.click();
  await settle(fixture);

  expect(deleteDraft).toHaveBeenCalledExactlyOnceWith(9);
  expect(closed).toHaveBeenCalledOnce();
});

it('makes the sender choice as wide as the longest address', async () => {
  const { fixture, panel } = await render(opening);
  const longer = { ...ada, id: 2, email: 'ada.lovelace.home@example.com' };
  fixture.componentRef.setInput('accounts', [ada, longer]);
  panel.querySelector<HTMLButtonElement>('.edit-fields')!.click();
  await settle(fixture);

  expect(panel.querySelector<HTMLElement>('app-choice-select')?.style.inlineSize).toBe(
    `calc(${longer.email.length}ch + 5rem)`,
  );
});

it('brings the message into a reply to answer it point by point', async () => {
  const { fixture, panel, sendAsked, saveDraft } = await render(opening);

  panel.querySelector<HTMLButtonElement>('.cut-quote')!.click();
  await settle(fixture);
  expect(panel.querySelector('app-rich-editor .piece')?.textContent).toContain('Ecco la fattura');
  expect(panel.querySelector('.quote')).toBeNull();
  expect(panel.querySelector('.cut-quote')).toBeNull();

  panel.querySelector<HTMLButtonElement>('.send')!.click();
  await settle(fixture);

  expect(saveDraft.mock.lastCall![2].inlineQuote).toBe(true);
  const [{ html }] = sendAsked.mock.calls[0];
  expect(html.match(/<blockquote/g)).toHaveLength(1);
  expect(html).toContain('Ecco la fattura');
});

it('offers no point by point answer to a forward', async () => {
  const { panel } = await render(opening, {
    startDraft: async () => ({ accountId: 1, content: { ...reply, kind: 'forward', to: [] } }),
  });

  expect(panel.querySelector('.cut-quote')).toBeNull();
});
