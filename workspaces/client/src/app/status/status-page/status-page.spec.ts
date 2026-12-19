import { TestBed } from '@angular/core/testing';
import { AppInfo, Desktop } from '../../core/desktop';
import { StatusPage } from './status-page';

async function render(available: boolean, appInfo: () => Promise<AppInfo>) {
  TestBed.configureTestingModule({
    providers: [{ provide: Desktop, useValue: { available, appInfo } }],
  });
  const fixture = TestBed.createComponent(StatusPage);
  await fixture.whenStable();
  return fixture.nativeElement as HTMLElement;
}

it('shows the version and where the local data is', async () => {
  const page = await render(true, async () => ({
    version: '0.1.0',
    workspaceDb: '/data/workspace.db',
  }));

  expect([...page.querySelectorAll('dd')].map((value) => value.textContent)).toEqual([
    '0.1.0',
    '/data/workspace.db',
  ]);
});

it('says when the shell cannot answer', async () => {
  const page = await render(true, () => Promise.reject(new Error('no folder')));

  expect(page.querySelector('[role=alert]')).not.toBeNull();
});

it('asks for the desktop app in a plain browser', async () => {
  const appInfo = vi.fn();
  const page = await render(false, appInfo);

  expect(page.textContent).toContain('Open the desktop app');
  expect(appInfo).not.toHaveBeenCalled();
});
