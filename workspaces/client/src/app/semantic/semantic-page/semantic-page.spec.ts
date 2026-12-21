import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { provideTaiga } from '@taiga-ui/core';
import { Desktop, SemanticState, SemanticStatus } from '../../core/desktop';
import { choose, menu } from '../../shared/choice-select/choice-select.testing';
import { SemanticPage } from './semantic-page';

const status = (state: SemanticState, changes: Partial<SemanticStatus> = {}): SemanticStatus => ({
  enabled: state !== 'off',
  model: 'bge-m3',
  state,
  done: 400,
  total: 1000,
  ...changes,
});

async function render(current: SemanticStatus, desktop: Partial<Desktop> = {}) {
  const calls = {
    setSemantic: vi.fn(async () => undefined),
    pauseIndex: vi.fn(async () => undefined),
  };
  TestBed.configureTestingModule({
    providers: [
      provideTaiga(),
      provideRouter([]),
      {
        provide: Desktop,
        useValue: { semanticStatus: async () => current, ...calls, ...desktop },
      },
    ],
  });
  const fixture = TestBed.createComponent(SemanticPage);
  await fixture.whenStable();
  return { fixture, page: fixture.nativeElement as HTMLElement, ...calls };
}

const text = (page: HTMLElement) => page.textContent.replace(/\s+/g, ' ');

it('turns the search on with the model shown', async () => {
  const { fixture, page, setSemantic } = await render(status('off'));
  const checkbox = page.querySelector<HTMLInputElement>('input[type=checkbox]')!;
  expect(checkbox.checked).toBe(false);
  expect(page.querySelector('[role=status]')).toBeNull();

  checkbox.click();
  await fixture.whenStable();

  expect(setSemantic).toHaveBeenCalledWith(true, 'bge-m3');
});

it('tells how to start Ollama or download the model', async () => {
  const notRunning = await render(status('not-running'));
  expect(text(notRunning.page)).toContain('Ollama does not answer');
  notRunning.page.querySelector<HTMLElement>('.retry')!.click();
  expect(notRunning.setSemantic).toHaveBeenCalledWith(true, 'bge-m3');

  TestBed.resetTestingModule();
  const missing = await render(status('missing-model'));
  expect(missing.page.querySelector('.command')?.textContent).toBe('ollama pull bge-m3');
});

it('shows the reading and pauses it', async () => {
  const { fixture, page, pauseIndex } = await render(status('working'));
  expect(text(page)).toContain('Read 400 of 1,000 messages');
  expect(page.querySelector('progress')?.value).toBe(0.4);

  page.querySelector<HTMLElement>('.box [tuiButton]')!.click();
  await fixture.whenStable();
  expect(pauseIndex).toHaveBeenCalledWith(true);
});

it('says when everything is read, and changes the model', async () => {
  const { fixture, page, setSemantic } = await render(status('ready', { done: 1000 }));
  expect(text(page)).toContain('Ready: 1,000 messages read');

  choose(menu(fixture, 'Model'), 'qwen3-embedding:4b (slower, maybe more precise)');
  await fixture.whenStable();

  expect(setSemantic).toHaveBeenCalledWith(true, 'qwen3-embedding:4b');
});
