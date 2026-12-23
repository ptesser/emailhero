import { Component, signal } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { provideTaiga, TuiRoot } from '@taiga-ui/core';
import { TrashNotice } from './trash-notice';

@Component({
  imports: [TrashNotice, TuiRoot],
  template: `<tui-root>
    <app-trash-notice [trashed]="trashed()" (undone)="undone()" (closed)="closed()" />
  </tui-root>`,
})
class Host {
  readonly trashed = signal<'message' | 'conversation' | null>(null);
  readonly undone = vi.fn();
  readonly closed = vi.fn();
}

async function render() {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(Host);
  await fixture.whenStable();
  const show = async (trashed: 'message' | 'conversation' | null) => {
    fixture.componentInstance.trashed.set(trashed);
    await fixture.whenStable();
  };
  return { fixture, host: fixture.componentInstance, show };
}

const notice = () => document.querySelector<HTMLElement>('[role=alert]');

it('says nothing until mail goes to the trash', async () => {
  await render();
  expect(notice()).toBeNull();
});

it('tells what went and takes it back', async () => {
  const { host, show } = await render();

  await show('conversation');
  expect(notice()?.textContent).toContain('Conversation moved to the trash.');
  notice()!.querySelector<HTMLButtonElement>('button[tuiButton]')!.click();

  expect(host.undone).toHaveBeenCalled();
});

it('tells about a single message', async () => {
  const { show } = await render();
  await show('message');
  expect(notice()?.textContent).toContain('Message moved to the trash.');
});

it('tells when the notice closes on its own', async () => {
  const { host, show } = await render();
  await show('message');

  notice()!.querySelector<HTMLButtonElement>('button[tuiIconButton]')!.click();
  await vi.waitFor(() => expect(host.closed).toHaveBeenCalled());
});
