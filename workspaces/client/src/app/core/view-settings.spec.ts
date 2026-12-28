import { TestBed } from '@angular/core/testing';
import { ViewSettings } from './view-settings';

beforeEach(() => localStorage.clear());

it('starts with the panes and remembers the choice', () => {
  const settings = TestBed.inject(ViewSettings);
  expect([settings.layout(), settings.grouping()]).toEqual(['panes', 'messages']);

  settings.useLayout('rows');
  settings.useGrouping('threads');

  TestBed.resetTestingModule();
  const reopened = TestBed.inject(ViewSettings);
  expect([reopened.layout(), reopened.grouping()]).toEqual(['rows', 'threads']);
});

it('ignores a stored value it does not know', () => {
  localStorage.setItem('layout', 'cards');

  expect(TestBed.inject(ViewSettings).layout()).toBe('panes');
});

it('remembers the label of who has to reply, and that there is none', () => {
  const reopened = () => {
    TestBed.resetTestingModule();
    return TestBed.inject(ViewSettings);
  };
  expect(reopened().waitingLabel()).toBeNull();

  reopened().useWaitingLabel('To chase');
  expect(reopened().waitingLabel()).toBe('To chase');

  reopened().useWaitingLabel(null);
  expect(reopened().waitingLabel()).toBeNull();
});

it('opens the sidebar and the notes at first, and remembers when they are closed', () => {
  const settings = TestBed.inject(ViewSettings);
  expect([settings.sidebarOpen(), settings.notesOpen()]).toEqual([true, true]);

  settings.toggleSidebar();
  settings.toggleNotes();
  settings.toggleNotes();

  TestBed.resetTestingModule();
  const reopened = TestBed.inject(ViewSettings);
  expect([reopened.sidebarOpen(), reopened.notesOpen()]).toEqual([false, true]);
});

it('remembers the Gmail labels left out of the sidebar, until all are shown again', () => {
  const reopened = () => {
    TestBed.resetTestingModule();
    return TestBed.inject(ViewSettings);
  };
  reopened().hideLabel('Newsletter');
  reopened().hideLabel('Viaggi');
  expect(reopened().hiddenLabels()).toEqual(['Newsletter', 'Viaggi']);

  reopened().showLabels();
  expect(reopened().hiddenLabels()).toEqual([]);
  localStorage.setItem('hiddenLabels', '{broken');
  expect(reopened().hiddenLabels()).toEqual([]);
});
