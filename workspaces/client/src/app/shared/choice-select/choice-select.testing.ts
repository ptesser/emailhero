import { DebugElement } from '@angular/core';
import { ComponentFixture } from '@angular/core/testing';
import { By } from '@angular/platform-browser';
import { TuiSelectDirective } from '@taiga-ui/kit/components/select';
import { ChoiceSelect } from './choice-select';

function menus(fixture: ComponentFixture<unknown>): DebugElement[] {
  const root = fixture.debugElement;
  return root.componentInstance instanceof ChoiceSelect
    ? [root]
    : root.queryAll(By.directive(ChoiceSelect));
}

/** The menu with this label, or throws. */
export function menu(fixture: ComponentFixture<unknown>, label: string): DebugElement {
  const found = menus(fixture).find(
    (element) => (element.componentInstance as ChoiceSelect<unknown>).label() === label,
  );
  if (!found) throw new Error(`No menu “${label}”`);
  return found;
}

export function menuLabels(fixture: ComponentFixture<unknown>): string[] {
  return menus(fixture).map((element) =>
    (element.componentInstance as ChoiceSelect<unknown>).label(),
  );
}

/** The text the menu shows. */
export function shown(menu: DebugElement): string {
  return (menu.query(By.css('input')).nativeElement as HTMLInputElement).value;
}

/** Picks the choice with this name, as the dropdown would. */
export function choose(menu: DebugElement, name: string): void {
  const select = menu.componentInstance as ChoiceSelect<unknown>;
  const choice = select.choices().find((one) => one.name === name);
  if (!choice) throw new Error(`No choice “${name}” in “${select.label()}”`);
  menu.query(By.directive(TuiSelectDirective)).injector.get(TuiSelectDirective).setValue(choice);
}
