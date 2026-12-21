import { DebugElement } from '@angular/core';
import { ComponentFixture } from '@angular/core/testing';
import { By } from '@angular/platform-browser';
import { TuiTextfieldComponent } from '@taiga-ui/core/components/textfield';
import { LabelSelect } from './label-select';

export function labelMenus(fixture: ComponentFixture<unknown>): DebugElement[] {
  return fixture.debugElement.queryAll(By.directive(LabelSelect));
}

/** Picks the label with this name, or none, as the dropdown would. */
export function pickLabel(menu: DebugElement, name: string | null): void {
  menu
    .query(By.directive(TuiTextfieldComponent))
    .injector.get(TuiTextfieldComponent)
    .handleOption(name);
}
